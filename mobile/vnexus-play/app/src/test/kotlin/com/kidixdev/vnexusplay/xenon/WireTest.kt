package com.kidixdev.vnexusplay.xenon

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Test
import java.nio.ByteBuffer

class WireTest {
    @Test
    fun helloCarriesFeaturesOnlyFromVersion3() {
        val v3 = ClientMessages.hello("Pixel", 2400, 1080)
        val v2 = ClientMessages.hello("Pixel", 2400, 1080, version = LEGACY_PROTOCOL_VERSION)
        assertEquals(v2.payload.size + 4, v3.payload.size)
        val buffer = ByteBuffer.wrap(v3.payload)
        assertEquals(3, buffer.short.toInt())
        assertEquals(CLIENT_FEATURES, buffer.getInt(v3.payload.size - 4))
        assertEquals(2, ByteBuffer.wrap(v2.payload).short.toInt())
    }

    @Test
    fun textCarriesUtf8AndStopsAt256Characters() {
        fun decode(frame: Frame): String {
            assertEquals(0x0E, frame.type)
            val buffer = ByteBuffer.wrap(frame.payload)
            val bytes = ByteArray(buffer.short.toInt() and 0xFFFF).also(buffer::get)
            assertEquals(0, buffer.remaining())
            return String(bytes, Charsets.UTF_8)
        }
        assertEquals("名前はユキ😀", decode(ClientMessages.text("名前はユキ😀")))
        val long = decode(ClientMessages.text("😀".repeat(300)))
        assertEquals(MAX_TEXT_CHARS, long.codePointCount(0, long.length))
    }

    @Test
    fun streamSettingsAndProbeMatchTheEngineLayout() {
        val settings = ClientMessages.streamSettings(1280, 720, 30, 8_000, adaptive = true)
        assertEquals(0x0B, settings.type)
        assertArrayEquals(
            byteArrayOf(0x05, 0x00, 0x02, 0xD0.toByte(), 30, 0, 0, 0x1F, 0x40, 1),
            settings.payload,
        )
        val probe = ClientMessages.probe(8 shl 20)
        assertEquals(0x0C, probe.type)
        assertEquals(8 shl 20, ByteBuffer.wrap(probe.payload).int)
    }

    @Test
    fun decodesWelcomeOfBothVersionsAndProbeReplies() {
        fun welcome(version: Int, features: Int?) = ByteBuffer.allocate(2 + 1 + 2 + 2 + if (features != null) 4 else 0).apply {
            putShort(version.toShort())
            put(1)
            putShort(2)
            put("PC".toByteArray())
            features?.let { putInt(it) }
        }.array()
        assertEquals(ServerMessage.Welcome(2, 1, "PC", 0), ServerMessage.decode(0x81, welcome(2, null)))
        assertEquals(ServerMessage.Welcome(3, 1, "PC", FEATURE_PROBE), ServerMessage.decode(0x81, welcome(3, FEATURE_PROBE)))
        assertEquals(ServerMessage.ProbeData(65_536), ServerMessage.decode(0x8C, ByteArray(65_536)))
        val done = ByteBuffer.allocate(12).putInt(-1).putLong(1_500_000).array()
        assertEquals(ServerMessage.ProbeDone(0xFFFFFFFFL, 1_500_000), ServerMessage.decode(0x8D, done))
    }
}
