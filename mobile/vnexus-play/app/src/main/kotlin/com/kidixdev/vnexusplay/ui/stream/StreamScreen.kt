package com.kidixdev.vnexusplay.ui.stream

import android.content.pm.ActivityInfo
import android.view.SurfaceHolder
import androidx.activity.compose.BackHandler
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.background
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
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
import com.kidixdev.vnexusplay.ui.theme.VNexusPlayTheme
import com.kidixdev.vnexusplay.xenon.ClientMessages

@Composable
fun StreamScreen(
    onExit: () -> Unit,
    viewModel: StreamViewModel = viewModel(factory = StreamViewModel.Factory),
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    var surfaceView by remember { mutableStateOf<StreamSurfaceView?>(null) }

    ImmersiveLandscape()
    BackHandler(onBack = onExit)

    VNexusPlayTheme(darkTheme = true) {
        Box(
            modifier = Modifier.fillMaxSize().background(Color.Black),
            contentAlignment = Alignment.Center,
        ) {
            val streaming = state as? StreamState.Streaming
            val ratio = streaming?.takeIf { it.width > 0 && it.height > 0 }?.let { it.width.toFloat() / it.height } ?: (16f / 9f)
            Box(Modifier.aspectRatio(ratio)) {
                AndroidView(
                    modifier = Modifier.matchParentSize(),
                    factory = { context ->
                        StreamSurfaceView(context).apply {
                            onKey = { vk, down -> viewModel.send(ClientMessages.key(vk, down)) }
                            holder.addCallback(object : SurfaceHolder.Callback {
                                override fun surfaceCreated(holder: SurfaceHolder) = viewModel.attachSurface(holder.surface)
                                override fun surfaceChanged(holder: SurfaceHolder, format: Int, width: Int, height: Int) = Unit
                                override fun surfaceDestroyed(holder: SurfaceHolder) = viewModel.attachSurface(null)
                            })
                            surfaceView = this
                        }
                    },
                )
                if (streaming != null) {
                    Box(Modifier.matchParentSize().remoteTouch(viewModel::send))
                }
            }

            StreamOverlay(
                state = state,
                engineName = viewModel.engineName,
                onRetry = viewModel::retry,
                onExit = onExit,
            )

            (state as? StreamState.Pairing)?.let { pairing ->
                PinDialog(
                    digits = pairing.digits,
                    onSubmit = viewModel::submitPin,
                    onCancel = { viewModel.submitPin(null) },
                )
            }

            if (streaming != null) {
                StreamControls(
                    modifier = Modifier.align(Alignment.TopCenter).safeDrawingPadding().padding(top = 8.dp),
                    onKeyboard = { surfaceView?.toggleKeyboard() },
                    onKey = { vk, down -> viewModel.send(ClientMessages.key(vk, down)) },
                    onDisconnect = onExit,
                )
            }
        }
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
