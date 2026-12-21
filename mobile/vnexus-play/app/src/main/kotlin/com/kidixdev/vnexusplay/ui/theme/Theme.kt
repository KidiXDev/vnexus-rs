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

// Brand & Semantic Tokens — aligned with VNexus Desktop (src/theme.css & DESIGN.md)
val VNexusBlue = Color(0xFF3B82F6)
val VNexusBlueInk = Color(0xFF7CB4FF)
val VNexusBlueWash = Color(0x293B82F6)
val SignalGreen = Color(0xFF34D399)
val AmberWarning = Color(0xFFFBBF24)
val StarGold = Color(0xFFFACC15)
val FavoriteRed = Color(0xFFEF4444)
val ViolenceOrange = Color(0xFFF97316)
val SpoilerPink = Color(0xFFF472B6)

// Role badge accents matching VNexus Desktop CharactersTab
val RoleProtagonistColor = Color(0xFF60A5FA)
val RoleMainColor = Color(0xFFF87171)
val RoleSideColor = Color(0xFF4ADE80)
val RoleAppearsColor = Color(0xFFC084FC)

// Color schemes matching VNexus desktop OKLCH navy ladder
private val DarkColors = darkColorScheme(
    primary = VNexusBlue,
    onPrimary = Color.White,
    primaryContainer = Color(0xFF132A4E),
    onPrimaryContainer = VNexusBlueInk,
    inversePrimary = Color(0xFF2563EB),
    secondary = Color(0xFF7CB4FF),
    onSecondary = Color(0xFF071A36),
    secondaryContainer = Color(0xFF162235),
    onSecondaryContainer = Color(0xFFCBD5E1),
    tertiary = SignalGreen,
    onTertiary = Color(0xFF032316),
    background = Color(0xFF050914),
    onBackground = Color(0xFFE2E8F0),
    surface = Color(0xFF070C18),
    onSurface = Color(0xFFE2E8F0),
    surfaceVariant = Color(0xFF141E32),
    onSurfaceVariant = Color(0xFF94A3B8),
    surfaceTint = VNexusBlue,
    surfaceDim = Color(0xFF040710),
    surfaceBright = Color(0xFF1D2940),
    surfaceContainerLowest = Color(0xFF040710),
    surfaceContainerLow = Color(0xFF0A101E),
    surfaceContainer = Color(0xFF0E1626),
    surfaceContainerHigh = Color(0xFF141E32),
    surfaceContainerHighest = Color(0xFF1C2840),
    inverseSurface = Color(0xFFE2E8F0),
    inverseOnSurface = Color(0xFF131B2B),
    outline = Color(0xFF334155),
    outlineVariant = Color(0xFF1E2A3D),
    error = Color(0xFFEF4444),
    onError = Color.White,
    errorContainer = Color(0xFF451217),
    onErrorContainer = Color(0xFFFCA5A5),
    scrim = Color.Black,
)

private val LightColors = lightColorScheme(
    primary = VNexusBlue,
    onPrimary = Color.White,
    primaryContainer = Color(0xFFDBEAFE),
    onPrimaryContainer = Color(0xFF1D4ED8),
    inversePrimary = Color(0xFF60A5FA),
    secondary = Color(0xFF2563EB),
    onSecondary = Color.White,
    secondaryContainer = Color(0xFFE2E8F0),
    onSecondaryContainer = Color(0xFF475569),
    tertiary = Color(0xFF059669),
    onTertiary = Color.White,
    background = Color(0xFFF8FAFC),
    onBackground = Color(0xFF0F172A),
    surface = Color(0xFFF8FAFC),
    onSurface = Color(0xFF0F172A),
    surfaceVariant = Color(0xFFE2E8F0),
    onSurfaceVariant = Color(0xFF64748B),
    surfaceTint = VNexusBlue,
    surfaceDim = Color(0xFFE2E8F0),
    surfaceBright = Color.White,
    surfaceContainerLowest = Color.White,
    surfaceContainerLow = Color(0xFFFCFDFE),
    surfaceContainer = Color.White,
    surfaceContainerHigh = Color(0xFFF1F5F9),
    surfaceContainerHighest = Color(0xFFE2E8F0),
    inverseSurface = Color(0xFF0F172A),
    inverseOnSurface = Color(0xFFE2E8F0),
    outline = Color(0xFF94A3B8),
    outlineVariant = Color(0xFFE2E8F0),
    error = Color(0xFFEF4444),
    onError = Color.White,
    errorContainer = Color(0xFFFEE2E2),
    onErrorContainer = Color(0xFFB91C1C),
    scrim = Color.Black,
)

// Shapes — aligned with DESIGN.md (12dp base, 16dp panels/cards, 20dp sheets/dialogs)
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

/** Signature VNexus desktop backdrop: navy ground with a subtle diagonal primary-blue wash. */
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
