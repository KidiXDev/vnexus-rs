package com.kidixdev.vnexusplay.ui.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.em
import com.kidixdev.vnexusplay.R

private fun inter(weight: FontWeight) = Font(
    R.font.inter,
    weight = weight,
    variationSettings = FontVariation.Settings(FontVariation.weight(weight.weight)),
)

val Inter = FontFamily(
    inter(FontWeight.Normal),
    inter(FontWeight.Medium),
    inter(FontWeight.SemiBold),
    inter(FontWeight.Bold),
    inter(FontWeight.ExtraBold),
)

private fun TextStyle.brand(weight: FontWeight, tracking: Float = 0f) =
    copy(
        fontFamily = Inter,
        fontWeight = weight,
        letterSpacing = tracking.em,
        fontFeatureSettings = "cv11, ss01",
    )

/** Applies tabular numerals (`tnum`) for counts, ratings, playtime and telemetry. */
fun TextStyle.tabular(): TextStyle = copy(fontFeatureSettings = "cv11, ss01, tnum")

private val base = Typography()

val VNexusTypography = Typography(
    displayLarge = base.displayLarge.brand(FontWeight.ExtraBold, -0.035f),
    displayMedium = base.displayMedium.brand(FontWeight.ExtraBold, -0.035f),
    displaySmall = base.displaySmall.brand(FontWeight.Bold, -0.03f),
    headlineLarge = base.headlineLarge.brand(FontWeight.Bold, -0.025f),
    headlineMedium = base.headlineMedium.brand(FontWeight.Bold, -0.025f),
    headlineSmall = base.headlineSmall.brand(FontWeight.Bold, -0.02f),
    titleLarge = base.titleLarge.brand(FontWeight.SemiBold, -0.02f),
    titleMedium = base.titleMedium.brand(FontWeight.SemiBold, -0.01f),
    titleSmall = base.titleSmall.brand(FontWeight.SemiBold),
    bodyLarge = base.bodyLarge.brand(FontWeight.Normal),
    bodyMedium = base.bodyMedium.brand(FontWeight.Normal),
    bodySmall = base.bodySmall.brand(FontWeight.Normal),
    labelLarge = base.labelLarge.brand(FontWeight.Medium),
    labelMedium = base.labelMedium.brand(FontWeight.Medium),
    labelSmall = base.labelSmall.brand(FontWeight.Medium),
)
