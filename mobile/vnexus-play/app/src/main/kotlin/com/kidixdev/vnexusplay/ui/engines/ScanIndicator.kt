package com.kidixdev.vnexusplay.ui.engines

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.ui.components.IconTile

private const val RADAR_RINGS = 3

@Composable
fun ScanPing(active: Boolean, modifier: Modifier = Modifier) {
    val color = MaterialTheme.colorScheme.primary
    val visibility by animateFloatAsState(if (active) 1f else 0f, tween(400), label = "ping-visibility")
    val progress by rememberInfiniteTransition(label = "ping").animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(tween(1_200, easing = LinearEasing), RepeatMode.Restart),
        label = "ping-progress",
    )
    Canvas(modifier.size(16.dp)) {
        val dot = 3.dp.toPx()
        drawCircle(color, radius = dot)
        drawCircle(
            color = color,
            radius = lerp(dot, size.minDimension / 2, progress),
            alpha = (1f - progress) * 0.6f * visibility,
            style = Stroke(1.5.dp.toPx()),
        )
    }
}

@Composable
fun Radar(modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    val progress by rememberInfiniteTransition(label = "radar").animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(tween(3_000, easing = LinearEasing), RepeatMode.Restart),
        label = "radar-progress",
    )
    Box(modifier.size(168.dp), contentAlignment = Alignment.Center) {
        Canvas(Modifier.matchParentSize()) {
            // Start well inside the 56.dp center tile so rings emerge seamlessly from behind it
            val inner = 12.dp.toPx()
            val outer = size.minDimension / 2
            repeat(RADAR_RINGS) { ring ->
                val phase = (progress + ring.toFloat() / RADAR_RINGS) % 1f
                val fadeIn = (phase / 0.22f).coerceIn(0f, 1f)
                val fadeOut = (1f - phase).coerceIn(0f, 1f)
                drawCircle(
                    color = colors.primary,
                    radius = lerp(inner, outer, phase),
                    alpha = fadeIn * fadeOut * 0.5f,
                    style = Stroke(1.5.dp.toPx()),
                )
            }
        }
        IconTile(
            icon = R.drawable.ic_desktop,
            container = colors.primaryContainer,
            content = colors.onPrimaryContainer,
            border = colors.primary.copy(alpha = 0.28f),
            size = 56.dp,
        )
    }
}
