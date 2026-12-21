package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.scale
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.stream.StreamState
import com.kidixdev.vnexusplay.ui.components.IconTile
import com.kidixdev.vnexusplay.ui.components.StatusPill
import com.kidixdev.vnexusplay.ui.theme.SignalGreen
import com.kidixdev.vnexusplay.ui.components.VNexusLogo

private sealed interface Overlay {
    data class Status(val text: String) : Overlay
    data class Ended(val state: StreamState.Ended) : Overlay
    data class Waiting(val state: StreamState.WaitingForGame) : Overlay
    data object None : Overlay
}

@Composable
fun StreamOverlay(
    state: StreamState,
    showVideo: Boolean,
    engineName: String,
    onRetry: () -> Unit,
    onExit: () -> Unit,
) {
    val overlay = when (state) {
        StreamState.Connecting, is StreamState.Pairing -> Overlay.Status("Connecting to $engineName")
        is StreamState.Streaming -> when {
            !showVideo -> Overlay.Status("Connecting to $engineName")
            state.width == 0 -> Overlay.Status("Waiting for the picture")
            else -> Overlay.None
        }
        is StreamState.Ended -> Overlay.Ended(state)
        is StreamState.WaitingForGame -> Overlay.Waiting(state)
    }
    AnimatedContent(
        targetState = overlay,
        transitionSpec = {
            (fadeIn(tween(320, delayMillis = 80)) + scaleIn(tween(320, delayMillis = 80), initialScale = 0.94f))
                .togetherWith(fadeOut(tween(160)))
        },
        contentAlignment = Alignment.Center,
        label = "stream-overlay",
    ) { current ->
        if (current == Overlay.None) return@AnimatedContent
        Box(
            Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).safeDrawingPadding(),
            contentAlignment = Alignment.Center,
        ) {
            when (current) {
                is Overlay.Status -> StatusPanel(current.text)
                is Overlay.Ended -> EndedCard(current.state, onRetry = onRetry, onExit = onExit)
                is Overlay.Waiting -> WaitingPanel(current.state, onExit = onExit)
                Overlay.None -> Unit
            }
        }
    }
}

@Composable
private fun StatusPanel(text: String) {
    Column(horizontalAlignment = Alignment.CenterHorizontally) {
        PulsingLogo()
        Spacer(Modifier.height(28.dp))
        LinearProgressIndicator(
            modifier = Modifier.width(160.dp),
            strokeCap = StrokeCap.Round,
            trackColor = Color.White.copy(alpha = 0.1f),
        )
        Spacer(Modifier.height(16.dp))
        Text(
            text,
            style = MaterialTheme.typography.titleMedium,
            color = Color.White.copy(alpha = 0.9f),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.widthIn(max = 360.dp),
        )
    }
}

@Composable
private fun WaitingPanel(state: StreamState.WaitingForGame, onExit: () -> Unit) {
    Column(
        modifier = Modifier.widthIn(max = 420.dp).padding(24.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        PulsingLogo()
        Spacer(Modifier.height(20.dp))
        if (state.justPaired) {
            StatusPill("Paired", SignalGreen, icon = R.drawable.ic_check)
            Spacer(Modifier.height(12.dp))
        }
        Text("Waiting for a Game", style = MaterialTheme.typography.titleLarge, color = Color.White)
        Spacer(Modifier.height(6.dp))
        Text(
            "Start a game in VNexus on ${state.serverName}.",
            style = MaterialTheme.typography.bodyMedium,
            color = Color.White.copy(alpha = 0.7f),
            textAlign = TextAlign.Center,
        )
        Spacer(Modifier.height(24.dp))
        OutlinedButton(
            onClick = onExit,
            shape = MaterialTheme.shapes.small,
            colors = ButtonDefaults.outlinedButtonColors(contentColor = Color.White),
            border = BorderStroke(1.dp, Color.White.copy(alpha = 0.2f)),
        ) { Text("Back") }
    }
}

@Composable
private fun PulsingLogo() {
    val glow = MaterialTheme.colorScheme.primary
    val pulse by rememberInfiniteTransition(label = "logo-pulse").animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(tween(1_400, easing = FastOutSlowInEasing), RepeatMode.Reverse),
        label = "logo-pulse-progress",
    )
    Box(contentAlignment = Alignment.Center) {
        Canvas(Modifier.size(140.dp)) {
            drawCircle(
                Brush.radialGradient(listOf(glow.copy(alpha = 0.18f + 0.17f * pulse), Color.Transparent)),
                radius = size.minDimension / 2 * (0.8f + 0.2f * pulse),
            )
        }
        VNexusLogo(Modifier.size(72.dp).scale(0.97f + 0.03f * pulse))
    }
}

@Composable
private fun EndedCard(state: StreamState.Ended, onRetry: () -> Unit, onExit: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Surface(
        modifier = Modifier.widthIn(max = 400.dp).padding(24.dp),
        shape = MaterialTheme.shapes.extraLarge,
        color = colors.surfaceContainerHigh,
        border = BorderStroke(1.dp, colors.outlineVariant),
    ) {
        Column(Modifier.padding(24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            IconTile(icon = R.drawable.ic_error, container = colors.errorContainer, content = colors.onErrorContainer, size = 52.dp)
            Spacer(Modifier.height(16.dp))
            Text(state.message, style = MaterialTheme.typography.bodyLarge, textAlign = TextAlign.Center)
            Spacer(Modifier.height(24.dp))
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                OutlinedButton(
                    onClick = onExit,
                    shape = MaterialTheme.shapes.small,
                    colors = ButtonDefaults.outlinedButtonColors(contentColor = colors.onSurface),
                    border = BorderStroke(1.dp, colors.outline),
                    modifier = Modifier.weight(1f),
                ) {
                    Text("Back")
                }
                if (state.canRetry) {
                    Button(onClick = onRetry, shape = MaterialTheme.shapes.small, modifier = Modifier.weight(1f)) {
                        Text("Try Again")
                    }
                }
            }
        }
    }
}
