package com.kidixdev.vnexusplay.stream

import com.kidixdev.vnexusplay.xenon.MouseButton
import kotlin.math.abs
import kotlin.math.sign

sealed interface PadAction {
    data class Key(val vk: Int, val down: Boolean) : PadAction
    data class Button(val button: MouseButton, val down: Boolean, val x: Float, val y: Float) : PadAction
    data class Scroll(val dy: Int, val x: Float, val y: Float) : PadAction
    data class Move(val x: Float, val y: Float) : PadAction
    data object Screenshot : PadAction
}

/** Maps a controller to game input. The cursor is in picture coordinates, 0 to 1. */
class Gamepad(var aspect: Float = 16f / 9f) {
    var prefs = GamepadPrefs()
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
    private val held = linkedMapOf<PadButton, PadAction?>()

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
        val distance = prefs.cursorSpeed * (now - previous) / 1000f
        x = (x + stickX * distance).coerceIn(0f, 1f)
        y = (y + stickY * distance * aspect).coerceIn(0f, 1f)
        lastMovedAt = now
        if (now - lastSent < MOVE_INTERVAL_MS) return null
        lastSent = now
        return PadAction.Move(x, y)
    }

    fun button(keyCode: Int, down: Boolean, now: Long): List<PadAction> {
        val button = PadButton.fromKeyCode(keyCode) ?: return emptyList()
        if (down) lastMovedAt = now
        return if (down) press(button) else release(button)
    }

    private fun press(button: PadButton): List<PadAction> {
        if (button in held) return emptyList()
        val action = when (val binding = prefs.binding(button)) {
            is PadBinding.Mouse -> PadAction.Button(binding.button, true, x, y)
            is PadBinding.Key -> PadAction.Key(binding.vk, true)
            is PadBinding.Scroll -> PadAction.Scroll(binding.dy, x, y)
            PadBinding.Screenshot -> PadAction.Screenshot
            PadBinding.None -> null
        }
        val release = action?.released()
        val alreadyDown = release != null && release in held.values
        held[button] = release
        return listOfNotNull(action.takeUnless { alreadyDown })
    }

    private fun release(button: PadButton): List<PadAction> {
        val release = held.remove(button)
        return listOfNotNull(release.takeUnless { it in held.values })
    }

    /** Releases everything still held, for a disconnected controller. */
    fun releaseAll(): List<PadAction> {
        stick(0f, 0f)
        return held.values.filterNotNull().distinct().also { held.clear() }
    }

    private fun PadAction.released() = when (this) {
        is PadAction.Key -> copy(down = false)
        is PadAction.Button -> PadAction.Button(button, false, 0f, 0f)
        else -> null
    }

    companion object {
        const val DEAD_ZONE = 0.15f
        const val MOVE_INTERVAL_MS = 16L
        const val CURSOR_FADE_MS = 3_000L

        fun handles(keyCode: Int) = PadButton.fromKeyCode(keyCode) != null

        private fun deadZone(value: Float): Float {
            val magnitude = abs(value)
            if (magnitude < DEAD_ZONE) return 0f
            return sign(value) * ((magnitude - DEAD_ZONE) / (1f - DEAD_ZONE)).coerceAtMost(1f)
        }
    }
}
