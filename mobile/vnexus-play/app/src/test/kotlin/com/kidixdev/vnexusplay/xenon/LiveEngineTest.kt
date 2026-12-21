package com.kidixdev.vnexusplay.xenon

import com.kidixdev.vnexusplay.data.PairingInvite
import com.kidixdev.vnexusplay.data.StreamPrefs
import com.kidixdev.vnexusplay.data.StreamResolution
import com.kidixdev.vnexusplay.stream.PROBE_BYTES
import com.kidixdev.vnexusplay.stream.ProbeMeter
import com.kidixdev.vnexusplay.stream.recommend
import com.kidixdev.vnexusplay.stream.AppCallException
import com.kidixdev.vnexusplay.stream.AppClient
import kotlinx.coroutines.runBlocking
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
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

    @Test
    fun pairsFromQrInvite() {
        val link = System.getenv("XENON_INVITE")
        assumeTrue("set XENON_INVITE to a vnexusplay://pair link from a live xenon-host", link != null)
        val invite = checkNotNull(PairingInvite.parse(link))
        val identity = testIdentity()
        val request = ConnectRequest(invite.host, invite.port, "VNexus Play test", 2400, 1080)
        val handler = PairingHandler { _, _ -> invite.pin }

        assertThrows(XenonException.EngineNotAuthenticated::class.java) {
            XenonClient.connect(request.copy(expectedFingerprint = "00".repeat(32)), identity, emptySet(), handler)
        }

        val pinned = request.copy(expectedFingerprint = invite.fingerprint)
        val connected = runCatching { XenonClient.connect(pinned, identity, emptySet(), handler) }.recoverCatching { error ->
            val legacy = XenonClient.fallbackVersion(PROTOCOL_VERSION, error) ?: throw error
            println("engine speaks protocol $legacy")
            XenonClient.connect(pinned.copy(version = legacy), identity, emptySet(), handler)
        }
        connected.getOrThrow().use { client ->
            assertEquals(invite.fingerprint, client.engineFingerprint)
            client.send(ClientMessages.requestKeyframe())
            assertTrue(firstKeyframe(client))
            if (client.features == 0) return
            assertEquals(CLIENT_FEATURES, client.features)

            client.send(StreamPrefs(StreamResolution.P720, fps = 30, bitrateKbps = 4_000).frame(2400, 1080))
            client.send(ClientMessages.requestKeyframe())
            assertEquals(ServerMessage.VideoFormat(1280, 720, 30), awaitFormat(client) { it.width == 1280 })

            val meter = ProbeMeter()
            client.send(ClientMessages.probe(PROBE_BYTES))
            val done = probeDone(client, meter)
            assertEquals(PROBE_BYTES.toLong(), done.bytesSent)
            val goodput = checkNotNull(meter.goodputMbps(System.nanoTime()))
            println("probe ${done.bytesSent} bytes, ${"%.0f".format(goodput)} Mbps, recommend ${recommend(goodput, 1.0)}")
            client.send(ClientMessages.requestKeyframe())
            assertTrue("video resumes after the probe", firstKeyframe(client, requireFormat = false))
        }
    }

    @Test
    fun companionOverAppChannel() {
        val link = System.getenv("XENON_COMPANION")
        assumeTrue("set XENON_COMPANION to a pairing link from a listening xenon-host", link != null)
        val invite = checkNotNull(PairingInvite.parse(link))
        val request = ConnectRequest(invite.host, invite.port, "VNexus Play test", 2400, 1080, expectedFingerprint = invite.fingerprint)
        XenonClient.connect(request, testIdentity(), emptySet(), PairingHandler { _, _ -> invite.pin }).use { client ->
            assertTrue(client.supports(FEATURE_APP_CHANNEL))
            client.setReadTimeout(30_000)
            val app = AppClient { frame -> synchronized(client) { client.send(frame) } }
            val active = LinkedBlockingQueue<Boolean>()
            val keyframes = LinkedBlockingQueue<Int>()
            val reader = Thread {
                runCatching {
                    while (true) {
                        when (val message = client.receive()) {
                            is ServerMessage.AppReply -> app.onReply(message.id, message.more, message.chunk)
                            is ServerMessage.AppEvent -> app.onEvent(message.body)
                            is ServerMessage.StreamActive -> active.put(message.active)
                            is ServerMessage.VideoFrame -> if (message.keyframe) keyframes.put(message.data.size)
                            else -> Unit
                        }
                    }
                }
            }.apply { isDaemon = true; start() }
            runBlocking {
                assertEquals(0, app.call("session.current")!!.getJSONArray("running").length())
                app.call("test.attach")
                assertEquals(true, active.poll(10, TimeUnit.SECONDS))
                client.send(ClientMessages.requestKeyframe())
                val keyframe = keyframes.poll(10, TimeUnit.SECONDS)
                println("keyframe after attach: $keyframe bytes")
                assertTrue(keyframe != null)
                val big = app.call("test.big")!!.getString("text")
                assertEquals(300_000, big.length)
                app.call("test.detach")
                assertEquals(false, active.poll(10, TimeUnit.SECONDS))
                assertEquals(0, app.call("session.current")!!.getJSONArray("running").length())
                val refused = runCatching { app.call("nope") }.exceptionOrNull() as AppCallException
                assertEquals("unsupported", refused.code)
            }
            reader.interrupt()
        }
    }

    private fun awaitFormat(client: XenonClient, matches: (ServerMessage.VideoFormat) -> Boolean): ServerMessage.VideoFormat {
        client.setReadTimeout(10_000)
        repeat(400) { (client.receive() as? ServerMessage.VideoFormat)?.takeIf(matches)?.let { return it } }
        error("no matching video format")
    }

    private fun probeDone(client: XenonClient, meter: ProbeMeter): ServerMessage.ProbeDone {
        client.setReadTimeout(10_000)
        while (true) {
            when (val message = client.receive()) {
                is ServerMessage.ProbeData -> meter.onData(message.size, System.nanoTime())
                is ServerMessage.ProbeDone -> return message
                else -> Unit
            }
        }
    }

    private fun firstKeyframe(client: XenonClient, requireFormat: Boolean = true): Boolean {
        client.setReadTimeout(10_000)
        var format: ServerMessage.VideoFormat? = null
        repeat(400) {
            when (val message = client.receive()) {
                is ServerMessage.VideoFormat -> format = message
                is ServerMessage.VideoFrame -> if (message.keyframe) {
                    println("format=$format keyframe=${message.data.size} bytes")
                    return (format != null || !requireFormat) && message.data.take(4) == listOf<Byte>(0, 0, 0, 1)
                }
                else -> Unit
            }
        }
        return false
    }
}
