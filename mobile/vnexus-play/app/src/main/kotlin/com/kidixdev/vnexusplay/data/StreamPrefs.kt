package com.kidixdev.vnexusplay.data

import android.content.Context
import androidx.core.content.edit
import com.kidixdev.vnexusplay.stream.GamepadPrefs
import com.kidixdev.vnexusplay.xenon.ClientMessages
import com.kidixdev.vnexusplay.xenon.Frame

enum class StreamResolution(val label: String, private val maxWidth: Int, private val maxHeight: Int) {
    FitScreen("Fit Screen", -1, -1),
    Native("Native", 0, 0),
    P1080("1080p", 1920, 1080),
    P720("720p", 1280, 720),
    P540("540p", 960, 540);

    fun box(screenWidth: Int, screenHeight: Int): Pair<Int, Int> =
        if (this == FitScreen) screenWidth to screenHeight else maxWidth to maxHeight
}

/** Zero fps or bitrate means the PC's own setting. */
data class StreamPrefs(
    val resolution: StreamResolution = StreamResolution.FitScreen,
    val fps: Int = 0,
    val bitrateKbps: Int = 0,
    val adaptive: Boolean = true,
) {
    fun encode() = "${resolution.name},$fps,$bitrateKbps,$adaptive"

    fun frame(screenWidth: Int, screenHeight: Int): Frame {
        val (width, height) = resolution.box(screenWidth, screenHeight)
        return ClientMessages.streamSettings(width, height, fps, bitrateKbps, adaptive)
    }

    companion object {
        fun decode(text: String?): StreamPrefs {
            val parts = text?.split(',') ?: return StreamPrefs()
            if (parts.size != 4) return StreamPrefs()
            return StreamPrefs(
                resolution = StreamResolution.entries.firstOrNull { it.name == parts[0] } ?: StreamResolution.FitScreen,
                fps = parts[1].toIntOrNull()?.coerceIn(0, 120) ?: 0,
                bitrateKbps = parts[2].toIntOrNull()?.coerceIn(0, 100_000) ?: 0,
                adaptive = parts[3].toBooleanStrictOrNull() ?: true,
            )
        }
    }
}

class StreamPrefsStore(context: Context) {
    private val prefs = context.getSharedPreferences("stream_prefs", Context.MODE_PRIVATE)

    fun get(fingerprint: String): StreamPrefs = StreamPrefs.decode(prefs.getString(fingerprint, null))

    fun set(fingerprint: String, value: StreamPrefs) = prefs.edit { putString(fingerprint, value.encode()) }

    fun forget(fingerprint: String) = prefs.edit { remove(fingerprint) }

    private val ui = context.getSharedPreferences("stream_ui", Context.MODE_PRIVATE)

    var showStats: Boolean
        get() = ui.getBoolean("stats", false)
        set(value) = ui.edit { putBoolean("stats", value) }

    var gamepad: GamepadPrefs
        get() = GamepadPrefs.decode(ui.getString("gamepad", null))
        set(value) = ui.edit { putString("gamepad", value.encode()) }
}
