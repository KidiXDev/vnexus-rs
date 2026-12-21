package com.kidixdev.vnexusplay.ui.stream

import android.content.pm.ActivityInfo
import android.view.SurfaceHolder
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.width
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.viewinterop.AndroidView
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.kidixdev.vnexusplay.stream.StreamState
import com.kidixdev.vnexusplay.ui.companion.GameScreen
import com.kidixdev.vnexusplay.ui.companion.LibraryScreen
import com.kidixdev.vnexusplay.ui.companion.StopGameDialog
import com.kidixdev.vnexusplay.ui.companion.StreamDrawer
import com.kidixdev.vnexusplay.ui.companion.WalkthroughScreen
import com.kidixdev.vnexusplay.ui.theme.VNexusPlayTheme
import com.kidixdev.vnexusplay.xenon.ClientMessages
import com.kidixdev.vnexusplay.xenon.FEATURE_APP_CHANNEL
import com.kidixdev.vnexusplay.xenon.FEATURE_PROBE
import com.kidixdev.vnexusplay.xenon.FEATURE_STREAM_SETTINGS
import com.kidixdev.vnexusplay.xenon.FEATURE_TEXT_INPUT
import kotlinx.coroutines.launch

private val DrawerWidth = 360.dp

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
    val videoActive = streaming?.videoActive == true
    val showVideo = streaming != null && videoActive && (!companion || wantVideo)
    val runningGame = library.running.firstOrNull()

    LaunchedEffect(companion) {
        if (!companion) return@LaunchedEffect
        viewModel.library.refresh()
        viewModel.events.collect { event ->
            if (event.optString("event") != "game-session") return@collect
            when (event.optJSONObject("payload")?.optString("type")) {
                "started" -> {
                    wantVideo = true
                    viewModel.library.refreshRunning()
                }
                "stopped" -> viewModel.library.refreshRunning()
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

    VNexusPlayTheme(darkTheme = true) {
        when {
            companion && !showVideo && readingWalkthrough && openGame != null -> {
                BackHandler { readingWalkthrough = false }
                WalkthroughScreen(
                    gameId = openGame!!,
                    call = { method, params -> viewModel.call(method, params) },
                    ticks = viewModel.ticks,
                    onBack = { readingWalkthrough = false },
                )
            }
            companion && !showVideo && openGame != null -> {
                BackHandler { openGame = null }
                GameScreen(
                    gameId = openGame!!,
                    running = openGame in library.running,
                    call = { method, params, timeout -> viewModel.call(method, params, timeout) },
                    cover = viewModel::cover,
                    onPlay = { wantVideo = true },
                    onResume = { wantVideo = true },
                    onWalkthrough = { readingWalkthrough = true },
                    onBack = { openGame = null },
                )
            }
            companion && !showVideo -> {
                BackHandler(onBack = onExit)
                LibraryScreen(
                    serverName = viewModel.engineName,
                    library = library,
                    resumeTitle = runningGame?.takeIf { videoActive }?.let { id -> library.items.firstOrNull { it.id == id }?.title ?: "Game in Progress" },
                    onSearch = viewModel.library::search,
                    onSort = viewModel.library::sort,
                    onLoadMore = viewModel.library::loadMore,
                    onRetry = { viewModel.library.refresh() },
                    onOpen = { openGame = it.id },
                    onResume = { wantVideo = true },
                    onDisconnect = onExit,
                    cover = { game -> game.coverKey?.let { viewModel.cover(it, game.id) } },
                )
            }
            else -> VideoScreen(viewModel, state, showVideo, companion, runningGame, onExit = if (companion) ({
                wantVideo = false
                openGame = null
                readingWalkthrough = false
            }) else onExit)
        }
    }
}

@Composable
private fun VideoScreen(
    viewModel: StreamViewModel,
    state: StreamState,
    showVideo: Boolean,
    companion: Boolean,
    runningGame: String?,
    onExit: () -> Unit,
) {
    var surfaceView by remember { mutableStateOf<StreamSurfaceView?>(null) }
    var settingsOpen by remember { mutableStateOf(false) }
    var panelOpen by rememberSaveable { mutableStateOf(false) }
    var confirmStop by remember { mutableStateOf(false) }
    val test by viewModel.tests.collectAsStateWithLifecycle()
    val stats by viewModel.stats.collectAsStateWithLifecycle()
    val showStats by viewModel.showStats.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    val streaming = state as? StreamState.Streaming
    val ratio = streaming?.takeIf { it.width > 0 && it.height > 0 }?.let { it.width.toFloat() / it.height } ?: (16f / 9f)
    val gamepad = rememberGamepadInput(viewModel::send, ratio)

    if (showVideo || state !is StreamState.Streaming) ImmersiveLandscape()
    LaunchedEffect(streaming == null, surfaceView) { if (streaming == null) surfaceView?.hideKeyboard() }
    BackHandler(onBack = onExit)

    Row(Modifier.fillMaxSize().background(Color.Black)) {
        Box(Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.Center) {
            Box(Modifier.aspectRatio(ratio)) {
                AndroidView(
                    modifier = Modifier.matchParentSize(),
                    factory = { context ->
                        StreamSurfaceView(context).apply {
                            onKey = { vk, down -> viewModel.send(ClientMessages.key(vk, down)) }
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
                    Box(Modifier.matchParentSize().remoteTouch(viewModel::send))
                    GamepadCursor(gamepad, Modifier.matchParentSize())
                }
            }

            StreamOverlay(
                state = state,
                engineName = viewModel.engineName,
                onRetry = viewModel::retry,
                onExit = onExit,
            )

            stats?.takeIf { showStats && streaming != null }?.let {
                StatsOverlay(it, Modifier.align(Alignment.TopStart).safeDrawingPadding().padding(8.dp))
            }

            if (streaming != null) {
                StreamControls(
                    modifier = Modifier.align(Alignment.TopCenter).safeDrawingPadding().padding(top = 8.dp),
                    onKeyboard = { surfaceView?.toggleKeyboard() },
                    onKey = { vk, down -> viewModel.send(ClientMessages.key(vk, down)) },
                    onDisconnect = onExit,
                    onSettings = { settingsOpen = true }.takeIf { streaming.supports(FEATURE_STREAM_SETTINGS) },
                    onPanel = { panelOpen = !panelOpen }.takeIf { companion },
                    onStats = viewModel::toggleStats,
                )
            }
        }
        if (companion && panelOpen) {
            StreamDrawer(
                gameId = runningGame,
                call = { method, params -> viewModel.call(method, params) },
                events = viewModel.events,
                ticks = viewModel.ticks,
                onStopGame = { confirmStop = true },
                modifier = Modifier.width(DrawerWidth).fillMaxHeight().safeDrawingPadding(),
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
