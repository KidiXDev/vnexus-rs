package com.kidixdev.vnexusplay.ui.engines

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider.AndroidViewModelFactory.Companion.APPLICATION_KEY
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.kidixdev.vnexusplay.AppContainer
import com.kidixdev.vnexusplay.VNexusPlayApp
import com.kidixdev.vnexusplay.data.DiscoveredEngine
import com.kidixdev.vnexusplay.data.PairedEngine
import com.kidixdev.vnexusplay.data.StreamPrefs
import com.kidixdev.vnexusplay.stream.ConnectionTestState
import com.kidixdev.vnexusplay.stream.runStandaloneConnectionTest
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex

private const val RESCAN_INTERVAL_MS = 4_000L

data class EngineItem(val engine: DiscoveredEngine, val paired: Boolean)

data class EnginesUiState(
    val scanning: Boolean = false,
    val scannedOnce: Boolean = false,
    val engines: List<EngineItem> = emptyList(),
    val paired: List<PairedEngine> = emptyList(),
)

class EnginesViewModel(
    private val container: AppContainer,
    private val screenWidth: Int,
    private val screenHeight: Int,
) : ViewModel() {
    private val discovery = container.discovery
    private val trustStore = container.trustStore
    private val streamPrefs = container.streamPrefs
    val updater = container.updater

    private val discovered = MutableStateFlow<List<DiscoveredEngine>?>(null)
    private val scanning = MutableStateFlow(false)
    private val scanLock = Mutex()

    private val testFlow = MutableStateFlow<ConnectionTestState>(ConnectionTestState.Idle)
    val connectionTest: StateFlow<ConnectionTestState> = testFlow.asStateFlow()
    private var testJob: Job? = null

    val state = combine(discovered, scanning, trustStore.engines) { found, busy, paired ->
        EnginesUiState(
            scanning = busy,
            scannedOnce = found != null,
            engines = found.orEmpty()
                .sortedBy { it.name.lowercase() }
                .map { engine -> EngineItem(engine, paired.any { it.fingerprint.startsWith(engine.id) }) },
            paired = paired,
        )
    }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), EnginesUiState())

    suspend fun scanContinuously() {
        while (true) {
            scan()
            delay(RESCAN_INTERVAL_MS)
        }
    }

    fun refresh() {
        viewModelScope.launch { scan() }
    }

    fun forget(engine: PairedEngine) {
        trustStore.remove(engine.fingerprint)
        streamPrefs.forget(engine.fingerprint)
    }

    fun prefs(engine: PairedEngine) = streamPrefs.get(engine.fingerprint)

    fun setPrefs(engine: PairedEngine, prefs: StreamPrefs) = streamPrefs.set(engine.fingerprint, prefs)

    fun testConnection(engine: PairedEngine) {
        if (testFlow.value is ConnectionTestState.Running) return
        testJob?.cancel()
        testJob = viewModelScope.launch {
            val outcome = runStandaloneConnectionTest(
                engine = engine,
                deviceName = container.deviceName,
                screenWidth = screenWidth,
                screenHeight = screenHeight,
                identity = { container.identity },
                trustedFingerprints = trustStore.fingerprints,
                wifi = container.wifi(),
                onProgress = { progress -> testFlow.value = progress },
            )
            testFlow.value = outcome
        }
    }

    fun resetConnectionTest() {
        testJob?.cancel()
        testJob = null
        testFlow.value = ConnectionTestState.Idle
    }

    private suspend fun scan() {
        if (!scanLock.tryLock()) return
        scanning.value = true
        try {
            discovered.value = discovery.scan()
        } finally {
            scanning.value = false
            scanLock.unlock()
        }
    }

    companion object {
        val Factory = viewModelFactory {
            initializer {
                val app = this[APPLICATION_KEY] as VNexusPlayApp
                val metrics = app.resources.displayMetrics
                EnginesViewModel(
                    app.container,
                    maxOf(metrics.widthPixels, metrics.heightPixels),
                    minOf(metrics.widthPixels, metrics.heightPixels),
                )
            }
        }
    }
}
