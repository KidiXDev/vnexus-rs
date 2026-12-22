package com.kidixdev.vnexusplay.ui.stream

import android.content.pm.ActivityInfo
import android.view.SurfaceHolder
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.kidixdev.vnexusplay.stream.StreamState
import com.kidixdev.vnexusplay.stream.VirtualKeys
import com.kidixdev.vnexusplay.ui.companion.GameScreen
import com.kidixdev.vnexusplay.ui.companion.LibraryScreen
import com.kidixdev.vnexusplay.ui.companion.StopGameDialog
import com.kidixdev.vnexusplay.ui.companion.StreamDrawer
import com.kidixdev.vnexusplay.ui.companion.WalkthroughScreen
import com.kidixdev.vnexusplay.ui.components.VNexusMotion
import com.kidixdev.vnexusplay.ui.theme.VNexusPlayTheme
import com.kidixdev.vnexusplay.xenon.ClientMessages
import com.kidixdev.vnexusplay.xenon.FEATURE_APP_CHANNEL
import com.kidixdev.vnexusplay.xenon.FEATURE_PROBE
import com.kidixdev.vnexusplay.xenon.FEATURE_STREAM_SETTINGS
import com.kidixdev.vnexusplay.xenon.FEATURE_TEXT_INPUT
import kotlinx.coroutines.delay
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

private val DrawerWidth = 360.dp
private const val MIN_CONNECT_LOADING_MS = 650L

private sealed interface CompanionDestination {
    val depth: Int

    data object Library : CompanionDestination {
        override val depth = 0
    }

    data class Game(val gameId: String) : CompanionDestination {
        override val depth = 1
    }

    data class Walkthrough(val gameId: String) : CompanionDestination {
        override val depth = 2
    }

    data object Video : CompanionDestination {
        override val depth = 3
    }
}

@Composable
fun StreamScreen(
    onExit: () -> Unit,
    viewModel: StreamViewModel = viewModel(factory = StreamViewModel.Factory),
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val library by viewModel.library.state.collectAsStateWithLifecycle()
    val streaming = state as? StreamState.Streaming
    val companion = streaming?.supports(FEATURE_APP_CHANNEL) == true
    var wantVideo by rememberSaveable { mutableStateOf(false) }
    var openGame by rememberSaveable { mutableStateOf<String?>(null) }
    var readingWalkthrough by rememberSaveable { mutableStateOf(false) }
    var librarySettingsOpen by rememberSaveable { mutableStateOf(false) }
    val libraryTest by viewModel.tests.collectAsStateWithLifecycle()
    val videoActive = streaming?.videoActive == true
    val showVideo = streaming != null && videoActive && (!companion || wantVideo)
    val runningGame = library.running.firstOrNull()
    var minConnectElapsed by remember { mutableStateOf(false) }

    LaunchedEffect(state is StreamState.Connecting) {
        if (state is StreamState.Connecting) minConnectElapsed = false
    }
    LaunchedEffect(minConnectElapsed) {
        if (!minConnectElapsed) {
            delay(MIN_CONNECT_LOADING_MS)
            minConnectElapsed = true
        }
    }

    LaunchedEffect(companion) {
        if (!companion) return@LaunchedEffect
        viewModel.library.refresh()
        viewModel.events.collect { event ->
            when (event.optString("event")) {
                "game-session" -> when (event.optJSONObject("payload")?.optString("type")) {
                    "started" -> {
                        wantVideo = true
                        viewModel.library.refreshRunning()
                    }
                    "stopped" -> viewModel.library.refreshRunning()
                }
                "exclusive-fullscreen" -> viewModel.library.refreshRunning()
            }
        }
    }
    LaunchedEffect(videoActive) {
        if (!videoActive && wantVideo) {
            openGame = null
            readingWalkthrough = false
        }
        if (!videoActive) wantVideo = false
    }

    val showCompanion = companion && minConnectElapsed && !showVideo
    val destination: CompanionDestination = when {
        showCompanion && readingWalkthrough && openGame != null -> CompanionDestination.Walkthrough(openGame!!)
        showCompanion && openGame != null -> CompanionDestination.Game(openGame!!)
        showCompanion -> CompanionDestination.Library
        else -> CompanionDestination.Video
    }

    VNexusPlayTheme(darkTheme = true) {
        AnimatedContent(
            targetState = destination,
            transitionSpec = {
                val enterFloat = tween<Float>(VNexusMotion.PAGE_ENTER_MS, easing = VNexusMotion.EaseOutExpo)
                val exitFloat = tween<Float>(VNexusMotion.PAGE_EXIT_MS, easing = VNexusMotion.EaseOutExpo)
                val enterSlide = tween<IntOffset>(VNexusMotion.PAGE_ENTER_MS, easing = VNexusMotion.EaseOutExpo)
                val exitSlide = tween<IntOffset>(VNexusMotion.PAGE_EXIT_MS, easing = VNexusMotion.EaseOutExpo)

                when {
                    targetState == CompanionDestination.Video || initialState == CompanionDestination.Video -> {
                        (fadeIn(enterFloat) + scaleIn(enterFloat, initialScale = 0.96f))
                            .togetherWith(fadeOut(exitFloat) + scaleOut(exitFloat, targetScale = 0.96f))
                    }
                    targetState.depth > initialState.depth -> {
                        (fadeIn(enterFloat) + slideInHorizontally(enterSlide) { it / 5 })
                            .togetherWith(fadeOut(exitFloat) + slideOutHorizontally(exitSlide) { -it / 12 } + scaleOut(exitFloat, targetScale = 0.97f))
                    }
                    else -> {
                        (fadeIn(enterFloat) + slideInHorizontally(enterSlide) { -it / 12 } + scaleIn(enterFloat, initialScale = 0.97f))
                            .togetherWith(fadeOut(exitFloat) + slideOutHorizontally(exitSlide) { it / 5 })
                    }
                }
            },
            label = "companion-route",
        ) { target ->
            when (target) {
                is CompanionDestination.Walkthrough -> {
                    BackHandler { readingWalkthrough = false }
                    WalkthroughScreen(
                        gameId = target.gameId,
                        call = { method, params -> viewModel.call(method, params) },
                        walkthroughs = viewModel.walkthroughs,
                        onBack = { readingWalkthrough = false },
                    )
                }
                is CompanionDestination.Game -> {
                    BackHandler { openGame = null }
                    GameScreen(
                        gameId = target.gameId,
                        running = target.gameId in library.running,
                        videoActive = videoActive,
                        call = { method, params, timeout -> viewModel.call(method, params, timeout) },
                        cachedCover = viewModel::cachedCover,
                        cover = viewModel::cover,
                        cachedRemoteImage = viewModel::cachedRemoteImage,
                        remoteImage = viewModel::remoteImage,
                        onFavoriteChanged = viewModel.library::setFavoriteLocal,
                        onPlay = { wantVideo = true },
                        onResume = { wantVideo = true },
                        onWalkthrough = { readingWalkthrough = true },
                        onBack = { openGame = null },
                    )
                }
                CompanionDestination.Library -> {
                    BackHandler(onBack = onExit)
                    val activeGame = runningGame?.takeIf { videoActive }?.let { id -> library.items.firstOrNull { it.id == id } }
                    LibraryScreen(
                        serverName = viewModel.engineName,
                        library = library,
                        resumeGame = activeGame,
                        resumeTitle = runningGame?.takeIf { videoActive }?.let { activeGame?.title ?: "Game in Progress" },
                        onSearch = viewModel.library::search,
                        onFilter = viewModel.library::filter,
                        onSort = viewModel.library::sort,
                        onClearFilters = viewModel.library::clearFilters,
                        onLoadMore = viewModel.library::loadMore,
                        onRetry = { viewModel.library.refresh() },
                        onOpen = { openGame = it.id },
                        onResume = { wantVideo = true },
                        onSettings = { librarySettingsOpen = true }.takeIf {
                            streaming?.supports(FEATURE_STREAM_SETTINGS) == true || streaming?.supports(FEATURE_PROBE) == true
                        },
                        onDisconnect = onExit,
                        cachedCover = viewModel::cachedCover,
                        cover = { game -> game.coverKey?.let { viewModel.cover(it, game.id) } },
                    )
                }
                CompanionDestination.Video -> VideoScreen(
                    viewModel = viewModel,
                    state = state,
                    showVideo = showVideo,
                    companion = companion,
                    runningGame = runningGame,
                    exclusiveFullscreen = library.exclusiveFullscreen,
                    onExit = if (companion) ({
                        wantVideo = false
                        openGame = null
                        readingWalkthrough = false
                    }) else onExit,
                )
            }
        }

        if (librarySettingsOpen && streaming != null && !showVideo) {
            var prefs by remember(streaming.fingerprint) { mutableStateOf(viewModel.prefs(streaming.fingerprint)) }
            StreamSettingsSheet(
                prefs = prefs,
                onChange = {
                    prefs = it
                    viewModel.updatePrefs(streaming.fingerprint, it)
                },
                onDismiss = { librarySettingsOpen = false },
                test = libraryTest.takeIf { streaming.supports(FEATURE_PROBE) },
                onTest = viewModel::testConnection,
            )
        }
    }
}

private enum class StreamPane { Companion, Input, PcKeyboard }

@Composable
private fun RowScope.SideDrawer(visible: Boolean, content: @Composable (Modifier) -> Unit) = AnimatedVisibility(
    visible = visible,
    enter = expandHorizontally(tween(260, easing = VNexusMotion.EaseOutExpo), expandFrom = Alignment.End) + fadeIn(tween(220)),
    exit = shrinkHorizontally(tween(200, easing = VNexusMotion.EaseOutExpo), shrinkTowards = Alignment.End) + fadeOut(tween(150)),
) {
    content(Modifier.width(DrawerWidth).fillMaxHeight().safeDrawingPadding())
}

@Composable
private fun VideoScreen(
    viewModel: StreamViewModel,
    state: StreamState,
    showVideo: Boolean,
    companion: Boolean,
    runningGame: String?,
    exclusiveFullscreen: Boolean,
    onExit: () -> Unit,
) {
    var surfaceView by remember { mutableStateOf<StreamSurfaceView?>(null) }
    var settingsOpen by remember { mutableStateOf(false) }
    var openPane by rememberSaveable { mutableStateOf<StreamPane?>(null) }
    var confirmStop by remember { mutableStateOf(false) }
    val test by viewModel.tests.collectAsStateWithLifecycle()
    val stats by viewModel.stats.collectAsStateWithLifecycle()
    val showStats by viewModel.showStats.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    val streaming = state as? StreamState.Streaming
    val gamepadPrefs by viewModel.gamepadPrefs.collectAsStateWithLifecycle()
    var heldModifiers by remember { mutableStateOf(emptySet<Int>()) }

    fun sendKey(vk: Int, down: Boolean) = viewModel.send(ClientMessages.key(vk, down))

    fun holdModifier(vk: Int, held: Boolean) {
        heldModifiers = if (held) heldModifiers + vk else heldModifiers - vk
        sendKey(vk, held)
    }

    fun releaseModifiers() = heldModifiers.forEach { holdModifier(it, false) }

    fun showPane(pane: StreamPane?) {
        if (openPane == StreamPane.PcKeyboard) releaseModifiers()
        if (pane == StreamPane.PcKeyboard) surfaceView?.hideKeyboard()
        openPane = pane
    }

    fun togglePane(pane: StreamPane) = showPane(pane.takeIf { it != openPane })

    DisposableEffect(Unit) { onDispose { releaseModifiers() } }

    fun toastResult(failed: String, action: suspend () -> String) {
        scope.launch {
            val message = try {
                action()
            } catch (failure: Exception) {
                if (failure is CancellationException) throw failure
                failure.message ?: failed
            }
            Toast.makeText(context, message, Toast.LENGTH_SHORT).show()
        }
    }

    fun toggleMagpie() = toastResult("Magpie couldn't be toggled") {
        if (viewModel.call("magpie.toggle")?.optBoolean("scaling") == true) "Magpie On" else "Magpie Off"
    }

    fun takeScreenshot() = toastResult("The screenshot couldn't be taken") {
        viewModel.call("screenshot.take")
        "Screenshot Saved on PC"
    }

    val ratio = streaming?.takeIf { it.width > 0 && it.height > 0 }?.let { it.width.toFloat() / it.height } ?: (16f / 9f)
    val gamepad = rememberGamepadInput(viewModel::send, ratio, gamepadPrefs, ::takeScreenshot)
    val touchFeedback = remember { TouchFeedback() }

    if (showVideo) ImmersiveLandscape()
    LaunchedEffect(streaming == null, surfaceView) {
        if (streaming == null) {
            surfaceView?.hideKeyboard()
            releaseModifiers()
        }
    }
    BackHandler(onBack = onExit)
    BackHandler(enabled = openPane != null && showVideo) { showPane(null) }

    Row(Modifier.fillMaxSize().background(if (showVideo) Color.Black else MaterialTheme.colorScheme.background)) {
        Column(Modifier.weight(1f).fillMaxHeight()) {
            Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                if (showVideo) {
                    Box(Modifier.aspectRatio(ratio)) {
                        AndroidView(
                            modifier = Modifier.matchParentSize(),
                            factory = { context ->
                                StreamSurfaceView(context).apply {
                                    onKey = ::sendKey
                                    onPadButton = gamepad::button
                                    onPadStick = gamepad::stick
                                    post { requestFocus() }
                                    holder.addCallback(object : SurfaceHolder.Callback {
                                        override fun surfaceCreated(holder: SurfaceHolder) = viewModel.attachSurface(holder.surface)
                                        override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) = Unit
                                        override fun surfaceDestroyed(holder: SurfaceHolder) = viewModel.attachSurface(null)
                                    })
                                    surfaceView = this
                                }
                            },
                            update = { view ->
                                view.onText = { text: String -> viewModel.send(ClientMessages.text(text)) }
                                    .takeIf { streaming?.supports(FEATURE_TEXT_INPUT) == true }
                            },
                        )
                        if (streaming != null) {
                            Box(Modifier.matchParentSize().remoteTouch(touchFeedback, viewModel::send))
                            TouchFeedbackLayer(touchFeedback, Modifier.matchParentSize())
                            GamepadCursor(gamepad, Modifier.matchParentSize())
                        }
                    }
                }

                StreamOverlay(
                    state = state,
                    showVideo = showVideo,
                    engineName = viewModel.engineName,
                    onRetry = viewModel::retry,
                    onExit = onExit,
                )

                stats?.takeIf { showStats && showVideo }?.let {
                    StatsOverlay(it, Modifier.align(Alignment.TopStart).safeDrawingPadding().padding(8.dp))
                }

                if (showVideo) {
                    FullscreenWarning(
                        exclusiveFullscreen = exclusiveFullscreen,
                        receivingFrames = (stats?.fps ?: 0.0) > 0,
                        modifier = Modifier.align(Alignment.BottomCenter).safeDrawingPadding().padding(16.dp),
                    )
                }

                if (showVideo && streaming != null) {
                    StreamControls(
                        modifier = Modifier.align(Alignment.TopCenter).safeDrawingPadding().padding(top = 8.dp),
                        onKeyboard = {
                            if (openPane == StreamPane.PcKeyboard) showPane(null)
                            surfaceView?.toggleKeyboard()
                        },
                        onInput = { togglePane(StreamPane.Input) },
                        onDisconnect = onExit,
                        onSettings = { settingsOpen = true }.takeIf { streaming.supports(FEATURE_STREAM_SETTINGS) },
                        onPanel = { togglePane(StreamPane.Companion) }.takeIf { companion },
                        onStats = viewModel::toggleStats,
                        onScreenshot = ::takeScreenshot.takeIf { companion },
                    )
                }
            }
            AnimatedVisibility(
                visible = openPane == StreamPane.PcKeyboard && showVideo && streaming != null,
                enter = expandVertically(tween(260, easing = VNexusMotion.EaseOutExpo)) + fadeIn(tween(220)),
                exit = shrinkVertically(tween(200, easing = VNexusMotion.EaseOutExpo)) + fadeOut(tween(150)),
            ) {
                VirtualKeyboard(
                    heldModifiers = heldModifiers,
                    onModifier = ::holdModifier,
                    onKey = ::sendKey,
                    onHide = { showPane(null) },
                    modifier = Modifier.fillMaxWidth().safeDrawingPadding(),
                )
            }
        }
        SideDrawer(visible = companion && openPane == StreamPane.Companion) { drawer ->
            StreamDrawer(
                gameId = runningGame,
                call = { method, params -> viewModel.call(method, params) },
                events = viewModel.events,
                walkthroughs = viewModel.walkthroughs,
                onStopGame = { confirmStop = true },
                modifier = drawer,
            )
        }
        SideDrawer(visible = openPane == StreamPane.Input && showVideo && streaming != null) { drawer ->
            InputDrawer(
                holdingCtrl = VirtualKeys.CONTROL in heldModifiers,
                onHoldCtrl = { holdModifier(VirtualKeys.CONTROL, it) },
                onKey = ::sendKey,
                onPcKeyboard = { showPane(StreamPane.PcKeyboard) },
                onMagpie = ::toggleMagpie.takeIf { companion },
                gamepad = gamepadPrefs,
                onGamepad = viewModel::updateGamepad,
                modifier = drawer,
            )
        }
    }

    (state as? StreamState.Pairing)?.let { pairing ->
        PinDialog(
            digits = pairing.digits,
            onSubmit = viewModel::submitPin,
            onCancel = { viewModel.submitPin(null) },
        )
    }

    if (settingsOpen && streaming != null) {
        var prefs by remember(streaming.fingerprint) { mutableStateOf(viewModel.prefs(streaming.fingerprint)) }
        StreamSettingsSheet(
            prefs = prefs,
            onChange = {
                prefs = it
                viewModel.updatePrefs(streaming.fingerprint, it)
            },
            onDismiss = { settingsOpen = false },
            test = test.takeIf { streaming.supports(FEATURE_PROBE) },
            onTest = viewModel::testConnection,
        )
    }

    if (confirmStop && runningGame != null) {
        StopGameDialog(
            title = "the game",
            onDismiss = { confirmStop = false },
            onConfirm = {
                confirmStop = false
                scope.launch { runCatching { viewModel.call("session.stop", mapOf("id" to runningGame)) } }
            },
        )
    }
}

@Composable
private fun ImmersiveLandscape() {
    val activity = LocalActivity.current ?: return
    DisposableEffect(activity) {
        val window = activity.window
        val insets = WindowCompat.getInsetsController(window, window.decorView)
        val previousOrientation = activity.requestedOrientation
        insets.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        insets.hide(WindowInsetsCompat.Type.systemBars())
        activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        onDispose {
            insets.show(WindowInsetsCompat.Type.systemBars())
            activity.requestedOrientation = previousOrientation
        }
    }
}
