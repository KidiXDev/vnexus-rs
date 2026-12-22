package com.kidixdev.vnexusplay.xenon

import androidx.compose.ui.geometry.Offset
import com.kidixdev.vnexusplay.stream.TouchGesture
import com.kidixdev.vnexusplay.stream.TouchOutput
import org.junit.Assert.assertEquals
import org.junit.Test

class TouchGestureTest {
    private val sent = mutableListOf<String>()
    private val output = object : TouchOutput {
        override fun pointer(action: PointerAction, at: Offset) {
            sent += "$action ${at.x.toInt()},${at.y.toInt()}"
        }

        override fun click(button: MouseButton, at: Offset) {
            sent += "Click $button ${at.x.toInt()},${at.y.toInt()}"
        }

        override fun scroll(notch: Int, at: Offset) {
            sent += "Scroll $notch"
        }
    }

    private fun gesture() = TouchGesture(Offset(100f, 100f), 0, slop = 10f, scrollStep = 40f, output)

    private fun fingers(vararg y: Pair<Long, Float>) = y.associate { (id, at) -> id to Offset(100f + id * 50, at) }

    @Test
    fun tapsClickWhereTheFirstFingerLanded() {
        gesture().apply {
            update(fingers(0L to 104f), 20)
            finish(cancelled = false)
        }
        gesture().apply {
            update(fingers(0L to 100f, 1L to 100f), 20)
            update(fingers(0L to 104f, 1L to 97f), 40)
            update(fingers(1L to 97f), 50)
            finish(cancelled = false)
        }
        assertEquals(listOf("Click Left 100,100", "Click Right 100,100"), sent)
    }

    @Test
    fun aLateSecondFingerScrollsWithoutClicking() {
        gesture().apply {
            update(fingers(0L to 115f), 30)
            update(fingers(0L to 120f, 1L to 100f), 60)
            update(fingers(0L to 160f, 1L to 140f), 80)
            finish(cancelled = false)
        }
        assertEquals(listOf("Scroll 1"), sent)
    }

    @Test
    fun aShortScrollOrPinchIsNotARightClick() {
        gesture().apply {
            update(fingers(0L to 100f, 1L to 100f), 20)
            update(fingers(0L to 120f, 1L to 120f), 40)
            finish(cancelled = false)
        }
        gesture().apply {
            update(fingers(0L to 100f, 1L to 100f), 20)
            update(fingers(0L to 50f, 1L to 150f), 40)
            finish(cancelled = false)
        }
        assertEquals(emptyList<String>(), sent)
    }

    @Test
    fun fastScrollsSendEveryNotchAndKeepTheRemainder() {
        gesture().apply {
            update(fingers(0L to 300f, 1L to 300f), 20)
            update(fingers(0L to 200f, 1L to 200f), 40)
            update(fingers(0L to 180f, 1L to 180f), 60)
            update(fingers(0L to 220f, 1L to 220f), 80)
        }
        assertEquals(listOf("Scroll -1", "Scroll -1", "Scroll -1", "Scroll 1"), sent)
    }

    @Test
    fun liftingOrAddingAFingerDoesNotScroll() {
        gesture().apply {
            update(fingers(0L to 100f, 1L to 500f), 20)
            update(fingers(0L to 100f), 40)
            update(fingers(0L to 100f, 2L to 900f), 60)
            update(fingers(0L to 100f, 2L to 900f, 3L to 0f), 80)
        }
        assertEquals(emptyList<String>(), sent)
    }

    @Test
    fun dragsStartAtTheFirstPointAndQuickFlicksStillCount() {
        val drag = listOf("Move 100,100", "Down 100,100", "Move 100,150")
        gesture().apply {
            update(fingers(0L to 150f), TouchGesture.DRAG_DELAY_MS)
            assertEquals(drag, sent)
            update(fingers(0L to 180f), TouchGesture.DRAG_DELAY_MS + 20)
            finish(cancelled = false)
        }
        assertEquals(drag + listOf("Move 100,180", "Up 100,180"), sent)

        sent.clear()
        gesture().apply {
            update(fingers(0L to 150f), 30)
            finish(cancelled = false)
        }
        assertEquals(drag + "Up 100,150", sent)
    }

    @Test
    fun aCancelledTouchNeverClicksButReleasesADrag() {
        gesture().finish(cancelled = true)
        gesture().apply {
            update(fingers(0L to 150f), 30)
            finish(cancelled = true)
        }
        assertEquals(emptyList<String>(), sent)

        gesture().apply {
            update(fingers(0L to 150f), TouchGesture.DRAG_DELAY_MS)
            finish(cancelled = true)
        }
        assertEquals("Up 100,150", sent.last())
    }
}
