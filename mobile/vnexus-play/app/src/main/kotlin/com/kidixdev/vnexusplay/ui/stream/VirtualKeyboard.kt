package com.kidixdev.vnexusplay.ui.stream

import android.view.HapticFeedbackConstants
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.stream.VirtualKeys

private data class KeyCap(
    val vk: Int,
    val label: String = VirtualKeys.names.getValue(vk),
    val weight: Float = 1f,
)

private fun letters(row: String) = row.map { KeyCap(it.code) }

private val functionRow = (0x70..0x7B).map(::KeyCap)
private val numberRow = listOf(KeyCap(0xC0)) + letters("1234567890") + KeyCap(0xBD) + KeyCap(0xBB)
private val middleRows = listOf(
    listOf(KeyCap(VirtualKeys.TAB, weight = 1.4f)) + letters("QWERTYUIOP") +
        KeyCap(0xDB) + KeyCap(0xDD) + KeyCap(0xDC),
    listOf(KeyCap(VirtualKeys.CONTROL, weight = 1.7f)) + letters("ASDFGHJKL") +
        KeyCap(0xBA) + KeyCap(0xDE) + KeyCap(VirtualKeys.RETURN, weight = 1.8f),
    listOf(KeyCap(VirtualKeys.SHIFT, weight = 2f)) + letters("ZXCVBNM") +
        KeyCap(0xBC) + KeyCap(0xBE) + KeyCap(0xBF) + KeyCap(VirtualKeys.UP, "↑") + KeyCap(VirtualKeys.PAGE_UP, "PgUp", 1.4f),
)
private val bottomRow = listOf(
    KeyCap(0x24),
    KeyCap(0x23),
    KeyCap(VirtualKeys.SPACE, weight = 5.4f),
    KeyCap(0x2E, "Del"),
    KeyCap(VirtualKeys.LEFT, "←"),
    KeyCap(VirtualKeys.DOWN, "↓"),
    KeyCap(VirtualKeys.RIGHT, "→"),
    KeyCap(VirtualKeys.PAGE_DOWN, "PgDn", 1.4f),
)
private val modifierKeys = setOf(VirtualKeys.CONTROL, VirtualKeys.SHIFT)

/** Keys stay down while touched. Ctrl and Shift switch on and off with a tap. */
@Composable
fun VirtualKeyboard(
    heldModifiers: Set<Int>,
    onModifier: (vk: Int, held: Boolean) -> Unit,
    onKey: (vk: Int, down: Boolean) -> Unit,
    onHide: () -> Unit,
    modifier: Modifier = Modifier,
) {
    var functionKeys by rememberSaveable { mutableStateOf(false) }

    @Composable
    fun RowScope.Cap(cap: KeyCap) {
        if (cap.vk in modifierKeys) {
            val held = cap.vk in heldModifiers
            ToggleCap(cap.label, held, Modifier.weight(cap.weight)) { onModifier(cap.vk, !held) }
        } else {
            HoldCap(cap, onKey, Modifier.weight(cap.weight))
        }
    }

    Column(modifier.padding(4.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        KeyRow {
            Cap(KeyCap(VirtualKeys.ESCAPE, "Esc", 1.2f))
            (if (functionKeys) functionRow else numberRow).forEach { Cap(it) }
            Cap(KeyCap(VirtualKeys.BACK, "⌫", 1.4f))
        }
        middleRows.forEach { row -> KeyRow { row.forEach { Cap(it) } } }
        KeyRow {
            ToggleCap("Fn", functionKeys, Modifier.weight(1.4f)) { functionKeys = !functionKeys }
            bottomRow.forEach { Cap(it) }
            ToggleCap("Hide", active = false, Modifier.weight(1.4f), onHide)
        }
    }
}

@Composable
private fun KeyRow(content: @Composable RowScope.() -> Unit) =
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(4.dp), content = content)

@Composable
private fun HoldCap(cap: KeyCap, onKey: (vk: Int, down: Boolean) -> Unit, modifier: Modifier) {
    val view = LocalView.current
    val send by rememberUpdatedState(onKey)
    var pressed by remember { mutableStateOf(false) }
    CapFace(
        cap.label,
        active = pressed,
        modifier
            .semantics(mergeDescendants = true) {
                role = Role.Button
                contentDescription = VirtualKeys.names.getValue(cap.vk)
                onClick {
                    send(cap.vk, true)
                    send(cap.vk, false)
                    true
                }
            }
            .pointerInput(cap.vk) {
                awaitEachGesture {
                    val finger = awaitFirstDown().also { it.consume() }.id
                    view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    pressed = true
                    send(cap.vk, true)
                    try {
                        do {
                            val changes = awaitPointerEvent().changes
                            changes.forEach { it.consume() }
                        } while (changes.any { it.id == finger && it.pressed })
                    } finally {
                        pressed = false
                        send(cap.vk, false)
                    }
                }
            },
    )
}

@Composable
private fun ToggleCap(label: String, active: Boolean, modifier: Modifier, onToggle: () -> Unit) {
    val view = LocalView.current
    val toggle by rememberUpdatedState(onToggle)
    CapFace(
        label,
        active,
        modifier
            .semantics(mergeDescendants = true) {
                role = Role.Button
                selected = active
                onClick {
                    toggle()
                    true
                }
            }
            .pointerInput(Unit) {
                awaitEachGesture {
                    awaitFirstDown().consume()
                    view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    toggle()
                }
            },
    )
}

@Composable
private fun CapFace(label: String, active: Boolean, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    Box(
        modifier
            .height(36.dp)
            .clip(MaterialTheme.shapes.small)
            .background(if (active) colors.primary else colors.surfaceContainerHigh),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            label,
            style = MaterialTheme.typography.labelMedium,
            color = if (active) colors.onPrimary else colors.onSurface,
            maxLines = 1,
            softWrap = false,
        )
    }
}
