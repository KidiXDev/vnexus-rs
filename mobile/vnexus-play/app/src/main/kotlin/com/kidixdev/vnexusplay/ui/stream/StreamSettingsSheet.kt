package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.data.StreamPrefs
import com.kidixdev.vnexusplay.data.StreamResolution
import com.kidixdev.vnexusplay.stream.ConnectionResult
import com.kidixdev.vnexusplay.stream.ConnectionTestPhase
import com.kidixdev.vnexusplay.stream.ConnectionTestState
import com.kidixdev.vnexusplay.stream.ScenarioAssessment
import com.kidixdev.vnexusplay.stream.ScenarioVerdict
import com.kidixdev.vnexusplay.stream.StabilityGrade
import com.kidixdev.vnexusplay.stream.StreamPreset
import com.kidixdev.vnexusplay.ui.components.IconTile
import com.kidixdev.vnexusplay.ui.components.PanelCard
import com.kidixdev.vnexusplay.ui.components.StatusPill
import com.kidixdev.vnexusplay.ui.components.TagPill
import com.kidixdev.vnexusplay.ui.components.VNexusMotion
import com.kidixdev.vnexusplay.ui.theme.AmberWarning
import com.kidixdev.vnexusplay.ui.theme.FavoriteRed
import com.kidixdev.vnexusplay.ui.theme.SignalGreen
import com.kidixdev.vnexusplay.ui.theme.VNexusBlueInk
import com.kidixdev.vnexusplay.ui.theme.VNexusBlueWash
import com.kidixdev.vnexusplay.ui.theme.tabular
import kotlin.math.roundToInt

private const val MAX_BITRATE_MBPS = 50

fun describe(prefs: StreamPrefs): String = listOf(
    prefs.resolution.label,
    if (prefs.fps == 0) "PC frame rate" else "${prefs.fps} fps",
    bitrateLabel(prefs.bitrateKbps),
).joinToString(" · ")

private fun bitrateLabel(kbps: Int) = if (kbps == 0) "PC bitrate" else "${kbps / 1000} Mbps"

private fun bitrateTierLabel(kbps: Int): String = when {
    kbps == 0 -> "Auto"
    kbps <= 6_000 -> "Low"
    kbps <= 15_000 -> "Balanced"
    kbps <= 28_000 -> "High"
    else -> "Ultra"
}

@Composable
private fun frameRates(): List<Int> {
    val view = LocalView.current
    val refresh = remember(view) {
        view.display?.supportedModes?.maxOfOrNull { it.refreshRate }?.roundToInt() ?: 60
    }
    return listOf(0, 30, 60, 90, 120).filter { it <= maxOf(refresh, 60) }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun StreamSettingsSheet(
    prefs: StreamPrefs,
    onChange: (StreamPrefs) -> Unit,
    onDismiss: () -> Unit,
    test: ConnectionTestState? = null,
    onTest: () -> Unit = {},
) {
    val colors = MaterialTheme.colorScheme
    val recommendedPreset = (test as? ConnectionTestState.Done)?.result?.recommendedPreset
    val activePreset = remember(prefs) { StreamPreset.matching(prefs) }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        containerColor = colors.surfaceContainerLow,
        contentColor = colors.onSurface,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp)
                .padding(bottom = 32.dp),
            verticalArrangement = Arrangement.spacedBy(18.dp),
        ) {
            // Sheet Header
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                IconTile(
                    icon = R.drawable.ic_tune,
                    container = VNexusBlueWash,
                    content = VNexusBlueInk,
                    border = colors.primary.copy(alpha = 0.3f),
                    size = 44.dp,
                )
                Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text("Remote Play Settings", style = MaterialTheme.typography.titleLarge)
                    Text(
                        text = describe(prefs),
                        style = MaterialTheme.typography.labelMedium.tabular(),
                        color = colors.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                IconButton(onClick = onDismiss) {
                    Icon(
                        painterResource(R.drawable.ic_close),
                        contentDescription = "Close",
                        tint = colors.onSurfaceVariant,
                    )
                }
            }

            // Section 1: Quality Presets
            PresetsSection(
                active = activePreset,
                recommended = recommendedPreset,
                onSelect = { onChange(it.prefs) },
            )

            // Section 2: Connection & Stability Test
            if (test != null) {
                ConnectionTestCard(
                    test = test,
                    onTest = onTest,
                    onApplyPrefs = onChange,
                )
            }

            // Section 3: Fine-Tune Video & Bitrate
            PanelCard(
                modifier = Modifier.fillMaxWidth(),
                contentPadding = PaddingValues(16.dp),
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
                    Text("Fine-Tune Stream", style = MaterialTheme.typography.titleMedium)
                    PillSelectorSection(
                        title = "Resolution",
                        options = StreamResolution.entries,
                        selected = prefs.resolution,
                        label = { it.label },
                        onSelect = { onChange(prefs.copy(resolution = it)) },
                    )
                    HorizontalDivider(color = colors.outlineVariant.copy(alpha = 0.6f))
                    PillSelectorSection(
                        title = "Frame Rate",
                        options = frameRates(),
                        selected = prefs.fps,
                        label = { if (it == 0) "PC Default" else "$it fps" },
                        onSelect = { onChange(prefs.copy(fps = it)) },
                    )
                    HorizontalDivider(color = colors.outlineVariant.copy(alpha = 0.6f))
                    BitrateSection(prefs.bitrateKbps) { onChange(prefs.copy(bitrateKbps = it)) }
                    HorizontalDivider(color = colors.outlineVariant.copy(alpha = 0.6f))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text("Adaptive Bitrate", style = MaterialTheme.typography.titleSmall)
                            Text(
                                text = "Automatically scales bitrate during Wi-Fi congestion to keep frames smooth.",
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.onSurfaceVariant,
                            )
                        }
                        Switch(
                            checked = prefs.adaptive,
                            onCheckedChange = { onChange(prefs.copy(adaptive = it)) },
                        )
                    }
                }
            }

            XenonWatermark(modifier = Modifier.align(Alignment.CenterHorizontally))
        }
    }
}

private const val XENON_GITHUB_URL = "https://github.com/KidiXDev/xenon"

@Composable
internal fun XenonWatermark(modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    val uriHandler = LocalUriHandler.current
    Surface(
        onClick = { runCatching { uriHandler.openUri(XENON_GITHUB_URL) } },
        modifier = modifier,
        shape = RoundedCornerShape(999.dp),
        color = colors.surfaceContainer.copy(alpha = 0.72f),
        border = BorderStroke(1.dp, colors.outlineVariant.copy(alpha = 0.7f)),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(6.dp)
                    .clip(CircleShape)
                    .background(colors.primary),
            )
            Text(
                text = "Powered by",
                style = MaterialTheme.typography.labelSmall,
                color = colors.onSurfaceVariant,
            )
            Text(
                text = "Xenon",
                style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
                color = colors.onSurface,
            )
            Icon(
                painterResource(R.drawable.ic_open_external),
                contentDescription = "Open Xenon on GitHub",
                modifier = Modifier.size(12.dp),
                tint = colors.onSurfaceVariant.copy(alpha = 0.8f),
            )
        }
    }
}

@Composable
private fun PresetsSection(
    active: StreamPreset?,
    recommended: StreamPreset?,
    onSelect: (StreamPreset) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text("Quality Presets", style = MaterialTheme.typography.titleSmall, color = colors.onSurfaceVariant)
            if (active == null) {
                TagPill(
                    text = "Custom",
                    containerColor = colors.surfaceContainerHigh,
                    contentColor = colors.onSurfaceVariant,
                    borderColor = colors.outlineVariant,
                )
            }
        }
        StreamPreset.entries.chunked(2).forEach { pair ->
            Row(
                modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Max),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                pair.forEach { preset ->
                    PresetCard(
                        preset = preset,
                        selected = preset == active,
                        recommended = preset == recommended,
                        onClick = { onSelect(preset) },
                        modifier = Modifier.weight(1f).fillMaxHeight(),
                    )
                }
            }
        }
    }
}

@Composable
private fun PresetCard(
    preset: StreamPreset,
    selected: Boolean,
    recommended: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val bg by animateColorAsState(
        when {
            selected -> VNexusBlueWash
            recommended -> SignalGreen.copy(alpha = 0.08f)
            else -> colors.surfaceContainer
        },
        tween(180),
        label = "preset-bg",
    )
    val border by animateColorAsState(
        when {
            selected -> colors.primary.copy(alpha = 0.75f)
            recommended -> SignalGreen.copy(alpha = 0.55f)
            else -> colors.outlineVariant
        },
        tween(180),
        label = "preset-border",
    )
    Surface(
        onClick = onClick,
        modifier = modifier,
        shape = MaterialTheme.shapes.large,
        color = bg,
        border = BorderStroke(1.dp, border),
    ) {
        Column(
            modifier = Modifier.fillMaxHeight().padding(horizontal = 13.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterVertically),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(
                    text = preset.label,
                    style = MaterialTheme.typography.titleSmall,
                    color = if (selected) VNexusBlueInk else colors.onSurface,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f),
                )
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(5.dp),
                ) {
                    if (recommended) {
                        Surface(
                            shape = RoundedCornerShape(999.dp),
                            color = SignalGreen.copy(alpha = 0.16f),
                            border = BorderStroke(1.dp, SignalGreen.copy(alpha = 0.4f)),
                        ) {
                            Text(
                                text = "Best",
                                style = MaterialTheme.typography.labelSmall.copy(fontWeight = FontWeight.SemiBold),
                                color = SignalGreen,
                                modifier = Modifier.padding(horizontal = 6.dp, vertical = 1.dp),
                            )
                        }
                    }
                    if (selected) {
                        Icon(
                            painterResource(R.drawable.ic_check),
                            contentDescription = "Selected",
                            tint = colors.primary,
                            modifier = Modifier.size(16.dp),
                        )
                    }
                }
            }
            Text(
                text = preset.subtitle,
                style = MaterialTheme.typography.labelSmall.tabular(),
                color = colors.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun ConnectionTestCard(
    test: ConnectionTestState,
    onTest: () -> Unit,
    onApplyPrefs: (StreamPrefs) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    PanelCard(
        modifier = Modifier.fillMaxWidth(),
        contentPadding = PaddingValues(16.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            IconTile(
                icon = R.drawable.ic_stats,
                container = colors.surfaceContainerHigh,
                content = colors.primary,
                border = colors.outlineVariant,
                size = 36.dp,
            )
            Column(Modifier.weight(1f)) {
                Text("Connection & Stability Test", style = MaterialTheme.typography.titleMedium)
                Text(
                    text = "Benchmark latency, load spikes & speed tiers",
                    style = MaterialTheme.typography.labelSmall,
                    color = colors.onSurfaceVariant,
                )
            }
        }

        Spacer(Modifier.height(14.dp))

        AnimatedContent(
            targetState = test,
            contentKey = { it::class },
            transitionSpec = {
                fadeIn(tween(VNexusMotion.CONTENT_SWITCH_MS, easing = VNexusMotion.EaseOutExpo))
                    .togetherWith(fadeOut(tween(130)))
            },
            label = "connection-test-body",
        ) { current ->
            when (current) {
                ConnectionTestState.Idle -> {
                    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Text(
                            text = "Tests idle latency, jitter, sustained throughput under load, and checks stability for 5 to 35 Mbps presets.",
                            style = MaterialTheme.typography.bodySmall,
                            color = colors.onSurfaceVariant,
                        )
                        Button(
                            onClick = onTest,
                            modifier = Modifier.fillMaxWidth(),
                            shape = MaterialTheme.shapes.medium,
                            colors = ButtonDefaults.buttonColors(containerColor = colors.primary),
                        ) {
                            Icon(painterResource(R.drawable.ic_stats), contentDescription = null, modifier = Modifier.size(18.dp))
                            Spacer(Modifier.width(8.dp))
                            Text("Run Stability Test")
                        }
                    }
                }
                is ConnectionTestState.Running -> RunningTestView(current)
                is ConnectionTestState.Failed -> {
                    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Surface(
                            shape = MaterialTheme.shapes.medium,
                            color = colors.errorContainer.copy(alpha = 0.6f),
                            border = BorderStroke(1.dp, colors.error.copy(alpha = 0.35f)),
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth().padding(12.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                Icon(
                                    painterResource(R.drawable.ic_error),
                                    contentDescription = null,
                                    tint = colors.onErrorContainer,
                                    modifier = Modifier.size(18.dp),
                                )
                                Text(
                                    text = current.message,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = colors.onErrorContainer,
                                )
                            }
                        }
                        OutlinedButton(
                            onClick = onTest,
                            modifier = Modifier.fillMaxWidth(),
                            shape = MaterialTheme.shapes.medium,
                            border = BorderStroke(1.dp, colors.outline),
                        ) {
                            Text("Try Again")
                        }
                    }
                }
                is ConnectionTestState.Done -> TestResultView(
                    result = current.result,
                    onApplyPrefs = onApplyPrefs,
                    onRetest = onTest,
                )
            }
        }
    }
}

@Composable
private fun RunningTestView(state: ConnectionTestState.Running) {
    val colors = MaterialTheme.colorScheme
    val animatedProgress by animateFloatAsState(
        targetValue = state.progress.coerceIn(0.05f, 1f),
        animationSpec = tween(260),
        label = "test-progress",
    )
    val steps = listOf(
        ConnectionTestPhase.Connecting to "Connect",
        ConnectionTestPhase.Latency to "Latency",
        ConnectionTestPhase.Throughput to "Speed",
        ConnectionTestPhase.Stability to "Stability",
    )
    val activeStep = steps.indexOfFirst { it.first == state.phase }.coerceAtLeast(0)

    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            AnimatedContent(
                targetState = state.phase,
                modifier = Modifier.weight(1f),
                transitionSpec = {
                    fadeIn(tween(180)).togetherWith(fadeOut(tween(120)))
                },
                label = "test-phase-label",
            ) { phase ->
                Text(
                    text = phase.label,
                    style = MaterialTheme.typography.bodyMedium,
                    color = colors.onSurface,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Spacer(Modifier.width(8.dp))
            Text(
                text = "${(animatedProgress * 100).roundToInt()}%",
                style = MaterialTheme.typography.labelMedium.tabular(),
                color = VNexusBlueInk,
            )
        }
        LinearProgressIndicator(
            progress = { animatedProgress },
            modifier = Modifier.fillMaxWidth().height(6.dp),
            strokeCap = StrokeCap.Round,
            color = colors.primary,
            trackColor = colors.surfaceContainerHighest,
        )
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            steps.forEachIndexed { index, (_, shortLabel) ->
                val done = index < activeStep
                val active = index == activeStep
                val stepColor by animateColorAsState(
                    targetValue = when {
                        done -> SignalGreen
                        active -> VNexusBlueInk
                        else -> colors.onSurfaceVariant.copy(alpha = 0.6f)
                    },
                    animationSpec = tween(220),
                    label = "step-color-$index",
                )
                Surface(
                    modifier = Modifier.weight(1f),
                    shape = MaterialTheme.shapes.small,
                    color = when {
                        done -> SignalGreen.copy(alpha = 0.12f)
                        active -> colors.primaryContainer.copy(alpha = 0.55f)
                        else -> colors.surfaceContainerHigh
                    },
                    border = BorderStroke(
                        1.dp,
                        when {
                            done -> SignalGreen.copy(alpha = 0.35f)
                            active -> colors.primary.copy(alpha = 0.5f)
                            else -> colors.outlineVariant
                        },
                    ),
                ) {
                    Text(
                        text = shortLabel,
                        style = MaterialTheme.typography.labelSmall.copy(
                            fontWeight = if (active || done) FontWeight.SemiBold else FontWeight.Normal,
                        ),
                        color = stepColor,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 6.dp, vertical = 5.dp),
                    )
                }
            }
        }
        Text(
            text = state.liveRttMs?.let { "Live latency: %.1f ms".format(it) } ?: "Measuring connection metrics...",
            style = MaterialTheme.typography.labelSmall.tabular(),
            color = colors.onSurfaceVariant,
            maxLines = 1,
        )
    }
}

@Composable
private fun TestResultView(
    result: ConnectionResult,
    onApplyPrefs: (StreamPrefs) -> Unit,
    onRetest: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val gradeColor = when (result.grade) {
        StabilityGrade.Excellent -> SignalGreen
        StabilityGrade.Good -> VNexusBlueInk
        StabilityGrade.Fair -> AmberWarning
        StabilityGrade.Unstable -> FavoriteRed
    }

    Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
        // Stability Score & Wi-Fi Link Summary
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(
                        text = "${result.stabilityScore}",
                        style = MaterialTheme.typography.headlineMedium.tabular(),
                        color = gradeColor,
                        modifier = Modifier.alignByBaseline(),
                    )
                    Text(
                        text = "/ 100",
                        style = MaterialTheme.typography.labelMedium.tabular(),
                        color = colors.onSurfaceVariant,
                        modifier = Modifier.alignByBaseline(),
                    )
                }
                StatusPill(
                    text = result.grade.label,
                    color = gradeColor,
                )
            }
            result.wifi?.let { wifi ->
                TagPill(
                    text = "${wifi.band} · ${wifi.linkMbps} Mbps",
                    containerColor = colors.surfaceContainerHigh,
                    contentColor = colors.onSurfaceVariant,
                    borderColor = colors.outlineVariant,
                )
            }
        }

        // 2x2 Key Metrics Grid
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Max),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                MetricTile("Sustained Speed", "%.0f Mbps".format(result.goodputMbps), Modifier.weight(1f).fillMaxHeight())
                MetricTile("Avg Latency", "%.1f ms".format(result.rttMs), Modifier.weight(1f).fillMaxHeight())
            }
            Row(
                modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Max),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                MetricTile("Jitter", "%.1f ms".format(result.jitterMs), Modifier.weight(1f).fillMaxHeight())
                MetricTile(
                    label = if (result.loadSpikeMs >= 0.5) "Load Spike" else "P95 Latency",
                    value = if (result.loadSpikeMs >= 0.5) "+%.1f ms".format(result.loadSpikeMs) else "%.1f ms".format(result.p95RttMs),
                    modifier = Modifier.weight(1f).fillMaxHeight(),
                )
            }
        }

        // Windowed Burst Stability Chart
        if (result.windowMbps.size >= 2) {
            BurstStabilityBars(
                windows = result.windowMbps,
                consistencyPercent = result.consistencyPercent,
            )
        }

        // Scenario Stability Matrix
        Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(
                text = "Stability by Speed Scenario",
                style = MaterialTheme.typography.labelLarge,
                color = colors.onSurfaceVariant,
            )
            result.scenarios.forEach { scenario ->
                ScenarioRow(
                    assessment = scenario,
                    recommended = scenario.preset == result.recommendedPreset,
                    onClick = { onApplyPrefs(scenario.preset.prefs) },
                )
            }
        }

        // Recommended Preset Callout
        Surface(
            shape = MaterialTheme.shapes.medium,
            color = VNexusBlueWash,
            border = BorderStroke(1.dp, colors.primary.copy(alpha = 0.45f)),
        ) {
            Column(
                modifier = Modifier.fillMaxWidth().padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = "Recommended Preset",
                        style = MaterialTheme.typography.labelMedium,
                        color = VNexusBlueInk,
                    )
                    Text(
                        text = result.recommendedPreset.label,
                        style = MaterialTheme.typography.titleSmall,
                        color = colors.onSurface,
                    )
                }
                Text(
                    text = describe(result.recommendedPreset.prefs),
                    style = MaterialTheme.typography.bodySmall.tabular(),
                    color = colors.onSurfaceVariant,
                )
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Button(
                        onClick = { onApplyPrefs(result.recommendedPreset.prefs) },
                        shape = MaterialTheme.shapes.medium,
                        colors = ButtonDefaults.buttonColors(containerColor = colors.primary),
                        modifier = Modifier.weight(1f).height(42.dp),
                    ) {
                        Text("Apply ${result.recommendedPreset.label}")
                    }
                    OutlinedButton(
                        onClick = onRetest,
                        shape = MaterialTheme.shapes.medium,
                        border = BorderStroke(1.dp, colors.outline),
                        contentPadding = PaddingValues(0.dp),
                        modifier = Modifier.size(42.dp),
                    ) {
                        Icon(painterResource(R.drawable.ic_refresh), contentDescription = "Test Again", modifier = Modifier.size(18.dp))
                    }
                }
            }
        }
    }
}

@Composable
private fun MetricTile(label: String, value: String, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    Surface(
        modifier = modifier,
        shape = MaterialTheme.shapes.medium,
        color = colors.surfaceContainerHigh,
        border = BorderStroke(1.dp, colors.outlineVariant),
    ) {
        Column(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            Text(label, style = MaterialTheme.typography.labelSmall, color = colors.onSurfaceVariant)
            Text(
                text = value,
                style = MaterialTheme.typography.titleSmall.tabular(),
                color = colors.onSurface,
                maxLines = 1,
            )
        }
    }
}

@Composable
private fun BurstStabilityBars(windows: List<Double>, consistencyPercent: Int) {
    val colors = MaterialTheme.colorScheme
    val maxSpeed = windows.maxOrNull()?.coerceAtLeast(1.0) ?: 1.0
    val labels = listOf("Ramp", "Mid", "Load", "Tail")
    val consistencyColor = when {
        consistencyPercent >= 80 -> SignalGreen
        consistencyPercent >= 60 -> AmberWarning
        else -> FavoriteRed
    }

    Surface(
        shape = MaterialTheme.shapes.medium,
        color = colors.surfaceContainerHigh,
        border = BorderStroke(1.dp, colors.outlineVariant),
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(12.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text("Sustained Speed (Mbps)", style = MaterialTheme.typography.labelMedium, color = colors.onSurfaceVariant)
                Text(
                    text = "$consistencyPercent% steady",
                    style = MaterialTheme.typography.labelSmall.tabular().copy(fontWeight = FontWeight.SemiBold),
                    color = consistencyColor,
                )
            }
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.Bottom,
            ) {
                windows.take(4).forEachIndexed { index, speed ->
                    val fraction = (speed / maxSpeed).toFloat().coerceIn(0.18f, 1f)
                    Column(
                        modifier = Modifier.weight(1f),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(5.dp),
                    ) {
                        Text(
                            text = "%.0f".format(speed),
                            style = MaterialTheme.typography.labelSmall.tabular(),
                            color = colors.onSurface,
                        )
                        Box(
                            modifier = Modifier
                                .fillMaxWidth(0.72f)
                                .height(44.dp)
                                .clip(RoundedCornerShape(7.dp))
                                .background(colors.surfaceContainer),
                            contentAlignment = Alignment.BottomCenter,
                        ) {
                            Box(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(44.dp * fraction)
                                    .clip(RoundedCornerShape(7.dp))
                                    .background(colors.primary.copy(alpha = 0.45f + 0.45f * fraction)),
                            )
                        }
                        Text(
                            text = labels.getOrElse(index) { "S${index + 1}" },
                            style = MaterialTheme.typography.labelSmall,
                            color = colors.onSurfaceVariant,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun ScenarioRow(
    assessment: ScenarioAssessment,
    recommended: Boolean,
    onClick: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val verdictColor = when (assessment.verdict) {
        ScenarioVerdict.Smooth -> SignalGreen
        ScenarioVerdict.Playable -> AmberWarning
        ScenarioVerdict.Unstable -> FavoriteRed
    }
    Surface(
        onClick = onClick,
        shape = MaterialTheme.shapes.medium,
        color = if (recommended) colors.surfaceContainerHighest else colors.surfaceContainerHigh,
        border = BorderStroke(1.dp, if (recommended) colors.primary.copy(alpha = 0.4f) else colors.outlineVariant),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(
                        text = assessment.preset.label,
                        style = MaterialTheme.typography.labelLarge,
                        color = colors.onSurface,
                    )
                    Text(
                        text = "%.0f Mbps · %d fps".format(assessment.preset.targetMbps, assessment.preset.prefs.fps),
                        style = MaterialTheme.typography.labelSmall.tabular(),
                        color = colors.onSurfaceVariant,
                    )
                }
                Text(
                    text = assessment.note,
                    style = MaterialTheme.typography.labelSmall,
                    color = colors.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            StatusPill(text = assessment.verdict.label, color = verdictColor)
        }
    }
}

@Composable
private fun <T> PillSelectorSection(
    title: String,
    options: List<T>,
    selected: T,
    label: (T) -> String,
    onSelect: (T) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Text(title, style = MaterialTheme.typography.titleSmall, color = colors.onSurface)
        PillFlow(options, selected, label, onSelect)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun <T> PillFlow(options: List<T>, selected: T, label: (T) -> String, onSelect: (T) -> Unit) {
    val colors = MaterialTheme.colorScheme
    FlowRow(
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        options.forEach { option ->
            val active = option == selected
            val bg by animateColorAsState(
                if (active) VNexusBlueWash else colors.surfaceContainerHigh,
                tween(160),
                label = "pill-bg",
            )
            val border by animateColorAsState(
                if (active) colors.primary.copy(alpha = 0.6f) else colors.outlineVariant,
                tween(160),
                label = "pill-border",
            )
            val fg by animateColorAsState(
                if (active) VNexusBlueInk else colors.onSurfaceVariant,
                tween(160),
                label = "pill-fg",
            )
            Box(
                modifier = Modifier
                    .clip(MaterialTheme.shapes.medium)
                    .background(bg)
                    .border(1.dp, border, MaterialTheme.shapes.medium)
                    .clickable { onSelect(option) }
                    .padding(horizontal = 13.dp, vertical = 8.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = label(option),
                    style = MaterialTheme.typography.labelLarge.tabular(),
                    color = fg,
                )
            }
        }
    }
}

@Composable
private fun BitrateSection(kbps: Int, onChange: (Int) -> Unit) {
    val colors = MaterialTheme.colorScheme
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Text("Target Bitrate", style = MaterialTheme.typography.titleSmall, color = colors.onSurface)
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                TagPill(
                    text = bitrateTierLabel(kbps),
                    containerColor = colors.surfaceContainerHigh,
                    contentColor = colors.onSurfaceVariant,
                    borderColor = colors.outlineVariant,
                )
                Text(
                    text = if (kbps == 0) "PC Default" else bitrateLabel(kbps),
                    style = MaterialTheme.typography.labelLarge.tabular(),
                    color = VNexusBlueInk,
                )
            }
        }
        @Suppress("DEPRECATION")
        Slider(
            value = (kbps / 1000f).coerceIn(0f, MAX_BITRATE_MBPS.toFloat()),
            onValueChange = { onChange(it.roundToInt() * 1000) },
            valueRange = 0f..MAX_BITRATE_MBPS.toFloat(),
            steps = MAX_BITRATE_MBPS - 1,
            colors = SliderDefaults.colors(
                thumbColor = colors.primary,
                activeTrackColor = colors.primary,
                inactiveTrackColor = colors.surfaceContainerHighest,
            ),
        )
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            Text("PC Default", style = MaterialTheme.typography.labelSmall, color = colors.onSurfaceVariant)
            Text("25 Mbps", style = MaterialTheme.typography.labelSmall.tabular(), color = colors.onSurfaceVariant)
            Text("50 Mbps", style = MaterialTheme.typography.labelSmall.tabular(), color = colors.onSurfaceVariant)
        }
    }
}
