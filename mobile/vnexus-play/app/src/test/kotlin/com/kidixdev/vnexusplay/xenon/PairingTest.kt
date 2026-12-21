package com.kidixdev.vnexusplay.xenon

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class PairingTest {
    private val seed = "d9f81736557493b2d1f00f2e4d6c8baac9e80726456483a2c1e0ff1e3d5c7b9ab9d8f71635547392b1d0ef0e2d4c6b8aa9c8e70625446382a1c0dffe1d3c5b7a".hexToBytes()
    private val serverMessage = "427ed3ab5c00c24bf614d9745a6c18bd8ade43995e40d4cc11023ad61448df1269".hexToBytes()

    @Test
    fun matchesRustSpake2() {
        val spake = Spake2A("482913".toByteArray(), seed)
        assertEquals("418b58dcf7b00d8f4b93367390009e6622fa83ad65f449b92e1084124d1cebad0b", spake.message.toHex())
        assertEquals("d3dc5201869b3040f2da09a593a7cadda0398a78ffc8213b7e9f58eed821f20d", spake.finish(serverMessage)?.toHex())
    }

    @Test
    fun matchesRustConfirmationMacs() {
        val keys = ClientPairing("482913", seed).finish(serverMessage, "server-fp", "client-fp")!!
        assertEquals("ead36394cf9a8d078f42b29bc6b5927b0393deeaa1bed1aa3e25fa087bffa8d8", keys.clientMac.toHex())
        assertTrue(keys.verifyServer("ad43375569f6f39c42ea6cf0a8032d915e798ee4715cf450e743b1209f7a6e6f".hexToBytes()))
    }

    @Test
    fun wrongPinOrEngineDoesNotConfirm() {
        val serverMac = "ad43375569f6f39c42ea6cf0a8032d915e798ee4715cf450e743b1209f7a6e6f".hexToBytes()
        assertFalse(ClientPairing("482914", seed).finish(serverMessage, "server-fp", "client-fp")!!.verifyServer(serverMac))
        assertFalse(ClientPairing("482913", seed).finish(serverMessage, "attacker-fp", "client-fp")!!.verifyServer(serverMac))
        assertNull(Spake2A("482913".toByteArray(), seed).finish(byteArrayOf(0x41) + serverMessage.copyOfRange(1, 33)))
    }
}
