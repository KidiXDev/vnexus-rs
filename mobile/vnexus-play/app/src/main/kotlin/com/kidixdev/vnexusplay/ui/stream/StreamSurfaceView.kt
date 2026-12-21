package com.kidixdev.vnexusplay.ui.stream

import android.content.Context
import android.text.InputType
import android.view.KeyEvent
import android.view.SurfaceView
import android.view.inputmethod.BaseInputConnection
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputConnection
import android.view.inputmethod.InputMethodManager
import com.kidixdev.vnexusplay.stream.VirtualKeys

class StreamSurfaceView(context: Context) : SurfaceView(context) {
    var onKey: (vk: Int, down: Boolean) -> Unit = { _, _ -> }

    init {
        isFocusable = true
        isFocusableInTouchMode = true
        keepScreenOn = true
    }

    override fun onCheckIsTextEditor() = true

    override fun onCreateInputConnection(outAttrs: EditorInfo): InputConnection {
        outAttrs.inputType = InputType.TYPE_NULL
        outAttrs.imeOptions = EditorInfo.IME_FLAG_NO_FULLSCREEN or EditorInfo.IME_FLAG_NO_EXTRACT_UI
        return BaseInputConnection(this, false)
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
