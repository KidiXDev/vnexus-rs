package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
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
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.dp
import androidx.compose.ui.util.lerp
import com.kidixdev.vnexusplay.ui.components.VNexusMotion

private const val PRESS_MS = 160
private const val RIPPLE_MS = 520
private const val SHADOW_SPREAD = 1.25f

private val PressRadius = 22.dp
private val RippleRadius = 42.dp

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
            if (press > 0f) drawGlass(feedback.position, PressRadius.toPx() * lerp(0.6f, 1f, press), press)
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
        val growth = VNexusMotion.EaseOutExpo.transform(progress.value)
        drawGlass(ripple.at, lerp(PressRadius.toPx(), RippleRadius.toPx(), growth), 1f - progress.value)
    }
}

private fun DrawScope.drawGlass(center: Offset, radius: Float, alpha: Float) {
    val edge = 1f / SHADOW_SPREAD
    drawCircle(
        Brush.radialGradient(
            edge - 0.04f to Color.Transparent,
            edge to Color.Black.copy(alpha = 0.28f),
            1f to Color.Transparent,
            center = center,
            radius = radius * SHADOW_SPREAD,
        ),
        radius = radius * SHADOW_SPREAD,
        center = center,
        alpha = alpha,
    )
    drawCircle(
        Brush.radialGradient(
            0f to Color.White.copy(alpha = 0.08f),
            0.65f to Color.White.copy(alpha = 0.14f),
            1f to Color.White.copy(alpha = 0.45f),
            center = center,
            radius = radius,
        ),
        radius = radius,
        center = center,
        alpha = alpha,
    )
    val glare = center - Offset(radius * 0.32f, radius * 0.38f)
    drawCircle(
        Brush.radialGradient(
            listOf(Color.White.copy(alpha = 0.5f), Color.Transparent),
            center = glare,
            radius = radius * 0.5f,
        ),
        radius = radius * 0.5f,
        center = glare,
        alpha = alpha,
    )
    val corner = Offset(radius, radius) * 0.7f
    drawCircle(
        Brush.linearGradient(
            0f to Color.White,
            0.5f to Color.White.copy(alpha = 0.35f),
            1f to Color.White.copy(alpha = 0.8f),
            start = center - corner,
            end = center + corner,
        ),
        radius = radius,
        center = center,
        alpha = alpha,
        style = Stroke(1.5.dp.toPx()),
    )
}
