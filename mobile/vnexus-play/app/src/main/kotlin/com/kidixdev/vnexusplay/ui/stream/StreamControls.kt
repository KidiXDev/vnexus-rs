package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.stream.VirtualKeys
import kotlinx.coroutines.delay

private const val AUTO_HIDE_MS = 4_000L

private val ControlsBackground = Color(0xD907121B)
private val DisconnectTint = Color(0xFFFF7A80)

private val quickKeys = listOf(
    "Enter" to listOf(VirtualKeys.RETURN),
    "Space" to listOf(VirtualKeys.SPACE),
    "Escape" to listOf(VirtualKeys.ESCAPE),
    "Backspace" to listOf(VirtualKeys.BACK),
    "Shift+Tab" to listOf(VirtualKeys.SHIFT, VirtualKeys.TAB),
)

@Composable
fun StreamControls(
    modifier: Modifier,
    onKeyboard: () -> Unit,
    onKey: (vk: Int, down: Boolean) -> Unit,
    onDisconnect: () -> Unit,
    onSettings: (() -> Unit)? = null,
    onPanel: (() -> Unit)? = null,
    onStats: (() -> Unit)? = null,
    onMagpie: (() -> Unit)? = null,
    onScreenshot: (() -> Unit)? = null,
) {
    var visible by rememberSaveable { mutableStateOf(true) }
    var holdingCtrl by rememberSaveable { mutableStateOf(false) }
    var menuOpen by remember { mutableStateOf(false) }
    var activity by remember { mutableIntStateOf(0) }
    val touch = { activity++ }

    LaunchedEffect(visible, menuOpen, activity) {
        if (visible && !menuOpen) {
            delay(AUTO_HIDE_MS)
            visible = false
        }
    }

    Box(modifier, contentAlignment = Alignment.TopCenter) {
        AnimatedVisibility(
            visible = visible,
            enter = fadeIn(tween(220)) + slideInVertically(tween(260)) { -it / 2 },
            exit = fadeOut(tween(200)) + slideOutVertically(tween(240)) { -it / 2 },
        ) {
            ControlsBar(
                menuOpen = menuOpen,
                holdingCtrl = holdingCtrl,
                onHoldCtrl = { hold ->
                    holdingCtrl = hold
                    touch()
                    onKey(VirtualKeys.CONTROL, hold)
                },
                onMenuOpen = { open ->
                    menuOpen = open
                    touch()
                },
                onKeyboard = {
                    touch()
                    onKeyboard()
                },
                onKey = { vk, down ->
                    touch()
                    onKey(vk, down)
                },
                onDisconnect = onDisconnect,
                onSettings = onSettings?.let { open -> { touch(); open() } },
                onPanel = onPanel?.let { open -> { touch(); open() } },
                onStats = onStats?.let { toggle -> { touch(); toggle() } },
                onMagpie = onMagpie?.let { toggle -> { touch(); toggle() } },
                onScreenshot = onScreenshot?.let { take -> { touch(); take() } },
            )
        }
        AnimatedVisibility(
            visible = !visible,
            enter = fadeIn(tween(300, delayMillis = 200)),
            exit = fadeOut(tween(120)),
        ) {
            Box(
                modifier = Modifier
                    .size(width = 72.dp, height = 28.dp)
                    .clip(CircleShape)
                    .clickable { visible = true }
                    .semantics { contentDescription = "Show Controls" },
                contentAlignment = Alignment.Center,
            ) {
                Box(Modifier.size(width = 40.dp, height = 5.dp).background(Color.White.copy(alpha = 0.45f), CircleShape))
            }
        }
    }
}

@Composable
private fun ControlsBar(
    menuOpen: Boolean,
    holdingCtrl: Boolean,
    onHoldCtrl: (Boolean) -> Unit,
    onMenuOpen: (Boolean) -> Unit,
    onKeyboard: () -> Unit,
    onKey: (vk: Int, down: Boolean) -> Unit,
    onDisconnect: () -> Unit,
    onSettings: (() -> Unit)?,
    onPanel: (() -> Unit)?,
    onStats: (() -> Unit)?,
    onMagpie: (() -> Unit)?,
    onScreenshot: (() -> Unit)?,
) {
    Surface(
        shape = CircleShape,
        color = ControlsBackground,
        contentColor = Color.White,
        border = BorderStroke(1.dp, Color.White.copy(alpha = 0.1f)),
    ) {
        Row(Modifier.padding(horizontal = 6.dp, vertical = 2.dp), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = onKeyboard) {
                Icon(painterResource(R.drawable.ic_keyboard), contentDescription = "Keyboard")
            }
            Box {
                IconButton(onClick = { onMenuOpen(true) }) {
                    Icon(painterResource(R.drawable.ic_more), contentDescription = "Keys")
                }
                DropdownMenu(
                    expanded = menuOpen,
                    onDismissRequest = { onMenuOpen(false) },
                    shape = MaterialTheme.shapes.medium,
                    containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
                ) {
                    quickKeys.forEach { (label, keys) ->
                        DropdownMenuItem(
                            text = { Text(label) },
                            onClick = {
                                keys.forEach { onKey(it, true) }
                                keys.asReversed().forEach { onKey(it, false) }
                                onMenuOpen(false)
                            },
                        )
                    }
                    if (onMagpie != null) {
                        DropdownMenuItem(
                            text = { Text("Magpie Upscale") },
                            onClick = {
                                onMagpie()
                                onMenuOpen(false)
                            },
                        )
                    }
                    DropdownMenuItem(
                        text = { Text("Hold Ctrl") },
                        trailingIcon = {
                            if (holdingCtrl) {
                                Icon(
                                    painterResource(R.drawable.ic_check),
                                    contentDescription = null,
                                    tint = MaterialTheme.colorScheme.primary,
                                )
                            }
                        },
                        onClick = {
                            onHoldCtrl(!holdingCtrl)
                            onMenuOpen(false)
                        },
                    )
                }
            }
            if (onScreenshot != null) {
                IconButton(onClick = onScreenshot) {
                    Icon(painterResource(R.drawable.ic_camera), contentDescription = "Screenshot")
                }
            }
            if (onStats != null) {
                IconButton(onClick = onStats) {
                    Icon(painterResource(R.drawable.ic_stats), contentDescription = "Stats")
                }
            }
            if (onPanel != null) {
                IconButton(onClick = onPanel) {
                    Icon(painterResource(R.drawable.ic_panel), contentDescription = "Panel")
                }
            }
            if (onSettings != null) {
                IconButton(onClick = onSettings) {
                    Icon(painterResource(R.drawable.ic_tune), contentDescription = "Stream Settings")
                }
            }
            Box(Modifier.padding(horizontal = 4.dp).width(1.dp).height(20.dp).background(Color.White.copy(alpha = 0.15f)))
            IconButton(onClick = onDisconnect) {
                Icon(painterResource(R.drawable.ic_logout), contentDescription = "Disconnect", tint = DisconnectTint)
            }
        }
    }
}
