package com.kidixdev.vnexusplay.xenon

import android.view.KeyEvent
import com.kidixdev.vnexusplay.stream.Gamepad
import com.kidixdev.vnexusplay.stream.PadAction
import com.kidixdev.vnexusplay.stream.VirtualKeys
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class GamepadTest {
    @Test
    fun smallDeflectionsStayInTheDeadZone() {
        val pad = Gamepad()
        pad.stick(0.1f, -0.14f)
        pad.tick(0)
        assertNull(pad.tick(100))
        assertEquals(0.5f, pad.x)
        assertEquals(0.5f, pad.y)
    }

    @Test
    fun fullTiltCrossesAPictureWidthPerSecondAndStopsAtTheEdge() {
        val pad = Gamepad(aspect = 2f)
        pad.stick(1f, 1f)
        pad.tick(0)
        val move = pad.tick(250)!!
        assertEquals(0.75f, move.x, 0.001f)
        assertEquals(1f, move.y, 0.001f)
        assertNull(pad.tick(260))
        repeat(10) { pad.tick(300L + it * 100) }
        assertEquals(1f, pad.x)
        assertTrue(pad.cursorVisible(1_200))
        assertFalse(pad.cursorVisible(1_200 + Gamepad.CURSOR_FADE_MS))
    }

    @Test
    fun rbHoldsControlUntilReleasedAndRepeatsAreIgnored() {
        val pad = Gamepad()
        val down = pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = true, now = 0)
        assertEquals(listOf(PadAction.Key(VirtualKeys.CONTROL, true)), down)
        assertEquals(emptyList<PadAction>(), pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = true, now = 10))
        assertEquals(listOf(PadAction.Key(VirtualKeys.CONTROL, false)), pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = false, now = 20))
        assertEquals(emptyList<PadAction>(), pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = false, now = 30))
    }

    @Test
    fun disconnectReleasesHeldButtonsAndKeys() {
        val pad = Gamepad()
        pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = true, now = 0)
        pad.button(KeyEvent.KEYCODE_BUTTON_A, down = true, now = 0)
        pad.button(KeyEvent.KEYCODE_DPAD_UP, down = true, now = 0)
        pad.stick(1f, 0f)
        val released = pad.releaseAll()
        assertEquals(
            setOf(
                PadAction.Key(VirtualKeys.CONTROL, false),
                PadAction.Button(MouseButton.Left, false, 0f, 0f),
                PadAction.Key(0x26, false),
            ),
            released.toSet(),
        )
        assertFalse(pad.moving)
        assertEquals(emptyList<PadAction>(), pad.releaseAll())
    }

    @Test
    fun buttonsMapToTheDefaultLayout() {
        val pad = Gamepad()
        fun press(code: Int) = pad.button(code, down = true, now = 0).single()
        assertEquals(PadAction.Button(MouseButton.Left, true, 0.5f, 0.5f), press(KeyEvent.KEYCODE_BUTTON_A))
        assertEquals(PadAction.Button(MouseButton.Right, true, 0.5f, 0.5f), press(KeyEvent.KEYCODE_BUTTON_B))
        assertEquals(PadAction.Key(VirtualKeys.SPACE, true), press(KeyEvent.KEYCODE_BUTTON_X))
        assertEquals(PadAction.Key(VirtualKeys.RETURN, true), press(KeyEvent.KEYCODE_BUTTON_Y))
        assertEquals(PadAction.Key(VirtualKeys.ESCAPE, true), press(KeyEvent.KEYCODE_BUTTON_START))
        assertEquals(PadAction.Scroll(120, 0.5f, 0.5f), press(KeyEvent.KEYCODE_BUTTON_L1))
        assertEquals(PadAction.Scroll(120, 0.5f, 0.5f), press(KeyEvent.KEYCODE_BUTTON_L1))
    }
}
