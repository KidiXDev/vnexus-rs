package com.kidixdev.vnexusplay.ui.companion

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.ui.components.CoverBadge
import com.kidixdev.vnexusplay.ui.components.EmptyStateView
import com.kidixdev.vnexusplay.ui.components.ErrorStateView
import com.kidixdev.vnexusplay.ui.components.ShimmerBox
import com.kidixdev.vnexusplay.ui.components.ShimmerState
import com.kidixdev.vnexusplay.ui.components.StatusPill
import com.kidixdev.vnexusplay.ui.components.rememberShimmerState
import com.kidixdev.vnexusplay.ui.theme.FavoriteRed
import com.kidixdev.vnexusplay.ui.theme.SignalGreen
import com.kidixdev.vnexusplay.ui.theme.VNexusBlueInk
import com.kidixdev.vnexusplay.ui.theme.VNexusBlueWash
import com.kidixdev.vnexusplay.ui.theme.appBackground
import com.kidixdev.vnexusplay.ui.theme.tabular
import kotlinx.coroutines.delay

private const val LOAD_AHEAD = 12
private const val SKELETON_CARD_COUNT = 9

@Composable
fun Cover(
    key: String?,
    load: suspend () -> ImageBitmap?,
    modifier: Modifier = Modifier,
    cached: ((String) -> ImageBitmap?)? = null,
    titleFallback: String? = null,
    shape: Shape = MaterialTheme.shapes.medium,
) {
    val initial = remember(key) { key?.let { cached?.invoke(it) } }
    var image by remember(key) { mutableStateOf(initial) }
    var loading by remember(key) { mutableStateOf(key != null && initial == null) }

    LaunchedEffect(key) {
        if (key == null) {
            image = null
            loading = false
            return@LaunchedEffect
        }
        if (image != null) {
            loading = false
            return@LaunchedEffect
        }
        loading = true
        image = load()
        loading = false
    }

    val imageAlpha by animateFloatAsState(
        targetValue = if (image != null) 1f else 0f,
        animationSpec = tween(220),
        label = "cover-alpha",
    )
    val colors = MaterialTheme.colorScheme

    Box(
        modifier = modifier
            .clip(shape)
            .background(colors.surfaceContainerHigh),
        contentAlignment = Alignment.Center,
    ) {
        when {
            image != null -> Image(
                bitmap = image!!,
                contentDescription = titleFallback,
                contentScale = ContentScale.Crop,
                modifier = Modifier.fillMaxSize().alpha(imageAlpha),
            )
            loading -> ShimmerBox(Modifier.fillMaxSize(), shape = shape)
            else -> Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(
                        Brush.linearGradient(
                            listOf(colors.surfaceContainerHigh, colors.surfaceContainer),
                        ),
                    )
                    .padding(10.dp),
                contentAlignment = Alignment.Center,
            ) {
                Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Icon(
                        painterResource(R.drawable.ic_library),
                        contentDescription = null,
                        tint = colors.onSurfaceVariant.copy(alpha = 0.45f),
                        modifier = Modifier.size(28.dp),
                    )
                    if (!titleFallback.isNullOrBlank()) {
                        Text(
                            text = titleFallback,
                            style = MaterialTheme.typography.labelSmall,
                            color = colors.onSurfaceVariant.copy(alpha = 0.7f),
                            textAlign = TextAlign.Center,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LibraryScreen(
    serverName: String,
    library: LibraryUi,
    resumeGame: GameItem?,
    resumeTitle: String?,
    onSearch: (String) -> Unit,
    onFilter: (LibraryFilter) -> Unit,
    onSort: (LibrarySort) -> Unit,
    onClearFilters: () -> Unit,
    onLoadMore: () -> Unit,
    onRetry: () -> Unit,
    onOpen: (GameItem) -> Unit,
    onResume: () -> Unit,
    onSettings: (() -> Unit)? = null,
    onDisconnect: () -> Unit,
    cachedCover: (String) -> ImageBitmap?,
    cover: suspend (GameItem) -> ImageBitmap?,
) {
    val grid = rememberLazyGridState()
    val scrollBehavior = TopAppBarDefaults.pinnedScrollBehavior()
    val nearEnd by remember {
        derivedStateOf {
            val last = grid.layoutInfo.visibleItemsInfo.lastOrNull()?.index ?: 0
            grid.layoutInfo.totalItemsCount > 0 && last >= grid.layoutInfo.totalItemsCount - LOAD_AHEAD
        }
    }
    LaunchedEffect(grid, library.items.size, library.loading) {
        snapshotFlow { nearEnd }.collect { if (it && !library.loading) onLoadMore() }
    }

    val colors = MaterialTheme.colorScheme
    val countLabel = library.filteredCount?.let { count ->
        "$count ${if (count == 1L) "game" else "games"}"
    }

    Scaffold(
        modifier = Modifier.appBackground().nestedScroll(scrollBehavior.nestedScrollConnection),
        containerColor = Color.Transparent,
        contentColor = colors.onBackground,
        topBar = {
            TopAppBar(
                title = {
                    Column {
                        Text(
                            text = serverName,
                            style = MaterialTheme.typography.titleMedium,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            Box(Modifier.size(6.dp).clip(CircleShape).background(SignalGreen))
                            Text(
                                text = if (countLabel != null) "Connected · $countLabel" else "Connected",
                                style = MaterialTheme.typography.labelSmall.tabular(),
                                color = colors.onSurfaceVariant,
                                maxLines = 1,
                            )
                        }
                    }
                },
                navigationIcon = {
                    IconButton(onClick = onDisconnect) {
                        Icon(painterResource(R.drawable.ic_back), contentDescription = "Disconnect")
                    }
                },
                actions = {
                    if (onSettings != null) {
                        IconButton(onClick = onSettings) {
                            Icon(painterResource(R.drawable.ic_tune), contentDescription = "Remote Play Settings")
                        }
                    }
                    SortMenu(library.sort, onSort)
                    IconButton(onClick = onRetry, enabled = !library.loading) {
                        Icon(painterResource(R.drawable.ic_refresh), contentDescription = "Refresh Library")
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = Color.Transparent,
                    scrolledContainerColor = colors.surfaceContainer.copy(alpha = 0.96f),
                ),
                scrollBehavior = scrollBehavior,
            )
        },
    ) { padding ->
        val shimmer = rememberShimmerState()
        val isScrolled by remember {
            derivedStateOf { grid.firstVisibleItemIndex > 0 || grid.firstVisibleItemScrollOffset > 0 }
        }
        var showRefreshBar by remember { mutableStateOf(false) }
        LaunchedEffect(library.refreshing) {
            if (library.refreshing) {
                delay(150)
                showRefreshBar = true
            } else {
                showRefreshBar = false
            }
        }
        LaunchedEffect(library.filter, library.sort) {
            if (grid.firstVisibleItemIndex > 0 || grid.firstVisibleItemScrollOffset > 0) {
                grid.scrollToItem(0)
            }
        }
        Column(modifier = Modifier.fillMaxSize().padding(padding)) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(if (isScrolled) colors.surfaceContainer.copy(alpha = 0.96f) else Color.Transparent)
                    .padding(horizontal = 16.dp, vertical = 10.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                SearchField(value = library.search, onValueChange = onSearch)
                FilterRow(selected = library.filter, onSelect = onFilter)
            }
            if (showRefreshBar) {
                LinearProgressIndicator(
                    modifier = Modifier.fillMaxWidth().height(2.dp),
                    color = colors.primary,
                    trackColor = colors.outlineVariant.copy(alpha = 0.5f),
                )
            } else if (isScrolled) {
                HorizontalDivider(color = colors.outlineVariant)
            }

            LazyVerticalGrid(
                columns = GridCells.Adaptive(116.dp),
                state = grid,
                modifier = Modifier.weight(1f).fillMaxWidth(),
                contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 28.dp),
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                if (resumeTitle != null) {
                    item(key = "resume", span = { GridItemSpan(maxLineSpan) }) {
                        ResumeCard(
                            title = resumeTitle,
                            game = resumeGame,
                            cachedCover = cachedCover,
                            cover = cover,
                            onResume = onResume,
                        )
                    }
                }

                if (library.initialLoad && library.loading && library.items.isEmpty()) {
                    items(SKELETON_CARD_COUNT, key = { "skeleton-$it" }) {
                        GameCardSkeleton(shimmer)
                    }
                } else {
                    items(library.items, key = { it.id }) { game ->
                        GamePosterCard(
                            game = game,
                            running = game.id in library.running,
                            cachedCover = cachedCover,
                            cover = { cover(game) },
                            onClick = { onOpen(game) },
                            modifier = Modifier.animateItem(),
                        )
                    }
                }

                item(key = "footer", span = { GridItemSpan(maxLineSpan) }) {
                    LibraryFooter(
                        library = library,
                        onRetry = onRetry,
                        onClearFilters = onClearFilters,
                    )
                }
            }
        }
    }
}

@Composable
private fun SearchField(value: String, onValueChange: (String) -> Unit) {
    val colors = MaterialTheme.colorScheme
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        placeholder = { Text("Search visual novels...", color = colors.onSurfaceVariant) },
        leadingIcon = {
            Icon(
                painterResource(R.drawable.ic_search),
                contentDescription = null,
                tint = colors.onSurfaceVariant,
                modifier = Modifier.size(20.dp),
            )
        },
        trailingIcon = if (value.isNotEmpty()) {
            {
                IconButton(onClick = { onValueChange("") }) {
                    Icon(
                        painterResource(R.drawable.ic_close),
                        contentDescription = "Clear search",
                        tint = colors.onSurfaceVariant,
                        modifier = Modifier.size(18.dp),
                    )
                }
            }
        } else {
            null
        },
        singleLine = true,
        keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
        shape = MaterialTheme.shapes.medium,
        colors = OutlinedTextFieldDefaults.colors(
            focusedContainerColor = colors.surfaceContainerLow,
            unfocusedContainerColor = colors.surfaceContainerLow,
            focusedBorderColor = colors.primary,
            unfocusedBorderColor = colors.outlineVariant,
            cursorColor = colors.primary,
        ),
        modifier = Modifier.fillMaxWidth(),
    )
}

@Composable
private fun FilterRow(selected: LibraryFilter, onSelect: (LibraryFilter) -> Unit) {
    val colors = MaterialTheme.colorScheme
    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        items(LibraryFilter.entries, key = { it.key }) { option ->
            val active = option == selected
            val bg by animateColorAsState(
                if (active) VNexusBlueWash else colors.surfaceContainer,
                tween(180),
                label = "filter-bg",
            )
            val border by animateColorAsState(
                if (active) colors.primary.copy(alpha = 0.55f) else colors.outlineVariant,
                tween(180),
                label = "filter-border",
            )
            val textColor by animateColorAsState(
                if (active) VNexusBlueInk else colors.onSurfaceVariant,
                tween(180),
                label = "filter-text",
            )
            Surface(
                onClick = { onSelect(option) },
                shape = MaterialTheme.shapes.medium,
                color = bg,
                border = BorderStroke(1.dp, border),
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 7.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(5.dp),
                ) {
                    if (option == LibraryFilter.Favorite) {
                        Icon(
                            painterResource(if (active) R.drawable.ic_heart_filled else R.drawable.ic_heart),
                            contentDescription = null,
                            tint = if (active) FavoriteRed else textColor,
                            modifier = Modifier.size(14.dp),
                        )
                    } else if (option == LibraryFilter.Hidden) {
                        Icon(
                            painterResource(R.drawable.ic_eye_off),
                            contentDescription = null,
                            tint = textColor,
                            modifier = Modifier.size(14.dp),
                        )
                    } else if (option == LibraryFilter.Steam) {
                        Icon(
                            painterResource(R.drawable.ic_steam),
                            contentDescription = null,
                            tint = textColor,
                            modifier = Modifier.size(14.dp),
                        )
                    }
                    Text(option.label, style = MaterialTheme.typography.labelMedium, color = textColor)
                }
            }
        }
    }
}

@Composable
private fun GamePosterCard(
    game: GameItem,
    running: Boolean,
    cachedCover: (String) -> ImageBitmap?,
    cover: suspend () -> ImageBitmap?,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val posterShape = RoundedCornerShape(14.dp)

    Column(
        modifier = modifier
            .clip(posterShape)
            .clickable(onClick = onClick),
        verticalArrangement = Arrangement.spacedBy(7.dp),
    ) {
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .aspectRatio(2f / 3f)
                .clip(posterShape)
                .border(
                    width = 1.dp,
                    color = if (running) SignalGreen.copy(alpha = 0.55f) else colors.outlineVariant,
                    shape = posterShape,
                ),
        ) {
            Cover(
                key = game.coverKey,
                load = cover,
                cached = cachedCover,
                titleFallback = game.title,
                shape = posterShape,
                modifier = Modifier.fillMaxSize(),
            )

            // Bottom subtle gradient for crisp playtime pill readability
            if (game.playtimeSecs >= 60) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(52.dp)
                        .align(Alignment.BottomCenter)
                        .background(
                            Brush.verticalGradient(
                                listOf(Color.Transparent, Color(0xCC050914)),
                            ),
                        ),
                )
                Row(
                    modifier = Modifier
                        .align(Alignment.BottomStart)
                        .padding(horizontal = 8.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    Icon(
                        painterResource(R.drawable.ic_clock),
                        contentDescription = null,
                        tint = Color.White.copy(alpha = 0.85f),
                        modifier = Modifier.size(11.dp),
                    )
                    Text(
                        text = playtimeLabel(game.playtimeSecs),
                        style = MaterialTheme.typography.labelSmall.tabular(),
                        color = Color.White.copy(alpha = 0.92f),
                    )
                }
            }

            if (game.favorite) {
                CoverBadge(
                    icon = R.drawable.ic_heart_filled,
                    label = "Favorite",
                    tint = FavoriteRed,
                    modifier = Modifier.align(Alignment.TopStart).padding(6.dp),
                )
            }

            if (game.steam) {
                CoverBadge(
                    icon = R.drawable.ic_steam,
                    label = "Steam",
                    modifier = Modifier.align(Alignment.BottomEnd).padding(6.dp),
                )
            }

            if (running) {
                StatusPill(
                    text = "Live",
                    color = SignalGreen,
                    pulsing = true,
                    darkScrim = true,
                    modifier = Modifier.align(Alignment.TopEnd).padding(6.dp),
                )
            }
        }

        Column(modifier = Modifier.padding(horizontal = 2.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                text = game.title,
                style = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.SemiBold),
                color = colors.onSurface,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            if (game.developer.isNotBlank()) {
                Text(
                    text = game.developer,
                    style = MaterialTheme.typography.labelSmall,
                    color = colors.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
private fun GameCardSkeleton(shimmer: ShimmerState) {
    val posterShape = RoundedCornerShape(14.dp)
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        ShimmerBox(
            modifier = Modifier.fillMaxWidth().aspectRatio(2f / 3f),
            shape = posterShape,
            state = shimmer,
        )
        ShimmerBox(
            modifier = Modifier.fillMaxWidth(0.85f).height(14.dp),
            shape = RoundedCornerShape(6.dp),
            state = shimmer,
        )
        ShimmerBox(
            modifier = Modifier.fillMaxWidth(0.55f).height(11.dp),
            shape = RoundedCornerShape(6.dp),
            state = shimmer,
        )
    }
}

@Composable
private fun LibraryFooter(
    library: LibraryUi,
    onRetry: () -> Unit,
    onClearFilters: () -> Unit,
) {
    val hasActiveFilters = library.search.isNotBlank() || library.filter != LibraryFilter.All
    val loadingMore = !library.refreshing && library.loading && library.items.isNotEmpty()
    val empty = !library.refreshing && library.end && library.items.isEmpty()
    AnimatedContent(
        targetState = Triple(library.error, loadingMore, empty),
        transitionSpec = { fadeIn(tween(220)) togetherWith fadeOut(tween(140)) },
        label = "library-footer",
    ) { (error, isLoadingMore, isEmpty) ->
        when {
            error != null -> ErrorStateView(
                title = "Couldn't load library",
                message = error,
                onRetry = onRetry,
            )
            isLoadingMore -> Box(Modifier.fillMaxWidth().padding(vertical = 20.dp), contentAlignment = Alignment.Center) {
                CircularProgressIndicator(modifier = Modifier.size(26.dp), strokeWidth = 2.5.dp)
            }
            isEmpty -> EmptyStateView(
                icon = when {
                    library.filter == LibraryFilter.Hidden && library.search.isBlank() -> R.drawable.ic_eye_off
                    hasActiveFilters -> R.drawable.ic_search
                    else -> R.drawable.ic_library
                },
                title = when {
                    library.filter == LibraryFilter.Hidden && library.search.isBlank() -> "No hidden games"
                    hasActiveFilters -> "No matching games"
                    else -> "Your library is empty"
                },
                subtitle = when {
                    library.filter == LibraryFilter.Hidden && library.search.isBlank() ->
                        "Games you hide in VNexus on your PC will appear here."
                    hasActiveFilters -> "Try a different search term or reset your active filters."
                    else -> "Add visual novels in VNexus on your PC to browse and stream them here."
                },
                actionLabel = if (hasActiveFilters) "Clear Filters" else null,
                onAction = if (hasActiveFilters) onClearFilters else null,
            )
            else -> Spacer(Modifier.height(8.dp))
        }
    }
}

@Composable
private fun ResumeCard(
    title: String,
    game: GameItem?,
    cachedCover: (String) -> ImageBitmap?,
    cover: suspend (GameItem) -> ImageBitmap?,
    onResume: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Surface(
        onClick = onResume,
        shape = MaterialTheme.shapes.large,
        color = colors.primaryContainer.copy(alpha = 0.7f),
        border = BorderStroke(1.dp, colors.primary.copy(alpha = 0.45f)),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (game != null) {
                Cover(
                    key = game.coverKey,
                    load = { cover(game) },
                    cached = cachedCover,
                    shape = MaterialTheme.shapes.small,
                    modifier = Modifier.width(42.dp).aspectRatio(2f / 3f),
                )
            }
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                StatusPill(text = "Now Playing", color = SignalGreen, pulsing = true)
                Text(
                    text = title,
                    style = MaterialTheme.typography.titleSmall,
                    color = colors.onSurface,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Button(
                onClick = onResume,
                shape = MaterialTheme.shapes.medium,
                contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
                colors = ButtonDefaults.buttonColors(containerColor = colors.primary),
            ) {
                Icon(painterResource(R.drawable.ic_play), contentDescription = null, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(6.dp))
                Text("Resume")
            }
        }
    }
}

@Composable
private fun SortMenu(sort: LibrarySort, onSort: (LibrarySort) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box {
        IconButton(onClick = { open = true }) {
            Icon(painterResource(R.drawable.ic_sort), contentDescription = "Sort")
        }
        DropdownMenu(
            expanded = open,
            onDismissRequest = { open = false },
            shape = MaterialTheme.shapes.medium,
            containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
        ) {
            LibrarySort.entries.forEach { option ->
                val selected = option == sort
                DropdownMenuItem(
                    text = {
                        Text(
                            option.label,
                            color = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
                            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                        )
                    },
                    trailingIcon = {
                        if (selected) {
                            Icon(
                                painterResource(R.drawable.ic_check),
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.primary,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                    },
                    onClick = {
                        open = false
                        onSort(option)
                    },
                )
            }
        }
    }
}
