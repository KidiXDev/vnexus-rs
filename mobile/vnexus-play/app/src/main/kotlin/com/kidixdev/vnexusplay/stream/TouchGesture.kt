package com.kidixdev.vnexusplay.stream

import androidx.compose.ui.geometry.Offset
import com.kidixdev.vnexusplay.xenon.MouseButton
import com.kidixdev.vnexusplay.xenon.PointerAction
import kotlin.math.abs
import kotlin.math.sign

interface TouchOutput {
    fun pointer(action: PointerAction, at: Offset)
    fun click(button: MouseButton, at: Offset)
    fun scroll(notch: Int, at: Offset)
}

/** One touch from the first finger down to the last finger up, turned into mouse input. */
class TouchGesture(
    private val start: Offset,
    private val startedAt: Long,
    private val slop: Float,
    private val scrollStep: Float,
    private val output: TouchOutput,
) {
    var multiTouch = false
        private set
    private val origins = mutableMapOf<Long, Offset>()
    private var previous = emptyMap<Long, Offset>()
    private var last = start
    private var moved = false
    private var dragging = false
    private var pendingScroll = 0f

    fun update(fingers: Map<Long, Offset>, now: Long) {
        fingers.forEach { (id, at) ->
            val origin = origins.getOrPut(id) { if (origins.isEmpty()) start else at }
            if ((at - origin).getDistance() > slop) moved = true
        }
        when {
            fingers.size >= 2 && !multiTouch -> {
                multiTouch = true
                endDrag()
            }
            fingers.size >= 2 -> scroll(fingers)
            !multiTouch -> drag(fingers.values.first(), now)
        }
        previous = fingers
    }

    fun finish(cancelled: Boolean) {
        when {
            dragging -> endDrag()
            cancelled -> Unit
            multiTouch -> if (!moved) output.click(MouseButton.Right, start)
            moved -> {
                startDrag()
                endDrag()
            }
            else -> output.click(MouseButton.Left, start)
        }
    }

    private fun drag(at: Offset, now: Long) {
        last = at
        if (dragging) {
            output.pointer(PointerAction.Move, at)
        } else if (moved && now - startedAt >= DRAG_DELAY_MS) {
            startDrag()
        }
    }

    private fun startDrag() {
        dragging = true
        output.pointer(PointerAction.Move, start)
        output.pointer(PointerAction.Down, start)
        output.pointer(PointerAction.Move, last)
    }

    private fun endDrag() {
        if (dragging) output.pointer(PointerAction.Up, last)
        dragging = false
    }

    private fun scroll(fingers: Map<Long, Offset>) {
        val travel = fingers.mapNotNull { (id, at) -> previous[id]?.let { at.y - it.y } }
        if (travel.isEmpty()) return
        pendingScroll += travel.average().toFloat()
        while (abs(pendingScroll) >= scrollStep) {
            val direction = pendingScroll.sign
            pendingScroll -= direction * scrollStep
            output.scroll(direction.toInt(), start)
        }
    }

    companion object {
        /** Leaves the second finger time to land before one finger counts as a drag. */
        const val DRAG_DELAY_MS = 100L
    }
}
