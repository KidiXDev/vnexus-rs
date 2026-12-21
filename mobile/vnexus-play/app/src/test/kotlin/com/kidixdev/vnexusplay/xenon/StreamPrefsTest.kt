package com.kidixdev.vnexusplay.xenon

import com.kidixdev.vnexusplay.data.StreamPrefs
import com.kidixdev.vnexusplay.data.StreamResolution
import org.junit.Assert.assertEquals
import org.junit.Test
import java.nio.ByteBuffer

class StreamPrefsTest {
    @Test
    fun savesAndLoadsEveryField() {
        val prefs = StreamPrefs(StreamResolution.P720, fps = 30, bitrateKbps = 8_000, adaptive = false)
        assertEquals(prefs, StreamPrefs.decode(prefs.encode()))
    }

    @Test
    fun missingOrDamagedValuesFallBackToDefaults() {
        assertEquals(StreamPrefs(), StreamPrefs.decode(null))
        assertEquals(StreamPrefs(), StreamPrefs.decode("garbage"))
        assertEquals(
            StreamPrefs(StreamResolution.FitScreen, fps = 120, bitrateKbps = 0, adaptive = true),
            StreamPrefs.decode("Unknown,999,abc,maybe"),
        )
    }

    @Test
    fun fitScreenSendsThePhoneSizeAndNativeSendsNoLimit() {
        fun box(prefs: StreamPrefs): Pair<Int, Int> {
            val buffer = ByteBuffer.wrap(prefs.frame(2400, 1080).payload)
            return buffer.short.toInt() to buffer.short.toInt()
        }
        assertEquals(2400 to 1080, box(StreamPrefs()))
        assertEquals(0 to 0, box(StreamPrefs(StreamResolution.Native)))
        assertEquals(1280 to 720, box(StreamPrefs(StreamResolution.P720)))
    }
}
