package com.kidixdev.vnexusplay.xenon

import com.kidixdev.vnexusplay.data.EngineAddress
import com.kidixdev.vnexusplay.data.parseEngineAddress
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class EngineAddressTest {
    @Test
    fun parsesHostAndOptionalPort() {
        assertEquals(EngineAddress("192.168.1.5", DEFAULT_PORT), parseEngineAddress(" 192.168.1.5 "))
        assertEquals(EngineAddress("my-pc.local", 48110), parseEngineAddress("my-pc.local:48110"))
        listOf("", "pc:0", "pc:70000", ":48010", "a b", "fe80::1:48010").forEach { assertNull(it, parseEngineAddress(it)) }
    }
}
