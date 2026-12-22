package com.kidixdev.vnexusplay.ui.stream

import android.hardware.input.InputManager
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameMillis
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.stream.Gamepad
import com.kidixdev.vnexusplay.stream.GamepadPrefs
import com.kidixdev.vnexusplay.stream.PadAction
import com.kidixdev.vnexusplay.xenon.ClientMessages
import com.kidixdev.vnexusplay.xenon.Frame
import com.kidixdev.vnexusplay.xenon.MouseButton
import com.kidixdev.vnexusplay.xenon.PointerAction
import kotlinx.coroutines.delay

class GamepadInput(private val send: (Frame) -> Unit) {
    val pad = Gamepad()
    var onScreenshot: () -> Unit = {}
    var moving by mutableStateOf(false)
        private set
    var cursor by mutableStateOf(Offset(pad.x, pad.y))
        private set
    var lastActive by mutableLongStateOf(Long.MIN_VALUE / 2)
        private set

    fun button(keyCode: Int, down: Boolean) {
        val now = System.currentTimeMillis()
        pad.button(keyCode, down, now).forEach(::dispatch)
        lastActive = pad.lastMovedAt
    }

    fun stick(x: Float, y: Float) {
        pad.stick(x, y)
        moving = pad.moving
    }

    fun tick(now: Long) {
        pad.tick(now)?.let(::dispatch)
        cursor = Offset(pad.x, pad.y)
        lastActive = pad.lastMovedAt
    }

    fun releaseAll() {
        pad.releaseAll().forEach(::dispatch)
        moving = false
    }

    private fun dispatch(action: PadAction) {
        send(
            when (action) {
                is PadAction.Key -> ClientMessages.key(action.vk, action.down)
                is PadAction.Button -> ClientMessages.pointer(
                    if (action.down) PointerAction.Down else PointerAction.Up,
                    action.button,
                    action.x.takeIf { action.down } ?: pad.x,
                    action.y.takeIf { action.down } ?: pad.y,
                )
                is PadAction.Scroll -> ClientMessages.scroll(0, action.dy, action.x, action.y)
                is PadAction.Move -> ClientMessages.pointer(PointerAction.Move, MouseButton.Left, action.x, action.y)
                PadAction.Screenshot -> return onScreenshot()
            },
        )
    }
}

@Composable
fun rememberGamepadInput(
    send: (Frame) -> Unit,
    aspect: Float,
    prefs: GamepadPrefs,
    onScreenshot: () -> Unit,
): GamepadInput {
    val input = remember { GamepadInput(send) }
    input.pad.aspect = aspect
    input.pad.prefs = prefs
    input.onScreenshot = onScreenshot
    val context = LocalContext.current
    LaunchedEffect(input.moving) {
        while (input.moving) withFrameMillis { input.tick(System.currentTimeMillis()) }
    }
    DisposableEffect(input) {
        val manager = context.getSystemService(InputManager::class.java)
        val listener = object : InputManager.InputDeviceListener {
            override fun onInputDeviceAdded(deviceId: Int) = Unit
            override fun onInputDeviceChanged(deviceId: Int) = Unit
            override fun onInputDeviceRemoved(deviceId: Int) = input.releaseAll()
        }
        manager.registerInputDeviceListener(listener, null)
        onDispose {
            manager.unregisterInputDeviceListener(listener)
            input.releaseAll()
        }
    }
    return input
}

@Composable
fun GamepadCursor(input: GamepadInput, modifier: Modifier = Modifier) {
    var now by remember { mutableLongStateOf(System.currentTimeMillis()) }
    LaunchedEffect(input.lastActive) {
        now = System.currentTimeMillis()
        delay(Gamepad.CURSOR_FADE_MS)
        now = System.currentTimeMillis()
    }
    val alpha by animateFloatAsState(if (now - input.lastActive < Gamepad.CURSOR_FADE_MS) 1f else 0f, label = "cursor")
    if (alpha == 0f) return
    Canvas(modifier) {
        val center = Offset(input.cursor.x * size.width, input.cursor.y * size.height)
        drawCircle(Color.Black.copy(alpha = 0.5f * alpha), radius = 10.dp.toPx(), center = center)
        drawCircle(Color.White.copy(alpha = alpha), radius = 8.dp.toPx(), center = center, style = Stroke(2.dp.toPx()))
    }
}
