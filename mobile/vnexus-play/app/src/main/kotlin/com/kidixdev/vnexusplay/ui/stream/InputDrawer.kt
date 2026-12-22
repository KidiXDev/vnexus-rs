package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.stream.GamepadPrefs
import com.kidixdev.vnexusplay.stream.PadBinding
import com.kidixdev.vnexusplay.stream.PadButton
import com.kidixdev.vnexusplay.stream.VirtualKeys
import com.kidixdev.vnexusplay.ui.companion.DrawerButton
import com.kidixdev.vnexusplay.ui.companion.TabbedDrawer
import com.kidixdev.vnexusplay.ui.components.PanelCard
import com.kidixdev.vnexusplay.ui.components.SegmentItem
import com.kidixdev.vnexusplay.ui.theme.tabular
import java.util.Locale

private const val SPEED_STEP = 0.25f

private val inputTabs = listOf(
    SegmentItem("Keys", R.drawable.ic_keyboard),
    SegmentItem("Controller", R.drawable.ic_gamepad),
)

private val quickKeys = listOf(
    "Enter" to listOf(VirtualKeys.RETURN),
    "Space" to listOf(VirtualKeys.SPACE),
    "Escape" to listOf(VirtualKeys.ESCAPE),
    "Backspace" to listOf(VirtualKeys.BACK),
    "Tab" to listOf(VirtualKeys.TAB),
    "Shift+Tab" to listOf(VirtualKeys.SHIFT, VirtualKeys.TAB),
)

@Composable
fun InputDrawer(
    holdingCtrl: Boolean,
    onHoldCtrl: (Boolean) -> Unit,
    onKey: (vk: Int, down: Boolean) -> Unit,
    onPcKeyboard: () -> Unit,
    onMagpie: (() -> Unit)?,
    gamepad: GamepadPrefs,
    onGamepad: (GamepadPrefs) -> Unit,
    modifier: Modifier = Modifier,
) = TabbedDrawer(inputTabs, modifier) { tab ->
    Column(
        Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(14.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        if (tab == 0) {
            KeysPanel(holdingCtrl, onHoldCtrl, onKey, onPcKeyboard, onMagpie)
        } else {
            ControllerPanel(gamepad, onGamepad)
        }
    }
}

@Composable
private fun KeysPanel(
    holdingCtrl: Boolean,
    onHoldCtrl: (Boolean) -> Unit,
    onKey: (vk: Int, down: Boolean) -> Unit,
    onPcKeyboard: () -> Unit,
    onMagpie: (() -> Unit)?,
) {
    DrawerButton("PC Keyboard", onPcKeyboard, Modifier.fillMaxWidth(), R.drawable.ic_keyboard)
    PanelCard(Modifier.fillMaxWidth(), shape = MaterialTheme.shapes.medium, contentPadding = PaddingValues(0.dp)) {
        Row(
            Modifier
                .fillMaxWidth()
                .toggleable(holdingCtrl, role = Role.Switch, onValueChange = onHoldCtrl)
                .padding(horizontal = 14.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text("Hold Ctrl", style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
            Switch(checked = holdingCtrl, onCheckedChange = null)
        }
    }
    quickKeys.chunked(2).forEach { pair ->
        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            pair.forEach { (label, keys) ->
                DrawerButton(
                    label,
                    onClick = {
                        keys.forEach { onKey(it, true) }
                        keys.asReversed().forEach { onKey(it, false) }
                    },
                    Modifier.weight(1f),
                )
            }
        }
    }
    if (onMagpie != null) {
        HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
        DrawerButton("Magpie Upscale", onMagpie, Modifier.fillMaxWidth())
    }
}

@Composable
private fun ControllerPanel(prefs: GamepadPrefs, onChange: (GamepadPrefs) -> Unit) {
    var editing by rememberSaveable { mutableStateOf<PadButton?>(null) }
    PanelCard(Modifier.fillMaxWidth(), contentPadding = PaddingValues(14.dp)) {
        Row {
            Text("Cursor Speed", style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
            Text(
                String.format(Locale.US, "%.2f×", prefs.cursorSpeed),
                style = MaterialTheme.typography.labelLarge.tabular(),
            )
        }
        val range = GamepadPrefs.CursorSpeeds
        Slider(
            value = prefs.cursorSpeed,
            onValueChange = { onChange(prefs.copy(cursorSpeed = it)) },
            valueRange = range,
            steps = ((range.endInclusive - range.start) / SPEED_STEP).toInt() - 1,
            modifier = Modifier.semantics { contentDescription = "Cursor Speed" },
        )
    }
    PanelCard(Modifier.fillMaxWidth(), contentPadding = PaddingValues(horizontal = 14.dp, vertical = 6.dp)) {
        PadButton.entries.forEach { button ->
            BindingRow(
                button = button,
                binding = prefs.binding(button),
                editing = button == editing,
                onEdit = { editing = button.takeIf { it != editing } },
                onSelect = {
                    onChange(prefs.bind(button, it))
                    editing = null
                },
            )
        }
    }
    DrawerButton(
        "Reset to Default",
        onClick = { onChange(GamepadPrefs()) },
        Modifier.fillMaxWidth(),
        enabled = prefs != GamepadPrefs(),
    )
}

@Composable
private fun BindingRow(
    button: PadButton,
    binding: PadBinding,
    editing: Boolean,
    onEdit: () -> Unit,
    onSelect: (PadBinding) -> Unit,
) {
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.heightIn(min = 52.dp)) {
        Text(button.label, style = MaterialTheme.typography.titleSmall, modifier = Modifier.weight(1f))
        OutlinedButton(
            onClick = onEdit,
            shape = MaterialTheme.shapes.medium,
            modifier = Modifier.width(140.dp).semantics { contentDescription = "${button.label}: ${binding.label}" },
        ) {
            Text(binding.label, maxLines = 1)
        }
    }
    AnimatedVisibility(editing) {
        Box(Modifier.padding(top = 4.dp, bottom = 12.dp)) {
            PillFlow(PadBinding.choices, binding, PadBinding::label, onSelect)
        }
    }
}
