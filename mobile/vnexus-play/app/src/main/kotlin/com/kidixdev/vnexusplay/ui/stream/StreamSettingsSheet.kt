package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.data.StreamPrefs
import com.kidixdev.vnexusplay.data.StreamResolution
import com.kidixdev.vnexusplay.stream.ConnectionResult
import com.kidixdev.vnexusplay.stream.ConnectionTestState
import kotlin.math.roundToInt

private const val MAX_BITRATE_MBPS = 50

fun describe(prefs: StreamPrefs): String = listOf(
    prefs.resolution.label,
    if (prefs.fps == 0) "PC frame rate" else "${prefs.fps} fps",
    bitrateLabel(prefs.bitrateKbps),
).joinToString(" · ")

private fun bitrateLabel(kbps: Int) = if (kbps == 0) "PC bitrate" else "${kbps / 1000} Mbps"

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
    ModalBottomSheet(onDismissRequest = onDismiss, sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 24.dp)
                .padding(bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Text("Stream Settings", style = MaterialTheme.typography.titleLarge)
            ChipSection("Resolution", StreamResolution.entries, prefs.resolution, { it.label }) {
                onChange(prefs.copy(resolution = it))
            }
            ChipSection("Frame Rate", frameRates(), prefs.fps, { if (it == 0) "PC Default" else "$it fps" }) {
                onChange(prefs.copy(fps = it))
            }
            BitrateSection(prefs.bitrateKbps) { onChange(prefs.copy(bitrateKbps = it)) }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("Adaptive Bitrate", style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
                Switch(checked = prefs.adaptive, onCheckedChange = { onChange(prefs.copy(adaptive = it)) })
            }
            if (test != null) {
                HorizontalDivider()
                ConnectionTestSection(test, onTest) { onChange(it) }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun <T> ChipSection(title: String, options: List<T>, selected: T, label: (T) -> String, onSelect: (T) -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(title, style = MaterialTheme.typography.titleSmall)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            options.forEach { option ->
                FilterChip(selected = option == selected, onClick = { onSelect(option) }, label = { Text(label(option)) })
            }
        }
    }
}

@Composable
private fun BitrateSection(kbps: Int, onChange: (Int) -> Unit) {
    Column {
        Row {
            Text("Bitrate", style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
            Text(
                if (kbps == 0) "PC Default" else bitrateLabel(kbps),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        Slider(
            value = (kbps / 1000f).coerceIn(0f, MAX_BITRATE_MBPS.toFloat()),
            onValueChange = { onChange(it.roundToInt() * 1000) },
            valueRange = 0f..MAX_BITRATE_MBPS.toFloat(),
            steps = MAX_BITRATE_MBPS - 1,
        )
    }
}

@Composable
private fun ConnectionTestSection(test: ConnectionTestState, onTest: () -> Unit, onApply: (StreamPrefs) -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text("Connection Test", style = MaterialTheme.typography.titleSmall)
        when (test) {
            ConnectionTestState.Running -> LinearProgressIndicator(Modifier.fillMaxWidth())
            is ConnectionTestState.Done -> TestResult(test.result, onApply)
            is ConnectionTestState.Failed -> Text(test.message, color = MaterialTheme.colorScheme.error)
            ConnectionTestState.Idle -> Unit
        }
        OutlinedButton(onClick = onTest, enabled = test != ConnectionTestState.Running) {
            Text(if (test is ConnectionTestState.Done) "Test Again" else "Test Connection")
        }
    }
}

@Composable
private fun TestResult(result: ConnectionResult, onApply: (StreamPrefs) -> Unit) {
    val recommendation = result.recommendation
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Stat("Throughput", "%.0f Mbps".format(result.goodputMbps))
        Stat("Latency", "%.0f ms".format(result.rttMs))
        Stat("Jitter", "%.1f ms".format(result.jitterMs))
        result.wifi?.let { Stat("Wi-Fi", "${it.band} · ${it.linkMbps} Mbps") }
        Stat("Recommended", describe(recommendation))
    }
    Button(onClick = { onApply(recommendation) }) { Text("Apply") }
}

@Composable
private fun Stat(label: String, value: String) {
    Row(Modifier.fillMaxWidth()) {
        Text(label, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.weight(1f))
        Text(value, style = MaterialTheme.typography.bodyMedium)
    }
}
