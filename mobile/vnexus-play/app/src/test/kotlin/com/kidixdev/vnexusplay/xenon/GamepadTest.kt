package com.kidixdev.vnexusplay.xenon

import android.view.KeyEvent
import com.kidixdev.vnexusplay.stream.Gamepad
import com.kidixdev.vnexusplay.stream.GamepadPrefs
import com.kidixdev.vnexusplay.stream.PadAction
import com.kidixdev.vnexusplay.stream.PadBinding
import com.kidixdev.vnexusplay.stream.PadButton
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
        assertEquals(emptyList<PadAction>(), pad.button(KeyEvent.KEYCODE_BUTTON_L1, down = false, now = 0))
        assertEquals(PadAction.Scroll(120, 0.5f, 0.5f), press(KeyEvent.KEYCODE_BUTTON_L1))
    }

    @Test
    fun remappingWhileHeldReleasesTheOldKey() {
        val pad = Gamepad()
        pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = true, now = 0)
        pad.prefs = GamepadPrefs().bind(PadButton.R1, PadBinding.Screenshot)
        assertEquals(listOf(PadAction.Key(VirtualKeys.CONTROL, false)), pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = false, now = 1))
        assertEquals(listOf(PadAction.Screenshot), pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = true, now = 2))
        assertEquals(emptyList<PadAction>(), pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = false, now = 3))
    }

    @Test
    fun aKeyOnTwoButtonsStaysDownUntilBothAreReleased() {
        val pad = Gamepad()
        pad.prefs = GamepadPrefs().bind(PadButton.R2, PadBinding.Key(VirtualKeys.CONTROL))
        assertEquals(1, pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = true, now = 0).size)
        assertEquals(emptyList<PadAction>(), pad.button(KeyEvent.KEYCODE_BUTTON_R2, down = true, now = 1))
        assertEquals(emptyList<PadAction>(), pad.button(KeyEvent.KEYCODE_BUTTON_R1, down = false, now = 2))
        assertEquals(
            listOf(PadAction.Key(VirtualKeys.CONTROL, false)),
            pad.button(KeyEvent.KEYCODE_BUTTON_R2, down = false, now = 3),
        )
    }

    @Test
    fun cursorSpeedScalesTheMovement() {
        val pad = Gamepad()
        pad.prefs = GamepadPrefs(cursorSpeed = 2f)
        pad.stick(1f, 0f)
        pad.tick(0)
        assertEquals(0.7f, pad.tick(100)!!.x, 0.001f)
    }

    @Test
    fun savedLayoutsSurviveARoundTripAndBadValues() {
        val prefs = PadBinding.choices.zip(PadButton.entries)
            .fold(GamepadPrefs(cursorSpeed = 1.75f)) { prefs, (binding, button) -> prefs.bind(button, binding) }
        assertEquals(prefs, GamepadPrefs.decode(prefs.encode()))
        PadBinding.choices.forEach { binding ->
            val single = GamepadPrefs().bind(PadButton.A, binding)
            assertEquals(single, GamepadPrefs.decode(single.encode()))
        }
        assertEquals(GamepadPrefs(), GamepadPrefs.decode(null))
        assertEquals(GamepadPrefs(), GamepadPrefs.decode("speed=NaN\nA=Launch Missiles\nZ=Space\n\n="))
        assertEquals(GamepadPrefs(), GamepadPrefs().bind(PadButton.A, PadBinding.None).bind(PadButton.A, PadButton.A.default))
    }
}
