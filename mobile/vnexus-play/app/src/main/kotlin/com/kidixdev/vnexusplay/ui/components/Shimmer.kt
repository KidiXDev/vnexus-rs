package com.kidixdev.vnexusplay.ui.components

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Box
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.dp

// Unit direction vector for a crisp ~20° diagonal sweep (cos 20° ≈ 0.94, sin 20° ≈ 0.34)
private const val DIR_X = 0.9397f
private const val DIR_Y = 0.3420f

@Stable
class ShimmerState(
    val progress: State<Float>,
    val baseColor: Color,
    val highlightColor: Color,
    val screenWidthPx: Float,
    val screenHeightPx: Float,
    val bandWidthPx: Float,
)

/**
 * Shared full-viewport shimmer wave using exact 2D projection along a fixed diagonal axis.
 * At progress = 0 the entire band lies strictly before `(0, 0)`; at progress = 1 it lies strictly
 * past `(maxWidth, maxHeight)`, so the sweep cleanly exits any size surface (including fullscreen)
 * before looping with zero visible jump.
 */
@Composable
fun rememberShimmerState(): ShimmerState {
    val colors = MaterialTheme.colorScheme
    val containerSize = LocalWindowInfo.current.containerSize
    val screenWidth = containerSize.width.toFloat().coerceAtLeast(1080f)
    val screenHeight = containerSize.height.toFloat().coerceAtLeast(1920f)
    val bandWidth = with(LocalDensity.current) { 260.dp.toPx() }
    val transition = rememberInfiniteTransition(label = "shimmer")
    val progress = transition.animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 1450, easing = LinearEasing),
            repeatMode = RepeatMode.Restart,
        ),
        label = "shimmer-progress",
    )
    return remember(colors.surfaceContainer, colors.surfaceContainerHighest, screenWidth, screenHeight, bandWidth) {
        ShimmerState(
            progress = progress,
            baseColor = colors.surfaceContainer,
            highlightColor = colors.surfaceContainerHighest,
            screenWidthPx = screenWidth,
            screenHeightPx = screenHeight,
            bandWidthPx = bandWidth,
        )
    }
}

@Composable
fun ShimmerBox(
    modifier: Modifier = Modifier,
    shape: Shape = MaterialTheme.shapes.medium,
    state: ShimmerState = rememberShimmerState(),
) {
    var rootX by remember { mutableFloatStateOf(0f) }
    var rootY by remember { mutableFloatStateOf(0f) }
    Box(
        modifier = modifier
            .clip(shape)
            .onGloballyPositioned { coords ->
                val pos = coords.positionInRoot()
                rootX = pos.x
                rootY = pos.y
            }
            .drawBehind {
                val maxW = maxOf(state.screenWidthPx, rootX + size.width)
                val maxH = maxOf(state.screenHeightPx, rootY + size.height)
                val maxProjection = maxW * DIR_X + maxH * DIR_Y
                val travelStart = -state.bandWidthPx
                val travelEnd = maxProjection
                val bandStart = travelStart + (travelEnd - travelStart) * state.progress.value
                val bandEnd = bandStart + state.bandWidthPx

                val localStart = Offset(bandStart * DIR_X - rootX, bandStart * DIR_Y - rootY)
                val localEnd = Offset(bandEnd * DIR_X - rootX, bandEnd * DIR_Y - rootY)
                val brush = Brush.linearGradient(
                    colors = listOf(state.baseColor, state.highlightColor, state.baseColor),
                    start = localStart,
                    end = localEnd,
                )
                drawRect(brush)
            },
    )
}
