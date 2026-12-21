package com.kidixdev.vnexusplay.stream

import android.view.KeyEvent
import com.kidixdev.vnexusplay.xenon.MouseButton
import kotlin.math.abs
import kotlin.math.sign

sealed interface PadAction {
    data class Key(val vk: Int, val down: Boolean) : PadAction
    data class Button(val button: MouseButton, val down: Boolean, val x: Float, val y: Float) : PadAction
    data class Scroll(val dy: Int, val x: Float, val y: Float) : PadAction
    data class Move(val x: Float, val y: Float) : PadAction
}

/** Maps a controller to game input. The cursor is in picture coordinates, 0 to 1. */
class Gamepad(var aspect: Float = 16f / 9f) {
    var x = 0.5f
        private set
    var y = 0.5f
        private set
    var lastMovedAt = Long.MIN_VALUE / 2
        private set

    private var stickX = 0f
    private var stickY = 0f
    private var lastTick: Long? = null
    private var lastSent = Long.MIN_VALUE / 2
    private val held = linkedSetOf<PadAction>()

    val moving get() = stickX != 0f || stickY != 0f

    fun cursorVisible(now: Long) = now - lastMovedAt < CURSOR_FADE_MS

    fun stick(rawX: Float, rawY: Float) {
        stickX = deadZone(rawX)
        stickY = deadZone(rawY)
        if (!moving) lastTick = null
    }

    /** Advances the cursor and returns a move at most every 16 ms. */
    fun tick(now: Long): PadAction.Move? {
        val previous = lastTick
        lastTick = now.takeIf { moving }
        if (!moving || previous == null) return null
        val seconds = (now - previous) / 1000f
        x = (x + stickX * seconds).coerceIn(0f, 1f)
        y = (y + stickY * seconds * aspect).coerceIn(0f, 1f)
        lastMovedAt = now
        if (now - lastSent < MOVE_INTERVAL_MS) return null
        lastSent = now
        return PadAction.Move(x, y)
    }

    fun button(keyCode: Int, down: Boolean, now: Long): List<PadAction> {
        if (down) lastMovedAt = now
        val action = when (keyCode) {
            KeyEvent.KEYCODE_BUTTON_A -> PadAction.Button(MouseButton.Left, down, x, y)
            KeyEvent.KEYCODE_BUTTON_B -> PadAction.Button(MouseButton.Right, down, x, y)
            KeyEvent.KEYCODE_BUTTON_X -> PadAction.Key(VirtualKeys.SPACE, down)
            KeyEvent.KEYCODE_BUTTON_Y -> PadAction.Key(VirtualKeys.RETURN, down)
            KeyEvent.KEYCODE_BUTTON_R1 -> PadAction.Key(VirtualKeys.CONTROL, down)
            KeyEvent.KEYCODE_BUTTON_START -> PadAction.Key(VirtualKeys.ESCAPE, down)
            KeyEvent.KEYCODE_BUTTON_L1 -> return if (down) listOf(PadAction.Scroll(WHEEL_NOTCH, x, y)) else emptyList()
            in DPAD -> PadAction.Key(VirtualKeys.fromKeyCode(keyCode) ?: return emptyList(), down)
            else -> return emptyList()
        }
        val release = action.released()
        if (down) {
            if (!held.add(release)) return emptyList()
        } else if (!held.remove(release)) {
            return emptyList()
        }
        return listOf(action)
    }

    /** Releases everything still held, for a disconnected controller. */
    fun releaseAll(): List<PadAction> {
        stick(0f, 0f)
        return held.toList().also { held.clear() }
    }

    private fun PadAction.released() = when (this) {
        is PadAction.Key -> copy(down = false)
        is PadAction.Button -> PadAction.Button(button, false, 0f, 0f)
        else -> this
    }

    companion object {
        const val DEAD_ZONE = 0.15f
        const val MOVE_INTERVAL_MS = 16L
        const val CURSOR_FADE_MS = 3_000L
        const val WHEEL_NOTCH = 120

        private val DPAD = setOf(
            KeyEvent.KEYCODE_DPAD_LEFT,
            KeyEvent.KEYCODE_DPAD_UP,
            KeyEvent.KEYCODE_DPAD_RIGHT,
            KeyEvent.KEYCODE_DPAD_DOWN,
        )

        fun handles(keyCode: Int) = keyCode in DPAD || keyCode in setOf(
            KeyEvent.KEYCODE_BUTTON_A,
            KeyEvent.KEYCODE_BUTTON_B,
            KeyEvent.KEYCODE_BUTTON_X,
            KeyEvent.KEYCODE_BUTTON_Y,
            KeyEvent.KEYCODE_BUTTON_R1,
            KeyEvent.KEYCODE_BUTTON_L1,
            KeyEvent.KEYCODE_BUTTON_START,
        )

        private fun deadZone(value: Float): Float {
            val magnitude = abs(value)
            if (magnitude < DEAD_ZONE) return 0f
            return sign(value) * ((magnitude - DEAD_ZONE) / (1f - DEAD_ZONE)).coerceAtMost(1f)
        }
    }
}
