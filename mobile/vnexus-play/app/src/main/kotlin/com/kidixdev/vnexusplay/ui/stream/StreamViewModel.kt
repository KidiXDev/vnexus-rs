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
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

private const val WAITING_RETRY_MS = 3_000L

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
    )
    private val session = MutableStateFlow(newSession())
    private val waiting = MutableStateFlow<StreamState.WaitingForGame?>(null)
    private var surface: Surface? = null

    @OptIn(ExperimentalCoroutinesApi::class)
    private val sessionStates = session.flatMapLatest { it.states }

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
        StreamSession(request, engineName, { container.identity }, container.trustStore).also { it.start() }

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
