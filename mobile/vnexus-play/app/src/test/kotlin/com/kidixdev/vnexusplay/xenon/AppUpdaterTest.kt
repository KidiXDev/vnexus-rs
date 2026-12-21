package com.kidixdev.vnexusplay.xenon

import com.kidixdev.vnexusplay.data.isNewerVersion
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class AppUpdaterTest {
    @Test
    fun comparesReleaseVersions() {
        assertTrue(isNewerVersion("0.2.0", "0.1.9"))
        assertTrue(isNewerVersion("1.0.0", "1.0.0-beta.1"))
        assertTrue(isNewerVersion("0.10.0", "0.9.10"))
        assertFalse(isNewerVersion("1.0.0", "1.0.0"))
        assertFalse(isNewerVersion("1.0.0-beta.1", "1.0.0"))
        assertFalse(isNewerVersion("0.9.10", "0.10.0"))
        assertFalse(isNewerVersion("nightly", "0.1.0"))
        assertFalse(isNewerVersion("1.3.0", ""))
    }
}
