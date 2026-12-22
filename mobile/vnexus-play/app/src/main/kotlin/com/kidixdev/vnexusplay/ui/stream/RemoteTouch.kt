package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.xenon.ClientMessages
import com.kidixdev.vnexusplay.xenon.Frame
import com.kidixdev.vnexusplay.xenon.MouseButton
import com.kidixdev.vnexusplay.xenon.PointerAction

private const val WHEEL_NOTCH = 120

fun Modifier.remoteTouch(feedback: TouchFeedback, send: (Frame) -> Unit): Modifier = pointerInput(Unit) {
    val slop = viewConfiguration.touchSlop
    val scrollStep = 40.dp.toPx()

    fun pointer(action: PointerAction, button: MouseButton, at: Offset) = send(
        ClientMessages.pointer(
            action,
            button,
            (at.x / size.width).coerceIn(0f, 1f),
            (at.y / size.height).coerceIn(0f, 1f),
        ),
    )

    fun click(button: MouseButton, at: Offset) {
        feedback.tap(at)
        pointer(PointerAction.Move, button, at)
        pointer(PointerAction.Down, button, at)
        pointer(PointerAction.Up, button, at)
    }

    awaitEachGesture {
        val start = awaitFirstDown(requireUnconsumed = false).position
        var last = start
        feedback.press(start)
        var dragging = false
        var multiTouch = false
        var scrolled = false
        var scrollAnchor = 0f

        while (true) {
            val event = awaitPointerEvent()
            val pressed = event.changes.filter { it.pressed }
            event.changes.forEach { it.consume() }
            if (pressed.isEmpty()) break
            if (pressed.size >= 2) {
                val centroid = pressed.map { it.position.y }.average().toFloat()
                if (!multiTouch) {
                    multiTouch = true
                    feedback.release()
                    scrollAnchor = centroid
                    if (dragging) pointer(PointerAction.Up, MouseButton.Left, last)
                    dragging = false
                }
                val steps = ((centroid - scrollAnchor) / scrollStep).toInt()
                if (steps != 0) {
                    scrolled = true
                    scrollAnchor += steps * scrollStep
                    send(
                        ClientMessages.scroll(
                            0,
                            steps * WHEEL_NOTCH,
                            (start.x / size.width).coerceIn(0f, 1f),
                            (start.y / size.height).coerceIn(0f, 1f),
                        ),
                    )
                }
            } else if (!multiTouch) {
                last = pressed.first().position
                feedback.press(last)
                if (!dragging && (last - start).getDistance() > slop) {
                    dragging = true
                    pointer(PointerAction.Move, MouseButton.Left, start)
                    pointer(PointerAction.Down, MouseButton.Left, start)
                }
                if (dragging) pointer(PointerAction.Move, MouseButton.Left, last)
            }
        }

        feedback.release()
        when {
            multiTouch -> if (!scrolled) click(MouseButton.Right, start)
            dragging -> pointer(PointerAction.Up, MouseButton.Left, last)
            else -> click(MouseButton.Left, start)
        }
    }
}
