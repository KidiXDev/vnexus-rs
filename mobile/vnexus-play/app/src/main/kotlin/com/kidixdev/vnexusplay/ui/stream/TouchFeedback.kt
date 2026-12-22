package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.LinearOutSlowInEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import com.kidixdev.vnexusplay.ui.components.VNexusMotion

private const val PRESS_MS = 160
private const val PRESS_ALPHA = 0.6f
private const val RIPPLE_MS = 750
private const val WAVES = 3
private const val WAVE_DELAY = 0.18f
private const val WAVE_FALLOFF = 0.3f

private val PressRadius = 12.dp
private val RippleRadius = 30.dp
private val WaveWidth = 3.dp

class TapRipple(val at: Offset)

class TouchFeedback {
    var position by mutableStateOf(Offset.Zero)
        private set
    var pressed by mutableStateOf(false)
        private set
    val ripples = mutableStateListOf<TapRipple>()

    fun press(at: Offset) {
        position = at
        pressed = true
    }

    fun release() {
        pressed = false
    }

    fun tap(at: Offset) {
        ripples += TapRipple(at)
    }
}

@Composable
fun TouchFeedbackLayer(feedback: TouchFeedback, modifier: Modifier = Modifier) {
    val press by animateFloatAsState(
        if (feedback.pressed) 1f else 0f,
        tween(PRESS_MS, easing = VNexusMotion.EaseOutExpo),
        label = "touch-press",
    )
    Box(modifier) {
        Canvas(Modifier.fillMaxSize()) {
            if (press > 0f) drawWave(feedback.position, PressRadius.toPx() * lerp(0.6f, 1f, press), press * PRESS_ALPHA)
        }
        feedback.ripples.forEach { ripple ->
            key(ripple) { Ripple(ripple, onEnd = { feedback.ripples -= ripple }) }
        }
    }
}

@Composable
private fun Ripple(ripple: TapRipple, onEnd: () -> Unit) {
    val progress = remember { Animatable(0f) }
    LaunchedEffect(Unit) {
        progress.animateTo(1f, tween(RIPPLE_MS, easing = LinearEasing))
        onEnd()
    }
    Canvas(Modifier.fillMaxSize()) {
        repeat(WAVES) { wave ->
            val age = (progress.value - wave * WAVE_DELAY) / (1f - (WAVES - 1) * WAVE_DELAY)
            if (age > 0f && age < 1f) {
                val radius = RippleRadius.toPx() * LinearOutSlowInEasing.transform(age)
                drawWave(ripple.at, radius, (1f - age) * (1f - wave * WAVE_FALLOFF))
            }
        }
    }
}

private fun DrawScope.drawWave(center: Offset, radius: Float, alpha: Float) {
    val width = WaveWidth.toPx()
    val edge = radius + width
    drawCircle(
        Brush.radialGradient(
            ((radius - width) / edge).coerceAtLeast(0f) to Color.Transparent,
            ((radius - width / 2) / edge).coerceAtLeast(0f) to Color.Black.copy(alpha = 0.18f),
            radius / edge to Color.White.copy(alpha = 0.55f),
            1f to Color.Transparent,
            center = center,
            radius = edge,
        ),
        radius = edge,
        center = center,
        alpha = alpha,
    )
}
