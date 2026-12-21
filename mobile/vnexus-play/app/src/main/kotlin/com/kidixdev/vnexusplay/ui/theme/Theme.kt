package com.kidixdev.vnexusplay.ui.theme

import androidx.compose.foundation.background
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp

// Brand
val VNexusBlue = Color(0xFF0084FF)
val SignalGreen = Color(0xFF41CE90)
val AmberWarning = Color(0xFFF2AF48)

// Color schemes
private val DarkColors = darkColorScheme(
    primary = VNexusBlue,
    onPrimary = Color.White,
    primaryContainer = Color(0xFF00234E),
    onPrimaryContainer = Color(0xFF52ABFF),
    inversePrimary = Color(0xFF0073F5),
    secondary = Color(0xFF6DBDFF),
    onSecondary = Color(0xFF00172F),
    secondaryContainer = Color(0xFF0E1A23),
    onSecondaryContainer = Color(0xFFC7CCD0),
    tertiary = SignalGreen,
    onTertiary = Color(0xFF00210F),
    background = Color(0xFF000208),
    onBackground = Color(0xFFD7DCE0),
    surface = Color(0xFF00040B),
    onSurface = Color(0xFFD7DCE0),
    surfaceVariant = Color(0xFF0E1A23),
    onSurfaceVariant = Color(0xFF959DA3),
    surfaceTint = VNexusBlue,
    surfaceDim = Color(0xFF000208),
    surfaceBright = Color(0xFF14212B),
    surfaceContainerLowest = Color(0xFF000208),
    surfaceContainerLow = Color(0xFF010710),
    surfaceContainer = Color(0xFF030B14),
    surfaceContainerHigh = Color(0xFF07121B),
    surfaceContainerHighest = Color(0xFF0E1A23),
    inverseSurface = Color(0xFFD7DCE0),
    inverseOnSurface = Color(0xFF1C2329),
    outline = Color(0xFF464E55),
    outlineVariant = Color(0xFF172028),
    error = Color(0xFFF22B36),
    onError = Color.White,
    errorContainer = Color(0xFF4C1010),
    onErrorContainer = Color(0xFFF8A49D),
    scrim = Color.Black,
)

private val LightColors = lightColorScheme(
    primary = VNexusBlue,
    onPrimary = Color.White,
    primaryContainer = Color(0xFFDCEDFF),
    onPrimaryContainer = Color(0xFF0073F5),
    inversePrimary = Color(0xFF52ABFF),
    secondary = Color(0xFF0073F5),
    onSecondary = Color.White,
    secondaryContainer = Color(0xFFDFE6EB),
    onSecondaryContainer = Color(0xFF5C646A),
    tertiary = Color(0xFF138A5A),
    onTertiary = Color.White,
    background = Color(0xFFF7FAFC),
    onBackground = Color(0xFF1C2329),
    surface = Color(0xFFF7FAFC),
    onSurface = Color(0xFF1C2329),
    surfaceVariant = Color(0xFFE3E7EA),
    onSurfaceVariant = Color(0xFF71787D),
    surfaceTint = VNexusBlue,
    surfaceDim = Color(0xFFE3E7EA),
    surfaceBright = Color.White,
    surfaceContainerLowest = Color.White,
    surfaceContainerLow = Color(0xFFFCFDFE),
    surfaceContainer = Color.White,
    surfaceContainerHigh = Color.White,
    surfaceContainerHighest = Color(0xFFE3E7EA),
    inverseSurface = Color(0xFF1C2329),
    inverseOnSurface = Color(0xFFD7DCE0),
    outline = Color(0xFF959DA3),
    outlineVariant = Color(0xFFD8DDE1),
    error = Color(0xFFF22B36),
    onError = Color.White,
    errorContainer = Color(0xFFFFE7E4),
    onErrorContainer = Color(0xFFAC1922),
    scrim = Color.Black,
)

// Shapes
val VNexusShapes = Shapes(
    extraSmall = RoundedCornerShape(8.dp),
    small = RoundedCornerShape(10.dp),
    medium = RoundedCornerShape(12.dp),
    large = RoundedCornerShape(16.dp),
    extraLarge = RoundedCornerShape(20.dp),
)

@Composable
fun VNexusPlayTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit,
) {
    MaterialTheme(
        colorScheme = if (darkTheme) DarkColors else LightColors,
        typography = VNexusTypography,
        shapes = VNexusShapes,
        content = content,
    )
}

fun Modifier.appBackground(): Modifier = composed {
    val colors = MaterialTheme.colorScheme
    background(colors.background).background(
        Brush.linearGradient(
            0f to Color.Transparent,
            1f to colors.primary.copy(alpha = 0.08f),
            start = Offset.Zero,
            end = Offset.Infinite,
        ),
    )
}
