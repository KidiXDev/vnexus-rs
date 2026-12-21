package com.kidixdev.vnexusplay.stream

import android.view.Surface
import com.kidixdev.vnexusplay.data.PairedEngine
import com.kidixdev.vnexusplay.data.TrustStore
import com.kidixdev.vnexusplay.xenon.AUDIO_PCM_S16LE
import com.kidixdev.vnexusplay.xenon.ClientIdentity
import com.kidixdev.vnexusplay.xenon.ClientMessages
import com.kidixdev.vnexusplay.xenon.ConnectRequest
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
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

private const val READ_TIMEOUT_MS = 10_000
private const val PING_INTERVAL_MS = 2_000L
private const val KEYFRAME_THROTTLE_MS = 500L

sealed interface StreamState {
    data object Connecting : StreamState
    data class Pairing(val digits: Int, val secondsLeft: Long) : StreamState
    data class Streaming(val serverName: String, val width: Int = 0, val height: Int = 0) : StreamState
    data class WaitingForGame(val serverName: String, val justPaired: Boolean) : StreamState
    data class Ended(val message: String, val canRetry: Boolean = true) : StreamState
}

class StreamSession(
    private val request: ConnectRequest,
    private val engineName: String,
    private val identity: () -> ClientIdentity,
    private val trustStore: TrustStore,
) {
    private val state = MutableStateFlow<StreamState>(StreamState.Connecting)
    val states: StateFlow<StreamState> = state.asStateFlow()

    private val decoder = VideoDecoder()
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

    fun attachSurface(surface: Surface?) {
        decoder.setSurface(surface)
        if (surface != null) requestKeyframe(force = true)
    }

    fun close() {
        if (closed) return
        closed = true
        pinRequest?.complete(null)
        sender.execute { client?.close() }
        sender.shutdown()
        reader.interrupt()
        decoder.release()
        audio.release()
    }

    private val pairing = PairingHandler { digits, secondsLeft ->
        val request = CompletableFuture<String?>()
        pinRequest = request
        state.value = StreamState.Pairing(digits, secondsLeft)
        if (closed) null else request.get()
    }

    private fun run() {
        try {
            val connected = XenonClient.connect(request, identity(), trustStore.fingerprints, pairing)
            client = connected
            if (closed) return connected.close()
            serverName = connected.serverName.ifEmpty { engineName }
            trustStore.add(PairedEngine(connected.engineFingerprint, serverName, request.host, request.port))
            state.value = StreamState.Streaming(serverName)
            connected.setReadTimeout(READ_TIMEOUT_MS)
            sender.scheduleWithFixedDelay(
                { runCatching { connected.send(ClientMessages.ping(System.nanoTime() / 1_000)) } },
                PING_INTERVAL_MS, PING_INTERVAL_MS, TimeUnit.MILLISECONDS,
            )
            requestKeyframe(force = true)
            while (!closed) handle(connected.receive())
        } catch (error: Exception) {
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
            is ServerMessage.VideoFrame ->
                if (decoder.decode(message.data, message.ptsUs, message.keyframe)) requestKeyframe()
            is ServerMessage.AudioFormat ->
                if (message.encoding == AUDIO_PCM_S16LE) audio.configure(message.sampleRate, message.channels)
            is ServerMessage.AudioFrame -> audio.write(message.data)
            is ServerMessage.Bye -> throw StreamEnded(message.reason)
            else -> Unit
        }
    }

    private fun requestKeyframe(force: Boolean = false) {
        val now = System.currentTimeMillis()
        if (!force && now - lastKeyframeRequest < KEYFRAME_THROTTLE_MS) return
        lastKeyframeRequest = now
        send(ClientMessages.requestKeyframe())
    }

    private class StreamEnded(reason: String) : IOException(reason)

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
