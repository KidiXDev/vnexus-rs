package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.stream.TouchGesture
import com.kidixdev.vnexusplay.stream.TouchOutput
import com.kidixdev.vnexusplay.xenon.ClientMessages
import com.kidixdev.vnexusplay.xenon.Frame
import com.kidixdev.vnexusplay.xenon.MouseButton
import com.kidixdev.vnexusplay.xenon.PointerAction

private const val WHEEL_NOTCH = 120

fun Modifier.remoteTouch(feedback: TouchFeedback, send: (Frame) -> Unit): Modifier = pointerInput(Unit) {
    val slop = viewConfiguration.touchSlop
    val scrollStep = 40.dp.toPx()

    val output = object : TouchOutput {
        private fun x(at: Offset) = (at.x / size.width).coerceIn(0f, 1f)

        private fun y(at: Offset) = (at.y / size.height).coerceIn(0f, 1f)

        private fun mouse(action: PointerAction, button: MouseButton, at: Offset) =
            send(ClientMessages.pointer(action, button, x(at), y(at)))

        override fun pointer(action: PointerAction, at: Offset) = mouse(action, MouseButton.Left, at)

        override fun click(button: MouseButton, at: Offset) {
            feedback.tap(at)
            mouse(PointerAction.Move, button, at)
            mouse(PointerAction.Down, button, at)
            mouse(PointerAction.Up, button, at)
        }

        override fun scroll(notch: Int, at: Offset) =
            send(ClientMessages.scroll(0, notch * WHEEL_NOTCH, x(at), y(at)))
    }

    awaitEachGesture {
        val down = awaitFirstDown(requireUnconsumed = false)
        val gesture = TouchGesture(down.position, down.uptimeMillis, slop, scrollStep, output)
        feedback.press(down.position)
        var cancelled = true
        try {
            while (true) {
                val event = awaitPointerEvent()
                val taken = event.changes.any { it.isConsumed }
                event.changes.forEach { it.consume() }
                val pressed = event.changes.filter { it.pressed }
                if (pressed.isEmpty()) {
                    cancelled = taken
                    break
                }
                gesture.update(pressed.associate { it.id.value to it.position }, pressed.first().uptimeMillis)
                if (gesture.multiTouch) feedback.release() else feedback.press(pressed.first().position)
            }
        } finally {
            feedback.release()
            gesture.finish(cancelled)
        }
    }
}
