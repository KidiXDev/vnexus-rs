package com.kidixdev.vnexusplay.stream

import android.view.KeyEvent

object VirtualKeys {
    const val BACK = 0x08
    const val TAB = 0x09
    const val RETURN = 0x0D
    const val SHIFT = 0x10
    const val CONTROL = 0x11
    const val ESCAPE = 0x1B
    const val SPACE = 0x20
    const val PAGE_UP = 0x21
    const val PAGE_DOWN = 0x22
    const val LEFT = 0x25
    const val UP = 0x26
    const val RIGHT = 0x27
    const val DOWN = 0x28

    private val fixed = mapOf(
        KeyEvent.KEYCODE_DEL to BACK,
        KeyEvent.KEYCODE_TAB to TAB,
        KeyEvent.KEYCODE_ENTER to RETURN,
        KeyEvent.KEYCODE_NUMPAD_ENTER to RETURN,
        KeyEvent.KEYCODE_SHIFT_LEFT to SHIFT,
        KeyEvent.KEYCODE_SHIFT_RIGHT to SHIFT,
        KeyEvent.KEYCODE_CTRL_LEFT to CONTROL,
        KeyEvent.KEYCODE_CTRL_RIGHT to CONTROL,
        KeyEvent.KEYCODE_ESCAPE to ESCAPE,
        KeyEvent.KEYCODE_SPACE to SPACE,
        KeyEvent.KEYCODE_PAGE_UP to PAGE_UP,
        KeyEvent.KEYCODE_PAGE_DOWN to PAGE_DOWN,
        KeyEvent.KEYCODE_MOVE_END to 0x23,
        KeyEvent.KEYCODE_MOVE_HOME to 0x24,
        KeyEvent.KEYCODE_DPAD_LEFT to LEFT,
        KeyEvent.KEYCODE_DPAD_UP to UP,
        KeyEvent.KEYCODE_DPAD_RIGHT to RIGHT,
        KeyEvent.KEYCODE_DPAD_DOWN to DOWN,
        KeyEvent.KEYCODE_INSERT to 0x2D,
        KeyEvent.KEYCODE_FORWARD_DEL to 0x2E,
        KeyEvent.KEYCODE_COMMA to 0xBC,
        KeyEvent.KEYCODE_PERIOD to 0xBE,
        KeyEvent.KEYCODE_MINUS to 0xBD,
        KeyEvent.KEYCODE_EQUALS to 0xBB,
        KeyEvent.KEYCODE_SLASH to 0xBF,
        KeyEvent.KEYCODE_SEMICOLON to 0xBA,
        KeyEvent.KEYCODE_APOSTROPHE to 0xDE,
        KeyEvent.KEYCODE_LEFT_BRACKET to 0xDB,
        KeyEvent.KEYCODE_RIGHT_BRACKET to 0xDD,
        KeyEvent.KEYCODE_BACKSLASH to 0xDC,
        KeyEvent.KEYCODE_GRAVE to 0xC0,
    )

    val names: Map<Int, String> = linkedMapOf(
        RETURN to "Enter",
        SPACE to "Space",
        ESCAPE to "Escape",
        CONTROL to "Ctrl",
        SHIFT to "Shift",
        TAB to "Tab",
        BACK to "Backspace",
        UP to "Up",
        DOWN to "Down",
        LEFT to "Left",
        RIGHT to "Right",
        PAGE_UP to "Page Up",
        PAGE_DOWN to "Page Down",
        0x24 to "Home",
        0x23 to "End",
        0x2D to "Insert",
        0x2E to "Delete",
    ) + (1..12).associate { 0x6F + it to "F$it" } +
        ('A'..'Z').associate { it.code to it.toString() } +
        ('0'..'9').associate { it.code to it.toString() } +
        mapOf(
            0xC0 to "`", 0xBD to "-", 0xBB to "=", 0xDB to "[", 0xDD to "]", 0xDC to "\\",
            0xBA to ";", 0xDE to "'", 0xBC to ",", 0xBE to ".", 0xBF to "/",
        )

    fun fromKeyCode(code: Int): Int? = when (code) {
        in KeyEvent.KEYCODE_A..KeyEvent.KEYCODE_Z -> 0x41 + code - KeyEvent.KEYCODE_A
        in KeyEvent.KEYCODE_0..KeyEvent.KEYCODE_9 -> 0x30 + code - KeyEvent.KEYCODE_0
        in KeyEvent.KEYCODE_F1..KeyEvent.KEYCODE_F12 -> 0x70 + code - KeyEvent.KEYCODE_F1
        in KeyEvent.KEYCODE_NUMPAD_0..KeyEvent.KEYCODE_NUMPAD_9 -> 0x60 + code - KeyEvent.KEYCODE_NUMPAD_0
        else -> fixed[code]
    }
}
