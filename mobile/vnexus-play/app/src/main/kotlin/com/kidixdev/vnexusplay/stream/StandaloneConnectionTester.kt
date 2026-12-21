package com.kidixdev.vnexusplay.stream

import com.kidixdev.vnexusplay.data.PairedEngine
import com.kidixdev.vnexusplay.xenon.ClientIdentity
import com.kidixdev.vnexusplay.xenon.ClientMessages
import com.kidixdev.vnexusplay.xenon.ConnectRequest
import com.kidixdev.vnexusplay.xenon.FEATURE_PROBE
import com.kidixdev.vnexusplay.xenon.PairingHandler
import com.kidixdev.vnexusplay.xenon.RejectReason
import com.kidixdev.vnexusplay.xenon.ServerMessage
import com.kidixdev.vnexusplay.xenon.XenonClient
import com.kidixdev.vnexusplay.xenon.XenonException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import java.io.IOException
import java.net.ConnectException
import java.net.SocketTimeoutException

private const val STANDALONE_PINGS = 12
private const val STANDALONE_PING_SPACING_MS = 70L
private const val STANDALONE_LOADED_PING_INTERVAL_NS = 140_000_000L
private const val STANDALONE_PROGRESS_INTERVAL_NS = 60_000_000L
private const val STANDALONE_READ_TIMEOUT_MS = 12_000
private const val CONNECT_STEP_MIN_MS = 450L
private const val BETWEEN_STEPS_DELAY_MS = 380L
private const val THROUGHPUT_STEP_MIN_MS = 650L
private const val STABILITY_STEP_DELAY_MS = 550L

/**
 * Runs a multi-phase Remote Play connection & stability test directly against a paired PC
 * without starting a full video stream (used from the Engines / Paired PCs screen).
 */
suspend fun runStandaloneConnectionTest(
    engine: PairedEngine,
    deviceName: String,
    screenWidth: Int,
    screenHeight: Int,
    identity: () -> ClientIdentity,
    trustedFingerprints: Set<String>,
    wifi: WifiLink?,
    onProgress: (ConnectionTestState.Running) -> Unit,
): ConnectionTestState = withContext(Dispatchers.IO) {
    val connectStartedMs = System.currentTimeMillis()
    onProgress(ConnectionTestState.Running(ConnectionTestPhase.Connecting, 0.08f))
    val request = ConnectRequest(
        host = engine.host,
        port = engine.port,
        deviceName = deviceName,
        screenWidth = screenWidth,
        screenHeight = screenHeight,
        expectedFingerprint = engine.fingerprint,
    )
    val noPair = PairingHandler { _, _ -> null }
    try {
        XenonClient.connect(request, identity(), trustedFingerprints, noPair).use { client ->
            if (!client.supports(FEATURE_PROBE)) {
                return@withContext ConnectionTestState.Failed("Update VNexus on ${engine.name} to run connection tests.")
            }
            client.setReadTimeout(STANDALONE_READ_TIMEOUT_MS)
            val connectRemainMs = CONNECT_STEP_MIN_MS - (System.currentTimeMillis() - connectStartedMs)
            if (connectRemainMs > 0) delay(connectRemainMs)

            // Phase 1: Idle latency & jitter
            val idleLatency = LatencyStats(capacity = STANDALONE_PINGS)
            onProgress(ConnectionTestState.Running(ConnectionTestPhase.Latency, 0.14f))
            delay(180L)
            repeat(STANDALONE_PINGS) { index ->
                val sentUs = System.nanoTime() / 1_000
                client.send(ClientMessages.ping(sentUs))
                val rtt = awaitPongRttMs(client)
                if (rtt != null) idleLatency.add(rtt)
                val progress = 0.14f + 0.24f * ((index + 1).toFloat() / STANDALONE_PINGS)
                onProgress(ConnectionTestState.Running(ConnectionTestPhase.Latency, progress, idleLatency.rttMs()))
                if (index < STANDALONE_PINGS - 1) delay(STANDALONE_PING_SPACING_MS)
            }
            delay(BETWEEN_STEPS_DELAY_MS)

            // Phase 2: Sustained 12 MiB windowed throughput + loaded latency pings
            val meter = ProbeMeter(expectedBytes = PROBE_BYTES)
            val loadedLatency = LatencyStats(capacity = 32)
            val throughputStartedMs = System.currentTimeMillis()
            onProgress(ConnectionTestState.Running(ConnectionTestPhase.Throughput, 0.40f, idleLatency.rttMs()))
            delay(180L)
            client.send(ClientMessages.probe(PROBE_BYTES))
            var lastLoadedPingNs = System.nanoTime()
            var lastProgressEmitNs = 0L

            while (true) {
                when (val msg = client.receive()) {
                    is ServerMessage.ProbeData -> {
                        val now = System.nanoTime()
                        meter.onData(msg.size, now)
                        if (now - lastLoadedPingNs >= STANDALONE_LOADED_PING_INTERVAL_NS) {
                            lastLoadedPingNs = now
                            runCatching { client.send(ClientMessages.ping(now / 1_000)) }
                        }
                        if (now - lastProgressEmitNs >= STANDALONE_PROGRESS_INTERVAL_NS) {
                            lastProgressEmitNs = now
                            val progress = 0.40f + 0.48f * meter.progress()
                            onProgress(ConnectionTestState.Running(ConnectionTestPhase.Throughput, progress, idleLatency.rttMs()))
                        }
                    }
                    is ServerMessage.Pong -> {
                        val rtt = (System.nanoTime() / 1_000 - msg.clientTime) / 1_000.0
                        if (rtt >= 0.0) loadedLatency.add(rtt)
                    }
                    is ServerMessage.ProbeDone -> {
                        // Capture exact timing & throughput immediately before step-pacing delays.
                        val now = System.nanoTime()
                        val goodput = meter.goodputMbps(now)
                        val rtt = idleLatency.rttMs()
                        val windows = meter.windowMbps(now)
                        if (goodput == null || rtt == null) {
                            return@withContext ConnectionTestState.Failed("The connection test didn't receive enough data.")
                        }
                        onProgress(ConnectionTestState.Running(ConnectionTestPhase.Throughput, 0.88f, rtt))
                        val throughputRemainMs = THROUGHPUT_STEP_MIN_MS - (System.currentTimeMillis() - throughputStartedMs)
                        if (throughputRemainMs > 0) delay(throughputRemainMs)

                        // Phase 3: Stability & preset analysis
                        onProgress(ConnectionTestState.Running(ConnectionTestPhase.Stability, 0.96f, rtt))
                        delay(STABILITY_STEP_DELAY_MS)
                        val loadedRtt = loadedLatency.rttMs() ?: rtt
                        val loadSpike = (loadedRtt - rtt).coerceAtLeast(0.0)
                        val result = ConnectionResult(
                            goodputMbps = goodput,
                            rttMs = rtt,
                            jitterMs = idleLatency.jitterMs() ?: 0.0,
                            wifi = wifi,
                            p95RttMs = idleLatency.p95Ms() ?: rtt,
                            loadSpikeMs = loadSpike,
                            windowMbps = windows,
                        )
                        return@withContext ConnectionTestState.Done(result)
                    }
                    is ServerMessage.Bye -> {
                        return@withContext ConnectionTestState.Failed(msg.reason.ifBlank { "The PC ended the connection." })
                    }
                    else -> Unit
                }
            }
        }
        @Suppress("UNREACHABLE_CODE")
        ConnectionTestState.Failed("Connection test ended unexpectedly.")
    } catch (error: XenonException.Rejected) {
        val message = when (error.reason) {
            RejectReason.Busy -> "Another device is currently connected to ${engine.name}."
            RejectReason.NotPaired -> "${engine.name} no longer trusts this device. Pair again to test."
            else -> error.message ?: "The PC rejected the test connection."
        }
        ConnectionTestState.Failed(message)
    } catch (_: XenonException.PairingCancelled) {
        ConnectionTestState.Failed("${engine.name} needs to be paired again before testing.")
    } catch (_: ConnectException) {
        ConnectionTestState.Failed("Couldn't reach ${engine.name}. Make sure VNexus Remote Play is enabled on your PC.")
    } catch (_: SocketTimeoutException) {
        ConnectionTestState.Failed("Connection to ${engine.name} timed out.")
    } catch (error: IOException) {
        ConnectionTestState.Failed(error.message ?: "Lost connection to ${engine.name}.")
    } catch (error: Exception) {
        if (error is kotlinx.coroutines.CancellationException) throw error
        ConnectionTestState.Failed(error.message ?: "Connection test failed.")
    }
}

private fun awaitPongRttMs(client: XenonClient): Double? {
    repeat(32) {
        when (val msg = client.receive()) {
            is ServerMessage.Pong -> return ((System.nanoTime() / 1_000 - msg.clientTime) / 1_000.0).coerceAtLeast(0.0)
            is ServerMessage.Bye -> throw IOException(msg.reason.ifBlank { "The PC closed the connection." })
            else -> Unit
        }
    }
    return null
}
