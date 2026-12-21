package com.kidixdev.vnexusplay.xenon

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import java.io.IOException

class FallbackTest {
    private val unsupported = XenonException.Rejected(RejectReason.UnsupportedVersion, "this engine speaks protocol 2")

    @Test
    fun retriesWithVersion2OnlyAfterAnUnsupportedVersionReject() {
        assertEquals(LEGACY_PROTOCOL_VERSION, XenonClient.fallbackVersion(PROTOCOL_VERSION, unsupported))
        assertNull(XenonClient.fallbackVersion(LEGACY_PROTOCOL_VERSION, unsupported))
        assertNull(XenonClient.fallbackVersion(PROTOCOL_VERSION, XenonException.Rejected(RejectReason.Busy, "busy")))
        assertNull(XenonClient.fallbackVersion(PROTOCOL_VERSION, IOException("reset")))
    }
}
