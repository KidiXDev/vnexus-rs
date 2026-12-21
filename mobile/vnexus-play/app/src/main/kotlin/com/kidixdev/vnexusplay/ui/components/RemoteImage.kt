package com.kidixdev.vnexusplay.ui.components

import android.os.Build
import androidx.annotation.DrawableRes
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.blur
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R

@Composable
fun RemoteImage(
    url: String?,
    load: suspend (String, Int) -> ImageBitmap?,
    modifier: Modifier = Modifier,
    cached: ((String, Int) -> ImageBitmap?)? = null,
    maxDimension: Int = 720,
    contentDescription: String? = null,
    contentScale: ContentScale = ContentScale.Crop,
    blurDp: Dp = 0.dp,
    @DrawableRes fallbackIcon: Int = R.drawable.ic_image,
) {
    val initial = remember(url, maxDimension) { url?.let { cached?.invoke(it, maxDimension) } }
    var bitmap by remember(url, maxDimension) { mutableStateOf(initial) }
    var loading by remember(url, maxDimension) { mutableStateOf(url != null && initial == null) }

    LaunchedEffect(url, maxDimension) {
        if (url == null) {
            bitmap = null
            loading = false
            return@LaunchedEffect
        }
        if (bitmap != null) {
            loading = false
            return@LaunchedEffect
        }
        loading = true
        bitmap = load(url, maxDimension)
        loading = false
    }

    val imageAlpha by animateFloatAsState(
        targetValue = if (bitmap != null) 1f else 0f,
        animationSpec = tween(220),
        label = "remote-image-alpha",
    )

    Box(modifier = modifier.background(MaterialTheme.colorScheme.surfaceContainerHigh), contentAlignment = Alignment.Center) {
        when {
            bitmap != null -> {
                val blurModifier = if (blurDp > 0.dp && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                    Modifier.blur(blurDp)
                } else {
                    Modifier
                }
                Image(
                    bitmap = bitmap!!,
                    contentDescription = contentDescription,
                    contentScale = contentScale,
                    modifier = Modifier.fillMaxSize().alpha(imageAlpha).then(blurModifier),
                )
                if (blurDp > 0.dp && Build.VERSION.SDK_INT < Build.VERSION_CODES.S) {
                    Box(Modifier.fillMaxSize().background(Color(0xD9050914)))
                }
            }
            loading -> ShimmerBox(Modifier.fillMaxSize())
            else -> Icon(
                painterResource(fallbackIcon),
                contentDescription = contentDescription,
                tint = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.45f),
                modifier = Modifier.size(32.dp),
            )
        }
    }
}
