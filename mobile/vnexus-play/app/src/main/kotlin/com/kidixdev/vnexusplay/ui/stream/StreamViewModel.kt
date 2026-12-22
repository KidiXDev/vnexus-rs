package com.kidixdev.vnexusplay.ui.stream

import android.view.Surface
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider.AndroidViewModelFactory.Companion.APPLICATION_KEY
import androidx.lifecycle.createSavedStateHandle
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.kidixdev.vnexusplay.AppContainer
import com.kidixdev.vnexusplay.VNexusPlayApp
import com.kidixdev.vnexusplay.data.StreamPrefs
import android.util.Base64
import com.kidixdev.vnexusplay.stream.ConnectionTestState
import com.kidixdev.vnexusplay.stream.DEFAULT_CALL_TIMEOUT_MS
import com.kidixdev.vnexusplay.stream.GamepadPrefs
import com.kidixdev.vnexusplay.ui.companion.LibraryModel
import com.kidixdev.vnexusplay.ui.companion.stringOrNull
import org.json.JSONObject
import com.kidixdev.vnexusplay.stream.StreamSession
import com.kidixdev.vnexusplay.stream.StreamState
import com.kidixdev.vnexusplay.xenon.ConnectRequest
import com.kidixdev.vnexusplay.xenon.Frame
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.shareIn
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

private const val WAITING_RETRY_MS = 3_000L
private const val TRANSLATE_TIMEOUT_MS = 180_000L

class StreamViewModel(
    savedState: SavedStateHandle,
    private val container: AppContainer,
    private val screenWidth: Int,
    private val screenHeight: Int,
) : ViewModel() {
    val engineName: String = checkNotNull(savedState["name"])
    private val request = ConnectRequest(
        host = checkNotNull(savedState["host"]),
        port = checkNotNull(savedState["port"]),
        deviceName = container.deviceName,
        screenWidth = screenWidth,
        screenHeight = screenHeight,
        expectedFingerprint = savedState["fp"],
    )
    private val invitePin: String? = savedState["pin"]
    private val session = MutableStateFlow(newSession())
    private val waiting = MutableStateFlow<StreamState.WaitingForGame?>(null)
    private var surface: Surface? = null

    @OptIn(ExperimentalCoroutinesApi::class)
    private val sessionStates = session.flatMapLatest { it.states }

    @OptIn(ExperimentalCoroutinesApi::class)
    val events = session.flatMapLatest { it.app.events }
        .shareIn(viewModelScope, SharingStarted.Eagerly)

    val library = LibraryModel(viewModelScope) { session.value.app }
    val walkthroughs = container.walkthroughs

    suspend fun call(
        method: String,
        params: Map<String, Any?> = emptyMap(),
        timeoutMs: Long = if (method == "walkthrough.translate") TRANSLATE_TIMEOUT_MS else DEFAULT_CALL_TIMEOUT_MS,
    ): JSONObject? =
        session.value.app.call(method, params, timeoutMs)

    fun cachedCover(key: String) = container.covers.cached(key)

    suspend fun cover(key: String, gameId: String, large: Boolean = false) = container.covers.load(key) {
        val params = if (large) mapOf("id" to gameId, "size" to "large") else mapOf("id" to gameId)
        val response = runCatching { call("game.cover", params) }
            .recoverCatching { if (large) call("game.cover", mapOf("id" to gameId)) else throw it }
            .getOrNull()
        response?.stringOrNull("webpBase64")?.let { Base64.decode(it, Base64.DEFAULT) }
    }

    fun cachedRemoteImage(url: String, maxDimension: Int) = container.remoteImages.cached(url, maxDimension)

    suspend fun remoteImage(url: String, maxDimension: Int = 720) = container.remoteImages.load(url, maxDimension)

    @OptIn(ExperimentalCoroutinesApi::class)
    val tests = session.flatMapLatest { it.tests }
        .stateIn(viewModelScope, SharingStarted.Eagerly, ConnectionTestState.Idle)

    val state = combine(sessionStates, waiting) { current, idle ->
        if (idle != null && (current == StreamState.Connecting || current is StreamState.WaitingForGame)) idle else current
    }.stateIn(viewModelScope, SharingStarted.Eagerly, StreamState.Connecting)

    init {
        viewModelScope.launch {
            sessionStates.collect { current ->
                when (current) {
                    is StreamState.WaitingForGame -> {
                        if (waiting.value == null) waiting.value = current
                        delay(WAITING_RETRY_MS)
                        retry()
                    }
                    StreamState.Connecting -> Unit
                    else -> waiting.value = null
                }
            }
        }
    }

    fun send(frame: Frame) = session.value.send(frame)

    fun submitPin(pin: String?) = session.value.submitPin(pin)

    @OptIn(ExperimentalCoroutinesApi::class)
    val stats = session.flatMapLatest { it.stats }
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(), null)

    val showStats = MutableStateFlow(container.streamPrefs.showStats)

    fun toggleStats() {
        showStats.value = !showStats.value
        container.streamPrefs.showStats = showStats.value
    }

    val gamepadPrefs = MutableStateFlow(container.streamPrefs.gamepad)

    fun updateGamepad(prefs: GamepadPrefs) {
        gamepadPrefs.value = prefs
        container.streamPrefs.gamepad = prefs
    }

    fun prefs(fingerprint: String) = container.streamPrefs.get(fingerprint)

    fun updatePrefs(fingerprint: String, prefs: StreamPrefs) {
        container.streamPrefs.set(fingerprint, prefs)
        session.value.applySettings(prefs)
    }

    fun testConnection() = session.value.startConnectionTest(container.wifi())

    fun attachSurface(surface: Surface?) {
        this.surface = surface
        session.value.attachSurface(surface)
    }

    fun retry() {
        session.value.close()
        session.value = newSession().also { it.attachSurface(surface) }
    }

    override fun onCleared() = session.value.close()

    private fun newSession() =
        StreamSession(request, engineName, { container.identity }, container.trustStore, container.streamPrefs, invitePin)
            .also { it.start() }

    companion object {
        val Factory = viewModelFactory {
            initializer {
                val app = this[APPLICATION_KEY] as VNexusPlayApp
                val metrics = app.resources.displayMetrics
                StreamViewModel(
                    createSavedStateHandle(),
                    app.container,
                    maxOf(metrics.widthPixels, metrics.heightPixels),
                    minOf(metrics.widthPixels, metrics.heightPixels),
                )
            }
        }
    }
}
