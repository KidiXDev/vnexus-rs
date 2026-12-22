package com.kidixdev.vnexusplay.ui.companion

import com.kidixdev.vnexusplay.stream.AppCallException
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

private const val SEARCH_DELAY_MS = 280L

data class LibraryUi(
    val items: List<GameItem> = emptyList(),
    val loading: Boolean = false,
    val refreshing: Boolean = false,
    val initialLoad: Boolean = true,
    val hasLoadedOnce: Boolean = false,
    val end: Boolean = false,
    val error: String? = null,
    val search: String = "",
    val filter: LibraryFilter = LibraryFilter.All,
    val sort: LibrarySort = LibrarySort.LastPlayed,
    val running: Set<String> = emptySet(),
    val exclusiveFullscreen: Boolean = false,
    val filteredCount: Long? = null,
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
        val alreadyLoaded = ui.value.hasLoadedOnce
        ui.update {
            if (alreadyLoaded) {
                // Keep current items visible while fetching the new query so changing filters never flashes skeletons
                it.copy(end = false, error = null, loading = true, refreshing = true, initialLoad = false)
            } else {
                it.copy(items = emptyList(), end = false, error = null, loading = true, refreshing = false, initialLoad = true)
            }
        }
        job = scope.launch {
            if (delayMs > 0) delay(delayMs)
            fetchPage(replace = true)
        }
        refreshRunning()
    }

    fun loadMore() {
        val current = ui.value
        if (job?.isActive == true || current.end || current.error != null || current.refreshing) return
        job = scope.launch { fetchPage(replace = false) }
    }

    fun search(text: String) {
        if (text == ui.value.search) return
        ui.update { it.copy(search = text) }
        refresh(SEARCH_DELAY_MS)
    }

    fun filter(filter: LibraryFilter) {
        if (filter == ui.value.filter) return
        ui.update { it.copy(filter = filter) }
        refresh()
    }

    fun sort(sort: LibrarySort) {
        if (sort == ui.value.sort) return
        ui.update { it.copy(sort = sort) }
        refresh()
    }

    fun clearFilters() {
        ui.update { it.copy(search = "", filter = LibraryFilter.All) }
        refresh()
    }

    fun setFavoriteLocal(gameId: String, favorite: Boolean) {
        ui.update { current ->
            val updated = current.items.map { item ->
                if (item.id == gameId) item.copy(favorite = favorite) else item
            }
            if (current.filter == LibraryFilter.Favorite && !favorite) {
                current.copy(items = updated.filterNot { it.id == gameId })
            } else {
                current.copy(items = updated)
            }
        }
    }

    fun refreshRunning() {
        scope.launch {
            runCatching { app().call("session.current") }.onSuccess { result ->
                val running = result?.optJSONArray("running") ?: return@onSuccess
                ui.update {
                    it.copy(
                        running = (0 until running.length()).mapTo(HashSet()) { index -> running.getString(index) },
                        exclusiveFullscreen = result.optBoolean("exclusiveFullscreen"),
                    )
                }
            }
        }
    }

    private suspend fun fetchPage(replace: Boolean) {
        val current = ui.value
        ui.update { it.copy(loading = true, error = null) }
        val params = buildMap<String, Any?> {
            put("search", current.search)
            if (current.filter != LibraryFilter.All) put("filter", current.filter.key)
            put("sort", current.sort.key)
            put("direction", current.sort.direction)
            put("cursor", cursor)
        }
        runCatching { app().call("library.list", params) }
            .onSuccess { result ->
                val items = result?.optJSONArray("items")
                val page = (0 until (items?.length() ?: 0)).map { items!!.getJSONObject(it).toGameItem() }
                cursor = result?.stringOrNull("nextCursor")
                val total = result?.longOrNull("filteredCount")
                ui.update {
                    it.copy(
                        items = if (replace) page else appendPage(it.items, page),
                        end = cursor == null,
                        loading = false,
                        refreshing = false,
                        initialLoad = false,
                        hasLoadedOnce = true,
                        filteredCount = total ?: if (replace && cursor == null) page.size.toLong() else it.filteredCount,
                    )
                }
            }
            .onFailure { error ->
                if (error is CancellationException) throw error
                val friendly = if (error is AppCallException && error.code == "unsupported" && current.filter != LibraryFilter.All) {
                    "Update VNexus on your PC to filter by ${current.filter.label}."
                } else {
                    error.message ?: "The library couldn't be loaded."
                }
                ui.update {
                    it.copy(
                        items = if (replace) emptyList() else it.items,
                        loading = false,
                        refreshing = false,
                        initialLoad = false,
                        error = friendly,
                    )
                }
            }
    }
}
