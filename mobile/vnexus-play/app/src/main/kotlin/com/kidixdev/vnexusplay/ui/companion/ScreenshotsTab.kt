package com.kidixdev.vnexusplay.ui.companion

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.stream.AppCallException
import com.kidixdev.vnexusplay.ui.components.EmptyStateView
import com.kidixdev.vnexusplay.ui.components.ErrorStateView
import com.kidixdev.vnexusplay.ui.components.RemoteImage
import com.kidixdev.vnexusplay.ui.components.ShimmerBox
import com.kidixdev.vnexusplay.ui.components.rememberShimmerState
import com.kidixdev.vnexusplay.ui.theme.FavoriteRed
import com.kidixdev.vnexusplay.ui.theme.ViolenceOrange
import com.kidixdev.vnexusplay.ui.theme.tabular
import org.json.JSONObject
import kotlin.coroutines.cancellation.CancellationException

sealed interface ScreenshotsState {
    data object Idle : ScreenshotsState
    data object Loading : ScreenshotsState
    data class Ready(val items: List<VndbScreenshot>) : ScreenshotsState
    data object Unsupported : ScreenshotsState
    data class Failed(val message: String) : ScreenshotsState
}

@Composable
fun ScreenshotsTab(
    vndbId: String?,
    content: VndbContentConfig,
    state: ScreenshotsState,
    onLoad: () -> Unit,
    cachedRemoteImage: (String, Int) -> ImageBitmap?,
    loadRemoteImage: suspend (String, Int) -> ImageBitmap?,
    modifier: Modifier = Modifier,
) {
    var selectedIndex by remember(vndbId) { mutableStateOf<Int?>(null) }

    LaunchedEffect(vndbId, state) {
        if (!vndbId.isNullOrBlank() && state is ScreenshotsState.Idle) {
            onLoad()
        }
    }

    if (vndbId.isNullOrBlank()) {
        EmptyStateView(
            icon = R.drawable.ic_image,
            title = "Not linked to VNDB",
            subtitle = "Link this game to VNDB in VNexus on your PC to browse screenshots.",
            modifier = modifier,
        )
        return
    }

    when (state) {
        ScreenshotsState.Idle, ScreenshotsState.Loading -> ScreenshotsSkeleton(modifier)
        ScreenshotsState.Unsupported -> EmptyStateView(
            icon = R.drawable.ic_image,
            title = "PC update needed",
            subtitle = "Update VNexus on your PC to view VNDB screenshots in VNexus Play.",
            modifier = modifier,
        )
        is ScreenshotsState.Failed -> ErrorStateView(
            title = "Couldn't load screenshots",
            message = state.message,
            onRetry = onLoad,
            modifier = modifier,
        )
        is ScreenshotsState.Ready -> {
            val visible = remember(state.items, content) {
                state.items.filter { content.imageAllowed(it.image) }
            }
            if (visible.isEmpty()) {
                EmptyStateView(
                    icon = R.drawable.ic_image,
                    title = "No screenshots available",
                    subtitle = if (state.items.isEmpty()) {
                        "VNDB doesn't have screenshots listed for this game yet."
                    } else {
                        "No screenshots match your content filter settings on the PC."
                    },
                    modifier = modifier,
                )
                return
            }

            Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(
                    text = "${visible.size} screenshot${if (visible.size == 1) "" else "s"}",
                    style = MaterialTheme.typography.labelMedium.tabular(),
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )

                val rows = remember(visible) { visible.chunked(2) }
                rows.forEachIndexed { rowIndex, pair ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        pair.forEachIndexed { colIndex, item ->
                            val index = rowIndex * 2 + colIndex
                            ScreenshotTile(
                                image = item.image,
                                blurDp = content.imageBlurDp(item.image),
                                cachedRemoteImage = cachedRemoteImage,
                                loadRemoteImage = loadRemoteImage,
                                onClick = { selectedIndex = index },
                                modifier = Modifier.weight(1f),
                            )
                        }
                        if (pair.size == 1) {
                            Spacer(Modifier.weight(1f))
                        }
                    }
                }
            }

            selectedIndex?.let { startIndex ->
                ScreenshotLightbox(
                    screenshots = visible,
                    initialIndex = startIndex,
                    cachedRemoteImage = cachedRemoteImage,
                    loadRemoteImage = loadRemoteImage,
                    onDismiss = { selectedIndex = null },
                )
            }
        }
    }
}

@Composable
private fun ScreenshotTile(
    image: VndbImage,
    blurDp: Int,
    cachedRemoteImage: (String, Int) -> ImageBitmap?,
    loadRemoteImage: suspend (String, Int) -> ImageBitmap?,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val shape = RoundedCornerShape(12.dp)
    Box(
        modifier = modifier
            .aspectRatio(16f / 9f)
            .clip(shape)
            .border(1.dp, colors.outlineVariant, shape)
            .clickable(onClick = onClick),
    ) {
        RemoteImage(
            url = image.previewUrl(),
            load = loadRemoteImage,
            cached = cachedRemoteImage,
            maxDimension = 640,
            blurDp = blurDp.dp,
            contentDescription = "Screenshot",
            modifier = Modifier.fillMaxSize(),
        )
        if (image.violence > 0f) {
            ContentWarningBadge(
                label = "Violence",
                color = ViolenceOrange,
                modifier = Modifier.align(Alignment.TopStart).padding(6.dp),
            )
        }
        if (image.sexual > 0f) {
            ContentWarningBadge(
                label = if (image.sexual > 1f) "NSFW" else "Suggestive",
                color = FavoriteRed,
                modifier = Modifier.align(Alignment.TopEnd).padding(6.dp),
            )
        }
    }
}

@Composable
private fun ContentWarningBadge(label: String, color: Color, modifier: Modifier = Modifier) {
    Surface(
        modifier = modifier,
        shape = CircleShape,
        color = color.copy(alpha = 0.9f),
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelSmall,
            color = Color.White,
            modifier = Modifier.padding(horizontal = 7.dp, vertical = 2.dp),
        )
    }
}

@Composable
private fun ScreenshotsSkeleton(modifier: Modifier = Modifier) {
    val shimmer = rememberShimmerState()
    val shape = RoundedCornerShape(12.dp)
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        ShimmerBox(Modifier.size(width = 96.dp, height = 14.dp), RoundedCornerShape(6.dp), shimmer)
        repeat(4) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                ShimmerBox(Modifier.weight(1f).aspectRatio(16f / 9f), shape, shimmer)
                ShimmerBox(Modifier.weight(1f).aspectRatio(16f / 9f), shape, shimmer)
            }
        }
    }
}

@Composable
private fun ScreenshotLightbox(
    screenshots: List<VndbScreenshot>,
    initialIndex: Int,
    cachedRemoteImage: (String, Int) -> ImageBitmap?,
    loadRemoteImage: suspend (String, Int) -> ImageBitmap?,
    onDismiss: () -> Unit,
) {
    val pagerState = rememberPagerState(initialPage = initialIndex.coerceIn(0, screenshots.lastIndex)) {
        screenshots.size
    }

    Dialog(
        onDismissRequest = onDismiss,
        properties = DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false),
    ) {
        Box(Modifier.fillMaxSize().background(Color(0xF203060E))) {
            HorizontalPager(
                state = pagerState,
                modifier = Modifier.fillMaxSize(),
            ) { page ->
                val image = screenshots[page].image
                var scale by remember(page) { mutableFloatStateOf(1f) }
                var offset by remember(page) { mutableStateOf(Offset.Zero) }
                val transformState = rememberTransformableState { _, zoomChange, panChange, _ ->
                    val nextScale = (scale * zoomChange).coerceIn(1f, 3.5f)
                    scale = nextScale
                    offset = if (nextScale > 1f) offset + panChange else Offset.Zero
                }

                val cachedPreview = remember(image.url) { cachedRemoteImage(image.previewUrl(), 640) }
                var fullBitmap by remember(image.url) { mutableStateOf(cachedRemoteImage(image.url, 1920)) }
                var loadingFull by remember(image.url) { mutableStateOf(fullBitmap == null) }

                LaunchedEffect(image.url) {
                    if (fullBitmap != null) {
                        loadingFull = false
                        return@LaunchedEffect
                    }
                    loadingFull = true
                    fullBitmap = loadRemoteImage(image.url, 1920)
                    loadingFull = false
                }

                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .pointerInput(page) {
                            detectTapGestures(
                                onDoubleTap = {
                                    if (scale > 1.2f) {
                                        scale = 1f
                                        offset = Offset.Zero
                                    } else {
                                        scale = 2.2f
                                    }
                                },
                            )
                        }
                        .transformable(state = transformState, enabled = scale > 1f)
                        .graphicsLayer {
                            scaleX = scale
                            scaleY = scale
                            translationX = offset.x
                            translationY = offset.y
                        },
                    contentAlignment = Alignment.Center,
                ) {
                    val displayed = fullBitmap ?: cachedPreview
                    when {
                        displayed != null -> {
                            Image(
                                bitmap = displayed,
                                contentDescription = "Screenshot ${page + 1}",
                                contentScale = ContentScale.Fit,
                                modifier = Modifier.fillMaxSize(),
                            )
                            if (loadingFull && fullBitmap == null) {
                                Surface(
                                    shape = CircleShape,
                                    color = Color(0xAA050914),
                                ) {
                                    CircularProgressIndicator(
                                        modifier = Modifier.padding(12.dp).size(24.dp),
                                        strokeWidth = 2.5.dp,
                                    )
                                }
                            }
                        }
                        loadingFull -> {
                            val aspect = if (image.width != null && image.height != null && image.height > 0) {
                                image.width.toFloat() / image.height.toFloat()
                            } else {
                                16f / 9f
                            }
                            ShimmerBox(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .padding(horizontal = 16.dp)
                                    .aspectRatio(aspect),
                                shape = RoundedCornerShape(14.dp),
                            )
                        }
                        else -> Icon(
                            painterResource(R.drawable.ic_image),
                            contentDescription = "Screenshot unavailable",
                            tint = Color.White.copy(alpha = 0.45f),
                            modifier = Modifier.size(44.dp),
                        )
                    }
                }
            }

            // Top bar overlay with counter and close button
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .safeDrawingPadding()
                    .padding(horizontal = 16.dp, vertical = 12.dp)
                    .align(Alignment.TopCenter),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Surface(
                    shape = CircleShape,
                    color = Color(0xB80E1626),
                ) {
                    Text(
                        text = "${pagerState.currentPage + 1} / ${screenshots.size}",
                        style = MaterialTheme.typography.labelLarge.tabular(),
                        color = Color.White,
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                    )
                }
                Surface(
                    shape = CircleShape,
                    color = Color(0xB80E1626),
                ) {
                    IconButton(onClick = onDismiss) {
                        Icon(
                            painterResource(R.drawable.ic_close),
                            contentDescription = "Close viewer",
                            tint = Color.White,
                        )
                    }
                }
            }
        }
    }
}

suspend fun fetchScreenshots(
    vndbId: String,
    call: suspend (String, Map<String, Any?>, Long) -> JSONObject?,
): ScreenshotsState = try {
    val result = call("vndb.screenshots", mapOf("vndbId" to vndbId), 30_000)
    ScreenshotsState.Ready(result?.toVndbScreenshots().orEmpty())
} catch (error: Exception) {
    if (error is CancellationException) throw error
    if (error is AppCallException && error.code == "unsupported") {
        ScreenshotsState.Unsupported
    } else {
        ScreenshotsState.Failed(error.message ?: "Screenshots couldn't be loaded.")
    }
}
