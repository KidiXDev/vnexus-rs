package com.kidixdev.vnexusplay.ui.stream

import android.content.Context
import kotlin.math.roundToInt
import android.text.InputType
import android.view.InputDevice
import android.view.InputEvent
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.SurfaceView
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputMethodManager
import com.kidixdev.vnexusplay.stream.Gamepad
import com.kidixdev.vnexusplay.stream.VirtualKeys
import com.kidixdev.vnexusplay.xenon.MAX_TEXT_CHARS

private const val TRIGGER_PRESS = 0.5f
private const val TRIGGER_RELEASE = 0.3f

class StreamSurfaceView(context: Context) : SurfaceView(context) {
    var onKey: (vk: Int, down: Boolean) -> Unit = { _, _ -> }

    var onPadButton: (keyCode: Int, down: Boolean) -> Unit = { _, _ -> }
    var onPadStick: (x: Float, y: Float) -> Unit = { _, _ -> }
    private var hatX = 0
    private var hatY = 0
    private var leftTrigger = false
    private var rightTrigger = false

    var onText: ((String) -> Unit)? = null
        set(value) {
            if ((field == null) == (value == null)) {
                field = value
                return
            }
            field = value
            context.getSystemService(InputMethodManager::class.java).restartInput(this)
        }

    private fun press(vk: Int) {
        onKey(vk, true)
        onKey(vk, false)
    }

    init {
        isFocusable = true
        isFocusableInTouchMode = true
        keepScreenOn = true
    }

    override fun onCheckIsTextEditor() = true

    override fun onCreateInputConnection(outAttrs: EditorInfo): InputConnection {
        outAttrs.imeOptions = EditorInfo.IME_FLAG_NO_FULLSCREEN or EditorInfo.IME_FLAG_NO_EXTRACT_UI or
            EditorInfo.IME_FLAG_NO_ENTER_ACTION
        val send = onText
        if (send == null) {
            outAttrs.inputType = InputType.TYPE_NULL
            return BaseInputConnection(this, false)
        }
        outAttrs.inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        return object : BaseInputConnection(this, true) {
            override fun commitText(text: CharSequence, newCursorPosition: Int): Boolean {
                editable?.clear()
                text.toString().split('\n').forEachIndexed { index, line ->
                    if (index > 0) press(VirtualKeys.RETURN)
                    line.codePoints().toArray().asList().chunked(MAX_TEXT_CHARS).forEach { chunk ->
                        send(String(chunk.toIntArray(), 0, chunk.size))
                    }
                }
                return true
            }

            override fun deleteSurroundingText(beforeLength: Int, afterLength: Int): Boolean {
                if (editable.isNullOrEmpty()) repeat(beforeLength) { press(VirtualKeys.BACK) }
                return super.deleteSurroundingText(beforeLength, afterLength)
            }

            override fun performEditorAction(editorAction: Int): Boolean {
                press(VirtualKeys.RETURN)
                return true
            }
        }
    }

    private fun fromPad(event: InputEvent) =
        event.isFromSource(InputDevice.SOURCE_GAMEPAD) || event.isFromSource(InputDevice.SOURCE_JOYSTICK)

    override fun onGenericMotionEvent(event: MotionEvent): Boolean {
        if (!fromPad(event) || event.action != MotionEvent.ACTION_MOVE) return super.onGenericMotionEvent(event)
        onPadStick(event.getAxisValue(MotionEvent.AXIS_X), event.getAxisValue(MotionEvent.AXIS_Y))
        hatX = hat(hatX, event.getAxisValue(MotionEvent.AXIS_HAT_X), KeyEvent.KEYCODE_DPAD_LEFT, KeyEvent.KEYCODE_DPAD_RIGHT)
        hatY = hat(hatY, event.getAxisValue(MotionEvent.AXIS_HAT_Y), KeyEvent.KEYCODE_DPAD_UP, KeyEvent.KEYCODE_DPAD_DOWN)
        leftTrigger = trigger(leftTrigger, event, MotionEvent.AXIS_LTRIGGER, MotionEvent.AXIS_BRAKE, KeyEvent.KEYCODE_BUTTON_L2)
        rightTrigger = trigger(rightTrigger, event, MotionEvent.AXIS_RTRIGGER, MotionEvent.AXIS_GAS, KeyEvent.KEYCODE_BUTTON_R2)
        return true
    }

    private fun trigger(previous: Boolean, event: MotionEvent, axis: Int, otherAxis: Int, keyCode: Int): Boolean {
        val value = maxOf(event.getAxisValue(axis), event.getAxisValue(otherAxis))
        val pressed = value > if (previous) TRIGGER_RELEASE else TRIGGER_PRESS
        if (pressed != previous) onPadButton(keyCode, pressed)
        return pressed
    }

    private fun hat(previous: Int, value: Float, negative: Int, positive: Int): Int {
        val current = value.roundToInt()
        if (current == previous) return previous
        if (previous != 0) onPadButton(if (previous < 0) negative else positive, false)
        if (current != 0) onPadButton(if (current < 0) negative else positive, true)
        return current
    }

    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        if (!fromPad(event) || !Gamepad.handles(event.keyCode)) return super.dispatchKeyEvent(event)
        if (event.repeatCount == 0) onPadButton(event.keyCode, event.action == KeyEvent.ACTION_DOWN)
        return true
    }

    override fun onKeyDown(keyCode: Int, event: KeyEvent): Boolean {
        val vk = VirtualKeys.fromKeyCode(keyCode) ?: return super.onKeyDown(keyCode, event)
        onKey(vk, true)
        return true
    }

    override fun onKeyUp(keyCode: Int, event: KeyEvent): Boolean {
        val vk = VirtualKeys.fromKeyCode(keyCode) ?: return super.onKeyUp(keyCode, event)
        onKey(vk, false)
        return true
    }

    fun hideKeyboard() {
        context.getSystemService(InputMethodManager::class.java).hideSoftInputFromWindow(windowToken, 0)
    }

    fun toggleKeyboard() {
        val keyboard = context.getSystemService(InputMethodManager::class.java)
        if (rootWindowInsets?.isVisible(android.view.WindowInsets.Type.ime()) == true) {
            keyboard.hideSoftInputFromWindow(windowToken, 0)
        } else {
            requestFocus()
            keyboard.showSoftInput(this, 0)
        }
    }
}
