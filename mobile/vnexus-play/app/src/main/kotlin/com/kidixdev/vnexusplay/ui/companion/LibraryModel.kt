package com.kidixdev.vnexusplay.ui.companion

import com.kidixdev.vnexusplay.stream.AppClient
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

private const val SEARCH_DELAY_MS = 300L

data class LibraryUi(
    val items: List<GameItem> = emptyList(),
    val loading: Boolean = false,
    val end: Boolean = false,
    val error: String? = null,
    val search: String = "",
    val sort: LibrarySort = LibrarySort.LastPlayed,
    val running: Set<String> = emptySet(),
)

/** The phone's view of the PC library, paged with the PC's keyset cursors. */
class LibraryModel(private val scope: CoroutineScope, private val app: () -> AppClient) {
    private val ui = MutableStateFlow(LibraryUi())
    val state: StateFlow<LibraryUi> = ui.asStateFlow()
    private var cursor: String? = null
    private var job: Job? = null

    fun refresh(delayMs: Long = 0) {
        job?.cancel()
        cursor = null
        ui.update { it.copy(items = emptyList(), end = false, error = null) }
        job = scope.launch {
            delay(delayMs)
            fetchPage()
        }
        refreshRunning()
    }

    fun loadMore() {
        val current = ui.value
        if (job?.isActive == true || current.end || current.error != null) return
        job = scope.launch { fetchPage() }
    }

    fun search(text: String) {
        ui.update { it.copy(search = text) }
        refresh(SEARCH_DELAY_MS)
    }

    fun sort(sort: LibrarySort) {
        ui.update { it.copy(sort = sort) }
        refresh()
    }

    fun refreshRunning() {
        scope.launch {
            runCatching { app().call("session.current") }.onSuccess { result ->
                val running = result?.optJSONArray("running") ?: return@onSuccess
                ui.update { it.copy(running = (0 until running.length()).mapTo(HashSet()) { index -> running.getString(index) }) }
            }
        }
    }

    private suspend fun fetchPage() {
        val current = ui.value
        ui.update { it.copy(loading = true) }
        val params = mapOf(
            "search" to current.search,
            "sort" to current.sort.key,
            "direction" to current.sort.direction,
            "cursor" to cursor,
        )
        runCatching { app().call("library.list", params) }
            .onSuccess { result ->
                val items = result?.optJSONArray("items")
                val page = (0 until (items?.length() ?: 0)).map { items!!.getJSONObject(it).toGameItem() }
                cursor = result?.stringOrNull("nextCursor")
                ui.update { it.copy(items = appendPage(it.items, page), end = cursor == null, loading = false) }
            }
            .onFailure { error ->
                if (error is CancellationException) throw error
                ui.update { it.copy(loading = false, error = error.message ?: "The library couldn't be loaded.") }
            }
    }
}
