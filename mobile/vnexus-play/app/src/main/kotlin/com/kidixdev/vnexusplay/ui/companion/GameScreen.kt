package com.kidixdev.vnexusplay.ui.companion

import android.os.Build
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.ui.components.BrandDialog
import com.kidixdev.vnexusplay.ui.components.ErrorStateView
import com.kidixdev.vnexusplay.ui.components.PanelCard
import com.kidixdev.vnexusplay.ui.components.SegmentItem
import com.kidixdev.vnexusplay.ui.components.SegmentedControl
import com.kidixdev.vnexusplay.ui.components.ShimmerBox
import com.kidixdev.vnexusplay.ui.components.StatusPill
import com.kidixdev.vnexusplay.ui.components.TagPill
import com.kidixdev.vnexusplay.ui.components.VNexusMotion
import com.kidixdev.vnexusplay.ui.components.rememberShimmerState
import com.kidixdev.vnexusplay.ui.theme.FavoriteRed
import com.kidixdev.vnexusplay.ui.theme.SignalGreen
import com.kidixdev.vnexusplay.ui.theme.StarGold
import com.kidixdev.vnexusplay.ui.theme.appBackground
import com.kidixdev.vnexusplay.ui.theme.tabular
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONObject
import java.util.Locale
import kotlin.coroutines.cancellation.CancellationException

private const val LAUNCH_TIMEOUT_MS = 150_000L

private val DETAIL_TABS = listOf(
    SegmentItem("Overview", R.drawable.ic_book),
    SegmentItem("Screenshots", R.drawable.ic_image),
    SegmentItem("Characters", R.drawable.ic_person),
)

@Composable
fun GameScreen(
    gameId: String,
    running: Boolean,
    videoActive: Boolean,
    call: suspend (String, Map<String, Any?>, Long) -> JSONObject?,
    cachedCover: (String) -> ImageBitmap?,
    cover: suspend (String, String, Boolean) -> ImageBitmap?,
    cachedRemoteImage: (String, Int) -> ImageBitmap?,
    remoteImage: suspend (String, Int) -> ImageBitmap?,
    onFavoriteChanged: (String, Boolean) -> Unit,
    onPlay: () -> Unit,
    onResume: () -> Unit,
    onWalkthrough: () -> Unit,
    onBack: () -> Unit,
) {
    val scope = rememberCoroutineScope()
    val scrollState = rememberScrollState()
    var game by remember(gameId) { mutableStateOf<GameInfo?>(null) }
    var overview by remember(gameId) { mutableStateOf<VndbOverview?>(null) }
    var screenshots by remember(gameId) { mutableStateOf<ScreenshotsState>(ScreenshotsState.Idle) }
    var characters by remember(gameId) { mutableStateOf<CharactersState>(CharactersState.Idle) }
    var refreshingCharacters by remember(gameId) { mutableStateOf(false) }
    var loadError by remember(gameId) { mutableStateOf<String?>(null) }
    var actionError by remember(gameId) { mutableStateOf<String?>(null) }
    var launching by remember(gameId) { mutableStateOf(false) }
    var sawRunningDuringLaunch by remember(gameId) { mutableStateOf(false) }
    var favoriteBusy by remember(gameId) { mutableStateOf(false) }
    var confirmStop by remember { mutableStateOf(false) }
    var retryToken by remember(gameId) { mutableIntStateOf(0) }
    var selectedTab by rememberSaveable(gameId) { mutableIntStateOf(0) }

    LaunchedEffect(gameId, retryToken) {
        loadError = null
        try {
            game = call("game.get", mapOf("id" to gameId), 30_000)?.toGameInfo()
        } catch (failure: Exception) {
            if (failure is CancellationException) throw failure
            loadError = failure.message ?: "Couldn't load game details."
        }
    }

    LaunchedEffect(game?.vndbId) {
        val vndbId = game?.vndbId ?: return@LaunchedEffect
        overview = runCatching {
            call("vndb.overview", mapOf("vndbId" to vndbId), 30_000)?.toVndbOverview()
        }.getOrNull()
    }

    LaunchedEffect(launching) {
        if (launching) {
            sawRunningDuringLaunch = false
            delay(LAUNCH_TIMEOUT_MS)
            launching = false
        }
    }

    LaunchedEffect(launching, running, videoActive) {
        if (!launching) return@LaunchedEffect
        if (videoActive) {
            launching = false
        } else if (running) {
            sawRunningDuringLaunch = true
        } else if (sawRunningDuringLaunch) {
            // Game exited before the stream attached
            launching = false
        }
    }

    val scrolled by remember { derivedStateOf { scrollState.value > 140 } }
    val colors = MaterialTheme.colorScheme

    val toggleFavorite = {
        val current = game
        if (current != null && !favoriteBusy) {
            val next = !current.favorite
            favoriteBusy = true
            game = current.copy(favorite = next)
            onFavoriteChanged(current.id, next)
            scope.launch {
                try {
                    call("game.favorite", mapOf("id" to current.id, "favorite" to next), 15_000)
                } catch (failure: Exception) {
                    if (failure is CancellationException) throw failure
                    game = current
                    onFavoriteChanged(current.id, current.favorite)
                    actionError = failure.message
                } finally {
                    favoriteBusy = false
                }
            }
        }
    }

    Box(Modifier.fillMaxSize().appBackground()) {
        val current = game
        when {
            current == null && loadError != null -> {
                Box(Modifier.fillMaxSize().padding(top = 64.dp), contentAlignment = Alignment.Center) {
                    ErrorStateView(
                        title = "Couldn't load game",
                        message = loadError!!,
                        onRetry = { retryToken++ },
                    )
                }
            }
            current == null -> {
                GameDetailSkeleton()
            }
            else -> {
                Column(
                    modifier = Modifier
                        .fillMaxSize()
                        .verticalScroll(scrollState)
                        .padding(bottom = 32.dp),
                ) {
                    HeroHeader(
                        game = current,
                        running = running,
                        cachedCover = cachedCover,
                        cover = cover,
                    )

                    Column(
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp),
                        verticalArrangement = Arrangement.spacedBy(16.dp),
                    ) {
                        ActionBar(
                            game = current,
                            running = running,
                            videoActive = videoActive,
                            launching = launching,
                            onPlay = {
                                actionError = null
                                launching = true
                                onPlay()
                                scope.launch {
                                    try {
                                        call("session.launch", mapOf("id" to current.id), LAUNCH_TIMEOUT_MS)
                                    } catch (failure: Exception) {
                                        if (failure is CancellationException) throw failure
                                        launching = false
                                        actionError = failure.message
                                    }
                                }
                            },
                            onResume = onResume,
                            onStop = { confirmStop = true },
                            onWalkthrough = onWalkthrough,
                        )

                        PlayStats(current)

                        if (current.missing) {
                            PanelCard(
                                modifier = Modifier.fillMaxWidth(),
                                containerColor = colors.errorContainer.copy(alpha = 0.65f),
                                borderColor = colors.error.copy(alpha = 0.35f),
                                contentPadding = PaddingValues(horizontal = 14.dp, vertical = 10.dp),
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                                ) {
                                    Icon(
                                        painterResource(R.drawable.ic_error),
                                        contentDescription = null,
                                        tint = colors.onErrorContainer,
                                        modifier = Modifier.size(18.dp),
                                    )
                                    Text(
                                        text = "The game's executable is missing on your PC.",
                                        style = MaterialTheme.typography.bodySmall,
                                        color = colors.onErrorContainer,
                                    )
                                }
                            }
                        }

                        actionError?.let { msg ->
                            Text(
                                text = msg,
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.error,
                            )
                        }

                        SegmentedControl(
                            items = DETAIL_TABS,
                            selectedIndex = selectedTab,
                            onSelect = { selectedTab = it },
                        )

                        AnimatedContent(
                            targetState = selectedTab,
                            transitionSpec = {
                                (fadeIn(tween(VNexusMotion.CONTENT_SWITCH_MS, easing = VNexusMotion.EaseOutExpo)) +
                                    slideInVertically(tween(VNexusMotion.CONTENT_SWITCH_MS, easing = VNexusMotion.EaseOutExpo)) { 18 })
                                    .togetherWith(fadeOut(tween(140)))
                            },
                            label = "game-detail-tab",
                        ) { tab ->
                            when (tab) {
                                0 -> OverviewTab(
                                    game = current,
                                    overview = overview,
                                    onWalkthrough = onWalkthrough,
                                )
                                1 -> ScreenshotsTab(
                                    vndbId = current.vndbId,
                                    content = current.vndbContent,
                                    state = screenshots,
                                    onLoad = {
                                        val vndbId = current.vndbId ?: return@ScreenshotsTab
                                        screenshots = ScreenshotsState.Loading
                                        scope.launch {
                                            screenshots = fetchScreenshots(vndbId, call)
                                        }
                                    },
                                    cachedRemoteImage = cachedRemoteImage,
                                    loadRemoteImage = remoteImage,
                                )
                                else -> CharactersTab(
                                    vndbId = current.vndbId,
                                    content = current.vndbContent,
                                    state = characters,
                                    refreshing = refreshingCharacters,
                                    onLoad = { forceRefresh ->
                                        val vndbId = current.vndbId ?: return@CharactersTab
                                        if (forceRefresh) {
                                            refreshingCharacters = true
                                        } else {
                                            characters = CharactersState.Loading
                                        }
                                        scope.launch {
                                            val result = fetchCharacters(vndbId, forceRefresh, call)
                                            if (forceRefresh && result is CharactersState.Failed && characters is CharactersState.Ready) {
                                                actionError = result.message
                                            } else {
                                                characters = result
                                            }
                                            refreshingCharacters = false
                                        }
                                    },
                                    cachedRemoteImage = cachedRemoteImage,
                                    loadRemoteImage = remoteImage,
                                )
                            }
                        }
                    }
                }
            }
        }

        // Sticky floating top bar matching VNexus Desktop's sticky translucent nav
        DetailTopBar(
            title = current?.title.orEmpty(),
            scrolled = scrolled,
            favorite = current?.favorite == true,
            showActions = current != null,
            favoriteEnabled = !favoriteBusy,
            onBack = onBack,
            onWalkthrough = onWalkthrough,
            onToggleFavorite = toggleFavorite,
            modifier = Modifier.align(Alignment.TopCenter),
        )
    }

    if (confirmStop) {
        StopGameDialog(
            title = game?.title.orEmpty(),
            onDismiss = { confirmStop = false },
            onConfirm = {
                confirmStop = false
                scope.launch {
                    try {
                        call("session.stop", mapOf("id" to gameId), 30_000)
                    } catch (failure: Exception) {
                        if (failure is CancellationException) throw failure
                        actionError = failure.message
                    }
                }
            },
        )
    }
}

@Composable
private fun DetailTopBar(
    title: String,
    scrolled: Boolean,
    favorite: Boolean,
    showActions: Boolean,
    favoriteEnabled: Boolean,
    onBack: () -> Unit,
    onWalkthrough: () -> Unit,
    onToggleFavorite: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val barBg by animateColorAsState(
        targetValue = if (scrolled) colors.background.copy(alpha = 0.94f) else Color.Transparent,
        animationSpec = tween(220),
        label = "detail-bar-bg",
    )
    val pillBg by animateColorAsState(
        targetValue = if (scrolled) Color.Transparent else Color(0x88050914),
        animationSpec = tween(220),
        label = "detail-pill-bg",
    )

    Column(modifier = modifier.fillMaxWidth().background(barBg).statusBarsPadding()) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Surface(shape = CircleShape, color = pillBg) {
                IconButton(onClick = onBack, modifier = Modifier.size(40.dp)) {
                    Icon(
                        painterResource(R.drawable.ic_back),
                        contentDescription = "Back",
                        tint = Color.White,
                    )
                }
            }
            Text(
                text = if (scrolled) title else "",
                style = MaterialTheme.typography.titleMedium,
                color = colors.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            if (showActions) {
                Surface(shape = CircleShape, color = pillBg) {
                    IconButton(onClick = onWalkthrough, modifier = Modifier.size(40.dp)) {
                        Icon(
                            painterResource(R.drawable.ic_book),
                            contentDescription = "Walkthrough",
                            tint = Color.White,
                            modifier = Modifier.size(20.dp),
                        )
                    }
                }
                Surface(shape = CircleShape, color = pillBg) {
                    IconButton(onClick = onToggleFavorite, enabled = favoriteEnabled, modifier = Modifier.size(40.dp)) {
                        Icon(
                            painterResource(if (favorite) R.drawable.ic_heart_filled else R.drawable.ic_heart),
                            contentDescription = if (favorite) "Remove from favorites" else "Add to favorites",
                            tint = if (favorite) FavoriteRed else Color.White,
                            modifier = Modifier.size(20.dp),
                        )
                    }
                }
            }
        }
        if (scrolled) {
            Box(Modifier.fillMaxWidth().height(1.dp).background(colors.outlineVariant))
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun HeroHeader(
    game: GameInfo,
    running: Boolean,
    cachedCover: (String) -> ImageBitmap?,
    cover: suspend (String, String, Boolean) -> ImageBitmap?,
) {
    val colors = MaterialTheme.colorScheme
    val heroKey = game.coverLargeKey ?: game.coverKey
    var heroBitmap by remember(heroKey) { mutableStateOf(heroKey?.let(cachedCover)) }

    LaunchedEffect(heroKey) {
        if (heroKey != null && heroBitmap == null) {
            heroBitmap = cover(heroKey, game.id, game.coverLargeKey != null)
        }
    }

    val heroTags = remember(game.customTags, game.remoteTags) { game.allTags }

    Box(modifier = Modifier.fillMaxWidth()) {
        // Blurred full-bleed cover backdrop matching desktop GameDetailPage
        Box(modifier = Modifier.matchParentSize()) {
            heroBitmap?.let { bitmap ->
                val blurMod = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) Modifier.blur(20.dp) else Modifier
                Image(
                    bitmap = bitmap,
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.fillMaxSize().alpha(0.55f).then(blurMod),
                )
            }
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(
                        Brush.verticalGradient(
                            0.0f to colors.background.copy(alpha = 0.35f),
                            0.45f to colors.background.copy(alpha = 0.72f),
                            1.0f to colors.background,
                        ),
                    ),
            )
        }

        Column(
            modifier = Modifier
                .fillMaxWidth()
                .statusBarsPadding()
                .padding(top = 60.dp, start = 16.dp, end = 16.dp, bottom = 18.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(16.dp),
                verticalAlignment = Alignment.Bottom,
            ) {
                Box(
                    modifier = Modifier
                        .width(122.dp)
                        .aspectRatio(2f / 3f)
                        .clip(MaterialTheme.shapes.large)
                        .border(1.dp, Color.White.copy(alpha = 0.16f), MaterialTheme.shapes.large),
                ) {
                    Cover(
                        key = heroKey,
                        load = { heroKey?.let { cover(it, game.id, game.coverLargeKey != null) } },
                        cached = cachedCover,
                        titleFallback = game.title,
                        shape = MaterialTheme.shapes.large,
                        modifier = Modifier.fillMaxSize(),
                    )
                    if (running) {
                        StatusPill(
                            text = "Running",
                            color = SignalGreen,
                            pulsing = true,
                            darkScrim = true,
                            modifier = Modifier.align(Alignment.TopEnd).padding(6.dp),
                        )
                    }
                }

                Column(
                    modifier = Modifier.weight(1f),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Text(
                        text = game.title,
                        style = MaterialTheme.typography.headlineSmall,
                        color = Color.White,
                        maxLines = 3,
                        overflow = TextOverflow.Ellipsis,
                    )
                    if (!game.alternateTitle.isNullOrBlank()) {
                        Text(
                            text = game.alternateTitle,
                            style = MaterialTheme.typography.bodySmall,
                            color = Color.White.copy(alpha = 0.7f),
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    Text(
                        text = game.developer.ifBlank { "Unknown developer" },
                        style = MaterialTheme.typography.bodyMedium,
                        color = colors.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                        itemVerticalAlignment = Alignment.CenterVertically,
                    ) {
                        if (!game.releaseDate.isNullOrBlank()) {
                            Text(
                                text = formatReleaseDate(game.releaseDate),
                                style = MaterialTheme.typography.labelMedium,
                                color = colors.onSurfaceVariant,
                            )
                        }
                        game.rating?.let { score ->
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(4.dp),
                            ) {
                                Icon(
                                    painterResource(R.drawable.ic_star),
                                    contentDescription = "Rating",
                                    tint = StarGold,
                                    modifier = Modifier.size(15.dp),
                                )
                                Text(
                                    text = String.format(Locale.US, "%.2f/10", score),
                                    style = MaterialTheme.typography.labelMedium.tabular().copy(fontWeight = FontWeight.SemiBold),
                                    color = Color.White,
                                )
                            }
                        }
                        if (game.steam) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(5.dp),
                            ) {
                                Icon(
                                    painterResource(R.drawable.ic_steam),
                                    contentDescription = null,
                                    tint = Color.White,
                                    modifier = Modifier.size(15.dp),
                                )
                                Text("Steam", style = MaterialTheme.typography.labelMedium, color = Color.White)
                            }
                        }
                    }
                }
            }

            if (heroTags.isNotEmpty()) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    heroTags.take(4).forEach { tag ->
                        TagPill(
                            text = tag,
                            containerColor = colors.surfaceContainerHigh.copy(alpha = 0.8f),
                            contentColor = Color.White.copy(alpha = 0.9f),
                            borderColor = Color.White.copy(alpha = 0.14f),
                        )
                    }
                    if (heroTags.size > 4) {
                        TagPill(
                            text = "+${heroTags.size - 4}",
                            containerColor = colors.surfaceContainerHigh.copy(alpha = 0.65f),
                            contentColor = colors.onSurfaceVariant,
                            borderColor = Color.White.copy(alpha = 0.14f),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun ActionBar(
    game: GameInfo,
    running: Boolean,
    videoActive: Boolean,
    launching: Boolean,
    onPlay: () -> Unit,
    onResume: () -> Unit,
    onStop: () -> Unit,
    onWalkthrough: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        when {
            launching || (running && !videoActive) -> {
                Button(
                    onClick = {},
                    enabled = false,
                    shape = MaterialTheme.shapes.medium,
                    contentPadding = PaddingValues(vertical = 13.dp, horizontal = 18.dp),
                    modifier = Modifier.weight(1f),
                ) {
                    CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp)
                    Spacer(Modifier.width(10.dp))
                    Text(
                        if (running) "Starting stream..." else "Launching...",
                        style = MaterialTheme.typography.labelLarge,
                    )
                }
            }
            running -> {
                Button(
                    onClick = onResume,
                    shape = MaterialTheme.shapes.medium,
                    contentPadding = PaddingValues(vertical = 13.dp, horizontal = 18.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = colors.primary),
                    modifier = Modifier.weight(1f),
                ) {
                    Icon(painterResource(R.drawable.ic_play), contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(8.dp))
                    Text("Resume Stream", style = MaterialTheme.typography.labelLarge)
                }
                OutlinedButton(
                    onClick = onStop,
                    shape = MaterialTheme.shapes.medium,
                    contentPadding = PaddingValues(vertical = 13.dp, horizontal = 14.dp),
                    border = BorderStroke(1.dp, colors.error.copy(alpha = 0.55f)),
                    colors = ButtonDefaults.outlinedButtonColors(contentColor = colors.error),
                ) {
                    Icon(painterResource(R.drawable.ic_stop), contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("Stop")
                }
            }
            else -> {
                Button(
                    enabled = !game.missing,
                    onClick = onPlay,
                    shape = MaterialTheme.shapes.medium,
                    contentPadding = PaddingValues(vertical = 13.dp, horizontal = 18.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = colors.primary),
                    modifier = Modifier.weight(1f),
                ) {
                    Icon(painterResource(R.drawable.ic_play), contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(8.dp))
                    Text(if (game.missing) "Not Installed" else "Play Game", style = MaterialTheme.typography.labelLarge)
                }
                OutlinedButton(
                    onClick = onWalkthrough,
                    shape = MaterialTheme.shapes.medium,
                    contentPadding = PaddingValues(vertical = 13.dp, horizontal = 14.dp),
                    border = BorderStroke(1.dp, colors.outline),
                ) {
                    Icon(painterResource(R.drawable.ic_book), contentDescription = null, modifier = Modifier.size(18.dp))
                    Spacer(Modifier.width(6.dp))
                    Text("Guide")
                }
            }
        }
    }
}

@Composable
private fun PlayStats(game: GameInfo) {
    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        PlayStat("Playtime", playtimeLabel(game.playtimeSecs), Modifier.weight(1f))
        if (game.lastPlayedAt != null) {
            PlayStat("Last Played", formatLastPlayed(game.lastPlayedAt), Modifier.weight(1f))
        }
    }
}

@Composable
private fun PlayStat(label: String, value: String, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(2.dp)) {
        Text(label, style = MaterialTheme.typography.labelMedium, color = colors.onSurfaceVariant)
        Text(value, style = MaterialTheme.typography.titleSmall.tabular(), color = colors.onSurface)
    }
}

@Composable
private fun GameDetailSkeleton() {
    val shimmer = rememberShimmerState()
    Column(
        modifier = Modifier
            .fillMaxSize()
            .statusBarsPadding()
            .padding(top = 64.dp, start = 16.dp, end = 16.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalAlignment = Alignment.Bottom) {
            ShimmerBox(Modifier.width(122.dp).aspectRatio(2f / 3f), MaterialTheme.shapes.large, shimmer)
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                ShimmerBox(Modifier.fillMaxWidth(0.9f).height(26.dp), RoundedCornerShape(8.dp), shimmer)
                ShimmerBox(Modifier.fillMaxWidth(0.65f).height(16.dp), RoundedCornerShape(6.dp), shimmer)
                ShimmerBox(Modifier.fillMaxWidth(0.5f).height(16.dp), RoundedCornerShape(6.dp), shimmer)
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            ShimmerBox(Modifier.weight(1f).height(46.dp), MaterialTheme.shapes.medium, shimmer)
            ShimmerBox(Modifier.width(104.dp).height(46.dp), MaterialTheme.shapes.medium, shimmer)
        }
        ShimmerBox(Modifier.fillMaxWidth().height(46.dp), MaterialTheme.shapes.medium, shimmer)
        ShimmerBox(Modifier.fillMaxWidth().height(160.dp), MaterialTheme.shapes.large, shimmer)
        ShimmerBox(Modifier.fillMaxWidth().height(180.dp), MaterialTheme.shapes.large, shimmer)
    }
}

@Composable
fun StopGameDialog(title: String, onDismiss: () -> Unit, onConfirm: () -> Unit) {
    BrandDialog(
        title = "Stop $title?",
        confirmLabel = "Stop Game",
        destructive = true,
        onConfirm = onConfirm,
        onDismiss = onDismiss,
    ) {
        Text(
            "The game closes on the PC. Unsaved progress is lost.",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}
