package com.kidixdev.vnexusplay.xenon

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import java.io.File
import java.security.KeyStore
import java.security.PrivateKey
import java.security.cert.X509Certificate

class LiveEngineTest {
    private fun testIdentity(): ClientIdentity {
        val store = File.createTempFile("xenon-client", ".p12").apply { delete() }
        val keytool = File(System.getProperty("java.home"), "bin/keytool").path
        val process = ProcessBuilder(
            keytool, "-genkeypair", "-alias", "xenon", "-keyalg", "EC", "-groupname", "secp256r1",
            "-dname", "CN=VNexus Play Test", "-validity", "365", "-storetype", "PKCS12",
            "-keystore", store.path, "-storepass", "changeit",
        ).redirectErrorStream(true).start()
        assertEquals(0, process.waitFor())
        val keys = KeyStore.getInstance("PKCS12").apply { store.inputStream().use { load(it, "changeit".toCharArray()) } }
        return ClientIdentity(
            keys.getKey("xenon", "changeit".toCharArray()) as PrivateKey,
            keys.getCertificate("xenon") as X509Certificate,
        )
    }

    @Test
    fun pairsAndStreamsFromRealEngine() {
        val pin = System.getenv("XENON_PIN")
        assumeTrue("set XENON_PIN to run against a live xenon-host", pin != null)
        val request = ConnectRequest(
            host = System.getenv("XENON_HOST") ?: "127.0.0.1",
            port = System.getenv("XENON_PORT")?.toInt() ?: DEFAULT_PORT,
            deviceName = "VNexus Play test",
            screenWidth = 2400,
            screenHeight = 1080,
        )
        val identity = testIdentity()
        val trusted = mutableSetOf<String>()
        val handler = PairingHandler { digits, _ -> pin.also { assertEquals(6, digits) } }

        XenonClient.connect(request, identity, trusted, handler).use { client ->
            trusted += client.engineFingerprint
            client.send(ClientMessages.requestKeyframe())
            assertTrue(firstKeyframe(client))
        }

        XenonClient.connect(request, identity, trusted, handler).use { client ->
            client.send(ClientMessages.ping(42))
            client.send(ClientMessages.requestKeyframe())
            assertTrue(firstKeyframe(client))
        }
    }

    private fun firstKeyframe(client: XenonClient): Boolean {
        client.setReadTimeout(10_000)
        var format: ServerMessage.VideoFormat? = null
        repeat(400) {
            when (val message = client.receive()) {
                is ServerMessage.VideoFormat -> format = message
                is ServerMessage.VideoFrame -> if (message.keyframe) {
                    println("format=$format keyframe=${message.data.size} bytes")
                    return format != null && message.data.take(4) == listOf<Byte>(0, 0, 0, 1)
                }
                else -> Unit
            }
        }
        return false
    }
}
