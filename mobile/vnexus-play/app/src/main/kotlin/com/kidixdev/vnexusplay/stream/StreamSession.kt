package com.kidixdev.vnexusplay.stream

import android.view.Surface
import com.kidixdev.vnexusplay.data.PairedEngine
import com.kidixdev.vnexusplay.data.StreamPrefs
import com.kidixdev.vnexusplay.data.StreamPrefsStore
import com.kidixdev.vnexusplay.data.TrustStore
import com.kidixdev.vnexusplay.xenon.AUDIO_PCM_S16LE
import com.kidixdev.vnexusplay.xenon.ClientIdentity
import com.kidixdev.vnexusplay.xenon.ClientMessages
import com.kidixdev.vnexusplay.xenon.ConnectRequest
import com.kidixdev.vnexusplay.xenon.FEATURE_APP_CHANNEL
import com.kidixdev.vnexusplay.xenon.FEATURE_PROBE
import com.kidixdev.vnexusplay.xenon.FEATURE_STREAM_SETTINGS
import com.kidixdev.vnexusplay.xenon.LEGACY_PROTOCOL_VERSION
import com.kidixdev.vnexusplay.xenon.PROTOCOL_VERSION
import com.kidixdev.vnexusplay.xenon.Frame
import com.kidixdev.vnexusplay.xenon.PairingHandler
import com.kidixdev.vnexusplay.xenon.RejectReason
import com.kidixdev.vnexusplay.xenon.ServerMessage
import com.kidixdev.vnexusplay.xenon.XenonClient
import com.kidixdev.vnexusplay.xenon.XenonException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import java.io.IOException
import java.util.concurrent.CompletableFuture
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

private const val READ_TIMEOUT_MS = 10_000
private const val PING_INTERVAL_MS = 2_000L
private const val STATS_INTERVAL_MS = 1_000L
private const val KEYFRAME_THROTTLE_MS = 500L
private const val TEST_PINGS = 10
private const val TEST_PING_SPACING_MS = 100L
private const val TEST_TIMEOUT_MS = 30_000L

sealed interface StreamState {
    data object Connecting : StreamState
    data class Pairing(val digits: Int, val secondsLeft: Long) : StreamState
    data class Streaming(
        val serverName: String,
        val fingerprint: String = "",
        val features: Int = 0,
        val width: Int = 0,
        val height: Int = 0,
        val videoActive: Boolean = true,
    ) : StreamState {
        fun supports(feature: Int) = features and feature != 0
    }
    data class WaitingForGame(val serverName: String, val justPaired: Boolean) : StreamState
    data class Ended(val message: String, val canRetry: Boolean = true) : StreamState
}

sealed interface ConnectionTestState {
    data object Idle : ConnectionTestState
    data object Running : ConnectionTestState
    data class Done(val result: ConnectionResult) : ConnectionTestState
    data class Failed(val message: String) : ConnectionTestState
}

class StreamSession(
    private val request: ConnectRequest,
    private val engineName: String,
    private val identity: () -> ClientIdentity,
    private val trustStore: TrustStore,
    private val prefsStore: StreamPrefsStore,
    private val invitePin: String? = null,
) {
    private val state = MutableStateFlow<StreamState>(StreamState.Connecting)
    val states: StateFlow<StreamState> = state.asStateFlow()
    private val test = MutableStateFlow<ConnectionTestState>(ConnectionTestState.Idle)
    val tests: StateFlow<ConnectionTestState> = test.asStateFlow()
    private val latency = LatencyStats()
    @Volatile private var probe: ProbeMeter? = null
    @Volatile private var testWifi: WifiLink? = null

    val app = AppClient(::send)
    private val counters = StreamStats()
    private val statsState = MutableStateFlow<StatsSnapshot?>(null)
    val stats: StateFlow<StatsSnapshot?> = statsState.asStateFlow()
    private val decoder = VideoDecoder(counters::onDecoded)
    private val audio = AudioPlayer()
    private val sender = Executors.newSingleThreadScheduledExecutor()
    private val reader = Thread(::run, "xenon-reader")

    @Volatile private var client: XenonClient? = null
    @Volatile private var pinRequest: CompletableFuture<String?>? = null
    @Volatile private var closed = false
    @Volatile private var pinSubmitted = false
    @Volatile private var serverName = engineName
    private var lastKeyframeRequest = 0L

    fun start() = reader.start()

    fun submitPin(pin: String?) {
        if (pin != null) {
            pinSubmitted = true
            state.value = StreamState.Connecting
        }
        pinRequest?.complete(pin)
    }

    fun send(frame: Frame) {
        if (closed) return
        sender.execute { runCatching { client?.send(frame) } }
    }

    fun applySettings(prefs: StreamPrefs) {
        if ((state.value as? StreamState.Streaming)?.supports(FEATURE_STREAM_SETTINGS) == true) {
            send(prefs.frame(request.screenWidth, request.screenHeight))
        }
    }

    fun startConnectionTest(wifi: WifiLink?) {
        val streaming = state.value as? StreamState.Streaming ?: return
        if (!streaming.supports(FEATURE_PROBE) || test.value == ConnectionTestState.Running || closed) return
        testWifi = wifi
        probe = ProbeMeter()
        test.value = ConnectionTestState.Running
        repeat(TEST_PINGS) { index ->
            sender.schedule(
                { runCatching { client?.send(ClientMessages.ping(System.nanoTime() / 1_000)) } },
                index * TEST_PING_SPACING_MS,
                TimeUnit.MILLISECONDS,
            )
        }
        sender.schedule({ runCatching { client?.send(ClientMessages.probe(PROBE_BYTES)) } }, TEST_PINGS * TEST_PING_SPACING_MS, TimeUnit.MILLISECONDS)
        sender.schedule({
            if (test.value == ConnectionTestState.Running) {
                probe = null
                test.value = ConnectionTestState.Failed("The connection test timed out.")
            }
        }, TEST_TIMEOUT_MS, TimeUnit.MILLISECONDS)
    }

    fun attachSurface(surface: Surface?) {
        decoder.setSurface(surface)
        if (surface != null) requestKeyframe(force = true)
    }

    fun close() {
        if (closed) return
        closed = true
        pinRequest?.complete(null)
        app.failAll("Disconnected from the PC.")
        sender.execute { client?.close() }
        sender.shutdown()
        reader.interrupt()
        decoder.release()
        audio.release()
    }

    private val pairing = PairingHandler { digits, secondsLeft ->
        if (invitePin != null) {
            pinSubmitted = true
            return@PairingHandler invitePin
        }
        val request = CompletableFuture<String?>()
        pinRequest = request
        state.value = StreamState.Pairing(digits, secondsLeft)
        if (closed) null else request.get()
    }

    private fun connect(): XenonClient {
        val key = "${request.host}:${request.port}"
        val version = if (key in legacyEngines) LEGACY_PROTOCOL_VERSION else PROTOCOL_VERSION
        return try {
            XenonClient.connect(request.copy(version = version), identity(), trustStore.fingerprints, pairing)
        } catch (error: XenonException) {
            val fallback = XenonClient.fallbackVersion(version, error) ?: throw error
            legacyEngines += key
            XenonClient.connect(request.copy(version = fallback), identity(), trustStore.fingerprints, pairing)
        }
    }

    private fun run() {
        try {
            val connected = connect()
            client = connected
            if (closed) return connected.close()
            serverName = connected.serverName.ifEmpty { engineName }
            trustStore.add(PairedEngine(connected.engineFingerprint, serverName, request.host, request.port))
            state.value = StreamState.Streaming(
                serverName,
                connected.engineFingerprint,
                connected.features,
                videoActive = !connected.supports(FEATURE_APP_CHANNEL),
            )
            applySettings(prefsStore.get(connected.engineFingerprint))
            connected.setReadTimeout(READ_TIMEOUT_MS)
            sender.scheduleWithFixedDelay(
                { runCatching { connected.send(ClientMessages.ping(System.nanoTime() / 1_000)) } },
                PING_INTERVAL_MS, PING_INTERVAL_MS, TimeUnit.MILLISECONDS,
            )
            sender.scheduleWithFixedDelay(::publishStats, 0, STATS_INTERVAL_MS, TimeUnit.MILLISECONDS)
            requestKeyframe(force = true)
            while (!closed) handle(connected.receive())
        } catch (error: Exception) {
            app.failAll("Disconnected from the PC.")
            if (!closed) state.value = ended(error)
        } finally {
            if (!closed) audio.release()
        }
    }

    private fun handle(message: ServerMessage) {
        when (message) {
            is ServerMessage.VideoFormat -> {
                state.update { (it as? StreamState.Streaming)?.copy(width = message.width, height = message.height) ?: it }
                decoder.setSize(message.width, message.height)
            }
            is ServerMessage.VideoFrame -> {
                counters.onVideoBytes(message.data.size)
                if (decoder.decode(message.data, message.ptsUs, message.keyframe)) requestKeyframe()
            }
            is ServerMessage.AudioFormat ->
                if (message.encoding == AUDIO_PCM_S16LE) audio.configure(message.sampleRate, message.channels)
            is ServerMessage.AudioFrame -> audio.write(message.data)
            is ServerMessage.Bye -> throw StreamEnded(message.reason)
            is ServerMessage.Pong -> latency.add((System.nanoTime() / 1_000 - message.clientTime) / 1_000.0)
            is ServerMessage.ProbeData -> probe?.onData(message.size, System.nanoTime())
            is ServerMessage.ProbeDone -> finishConnectionTest()
            is ServerMessage.AppReply -> app.onReply(message.id, message.more, message.chunk)
            is ServerMessage.AppEvent -> app.onEvent(message.body)
            is ServerMessage.StreamActive -> {
                state.update { current ->
                    (current as? StreamState.Streaming)?.let {
                        if (message.active) it.copy(videoActive = true) else it.copy(videoActive = false, width = 0, height = 0)
                    } ?: current
                }
                if (message.active) requestKeyframe(force = true)
            }
            else -> Unit
        }
    }

    private fun finishConnectionTest() {
        val meter = probe ?: return
        probe = null
        val goodput = meter.goodputMbps(System.nanoTime())
        val rtt = latency.rttMs()
        test.value = if (goodput == null || rtt == null) {
            ConnectionTestState.Failed("The connection test didn't get enough data.")
        } else {
            ConnectionTestState.Done(ConnectionResult(goodput, rtt, latency.jitterMs() ?: 0.0, testWifi))
        }
    }

    private fun requestKeyframe(force: Boolean = false) {
        val now = System.currentTimeMillis()
        if (!force && now - lastKeyframeRequest < KEYFRAME_THROTTLE_MS) return
        lastKeyframeRequest = now
        counters.onKeyframeRequest()
        send(ClientMessages.requestKeyframe())
    }

    private fun publishStats() {
        val streaming = state.value as? StreamState.Streaming ?: return
        statsState.value = counters.snapshot(
            System.currentTimeMillis(),
            streaming.width,
            streaming.height,
            latency.rttMs(),
            latency.jitterMs(),
        )
    }

    private class StreamEnded(reason: String) : IOException(reason)

    companion object {
        private val legacyEngines: MutableSet<String> = ConcurrentHashMap.newKeySet()
    }

    private val knownEngine: Boolean
        get() = trustStore.engines.value.any { it.host == request.host && it.port == request.port }

    private fun ended(error: Exception): StreamState = when {
        error is StreamEnded -> StreamState.WaitingForGame(serverName, justPaired = pinSubmitted)
        client == null && knownEngine && (error is java.net.ConnectException || error is java.net.SocketTimeoutException) ->
            StreamState.WaitingForGame(serverName, justPaired = false)
        else -> failure(error)
    }

    private fun failure(error: Exception): StreamState.Ended = when (error) {
        is XenonException.PairingCancelled -> StreamState.Ended("Pairing was cancelled.")
        is XenonException.Rejected -> StreamState.Ended(
            when (error.reason) {
                RejectReason.NotPaired -> "This device isn't paired. In VNexus on your PC, open Settings, Remote Play and choose Pair Device."
                RejectReason.PairingFailed -> "Wrong PIN."
                RejectReason.PairingClosed -> "Pairing closed. Show a new PIN on the PC."
                RejectReason.Busy -> "Another device is already connected."
                RejectReason.UnsupportedVersion -> "This app and VNexus use different Remote Play versions. Update both."
                else -> error.message.orEmpty().replaceFirstChar { it.uppercase() }
            },
        )
        is XenonException.EngineNotAuthenticated -> StreamState.Ended("The PC could not prove its identity. Forget it and pair again.")
        is java.net.SocketTimeoutException -> StreamState.Ended("The connection to the PC timed out.")
        is java.net.ConnectException -> StreamState.Ended("Couldn't reach the PC. Check that it is on the same network.")
        else -> StreamState.Ended("The connection to the PC was lost.")
    }
}
