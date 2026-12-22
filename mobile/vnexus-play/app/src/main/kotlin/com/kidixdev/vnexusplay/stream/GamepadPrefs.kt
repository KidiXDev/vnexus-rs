package com.kidixdev.vnexusplay.stream

import android.view.KeyEvent
import com.kidixdev.vnexusplay.xenon.MouseButton

private const val WHEEL_NOTCH = 120

sealed interface PadBinding {
    val label: String

    data object None : PadBinding {
        override val label = "None"
    }

    data object Screenshot : PadBinding {
        override val label = "Screenshot"
    }

    data class Mouse(val button: MouseButton) : PadBinding {
        override val label = "${button.name} Click"
    }

    data class Scroll(val dy: Int) : PadBinding {
        override val label = if (dy > 0) "Scroll Up" else "Scroll Down"
    }

    data class Key(val vk: Int) : PadBinding {
        override val label = VirtualKeys.names[vk] ?: "Key $vk"
    }

    companion object {
        val ScrollUp = Scroll(WHEEL_NOTCH)
        val ScrollDown = Scroll(-WHEEL_NOTCH)

        val choices: List<PadBinding> =
            listOf(None) + MouseButton.entries.map(::Mouse) + ScrollUp + ScrollDown + Screenshot +
                VirtualKeys.names.keys.map(::Key)
    }
}

enum class PadButton(val label: String, val keyCode: Int, val default: PadBinding) {
    A("A", KeyEvent.KEYCODE_BUTTON_A, PadBinding.Mouse(MouseButton.Left)),
    B("B", KeyEvent.KEYCODE_BUTTON_B, PadBinding.Mouse(MouseButton.Right)),
    X("X", KeyEvent.KEYCODE_BUTTON_X, PadBinding.Key(VirtualKeys.SPACE)),
    Y("Y", KeyEvent.KEYCODE_BUTTON_Y, PadBinding.Key(VirtualKeys.RETURN)),
    L1("LB", KeyEvent.KEYCODE_BUTTON_L1, PadBinding.ScrollUp),
    R1("RB", KeyEvent.KEYCODE_BUTTON_R1, PadBinding.Key(VirtualKeys.CONTROL)),
    L2("LT", KeyEvent.KEYCODE_BUTTON_L2, PadBinding.None),
    R2("RT", KeyEvent.KEYCODE_BUTTON_R2, PadBinding.None),
    L3("Left Stick Press", KeyEvent.KEYCODE_BUTTON_THUMBL, PadBinding.None),
    R3("Right Stick Press", KeyEvent.KEYCODE_BUTTON_THUMBR, PadBinding.None),
    Select("Select", KeyEvent.KEYCODE_BUTTON_SELECT, PadBinding.None),
    Start("Start", KeyEvent.KEYCODE_BUTTON_START, PadBinding.Key(VirtualKeys.ESCAPE)),
    Up("D-pad Up", KeyEvent.KEYCODE_DPAD_UP, PadBinding.Key(VirtualKeys.UP)),
    Down("D-pad Down", KeyEvent.KEYCODE_DPAD_DOWN, PadBinding.Key(VirtualKeys.DOWN)),
    Left("D-pad Left", KeyEvent.KEYCODE_DPAD_LEFT, PadBinding.Key(VirtualKeys.LEFT)),
    Right("D-pad Right", KeyEvent.KEYCODE_DPAD_RIGHT, PadBinding.Key(VirtualKeys.RIGHT));

    companion object {
        fun fromKeyCode(keyCode: Int) = entries.firstOrNull { it.keyCode == keyCode }
    }
}

/** Only changed buttons are stored, so new defaults reach existing users. */
data class GamepadPrefs(
    val changed: Map<PadButton, PadBinding> = emptyMap(),
    val cursorSpeed: Float = 1f,
) {
    fun binding(button: PadButton) = changed[button] ?: button.default

    fun bind(button: PadButton, binding: PadBinding) =
        copy(changed = if (binding == button.default) changed - button else changed + (button to binding))

    fun encode() = (listOf("$SPEED=$cursorSpeed") + changed.map { (button, binding) -> "${button.name}=${binding.label}" })
        .joinToString("\n")

    companion object {
        val CursorSpeeds = 0.25f..3f
        private const val SPEED = "speed"

        fun decode(text: String?): GamepadPrefs {
            val values = text.orEmpty().lineSequence().associate { it.substringBefore('=') to it.substringAfter('=', "") }
            return GamepadPrefs(
                changed = PadButton.entries.mapNotNull { button ->
                    PadBinding.choices.firstOrNull { it.label == values[button.name] }?.let { button to it }
                }.toMap(),
                cursorSpeed = values[SPEED]?.toFloatOrNull()?.takeIf { it in CursorSpeeds } ?: 1f,
            )
        }
    }
}
