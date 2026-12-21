package com.kidixdev.vnexusplay.ui.engines

import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider.AndroidViewModelFactory.Companion.APPLICATION_KEY
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import com.kidixdev.vnexusplay.VNexusPlayApp
import com.kidixdev.vnexusplay.data.DiscoveredEngine
import com.kidixdev.vnexusplay.data.EngineDiscovery
import com.kidixdev.vnexusplay.data.PairedEngine
import com.kidixdev.vnexusplay.data.TrustStore
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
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
    private val discovery: EngineDiscovery,
    private val trustStore: TrustStore,
) : ViewModel() {
    private val discovered = MutableStateFlow<List<DiscoveredEngine>?>(null)
    private val scanning = MutableStateFlow(false)
    private val scanLock = Mutex()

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

    fun forget(engine: PairedEngine) = trustStore.remove(engine.fingerprint)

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
                val container = (this[APPLICATION_KEY] as VNexusPlayApp).container
                EnginesViewModel(container.discovery, container.trustStore)
            }
        }
    }
}
