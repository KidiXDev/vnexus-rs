package com.kidixdev.vnexusplay.xenon

import java.io.BufferedInputStream
import java.io.BufferedOutputStream
import java.io.Closeable
import java.io.DataInputStream
import java.io.IOException
import java.net.InetSocketAddress
import java.net.Socket
import java.security.Principal
import java.security.PrivateKey
import java.security.SecureRandom
import java.security.cert.X509Certificate
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLSocket
import javax.net.ssl.X509KeyManager
import javax.net.ssl.X509TrustManager

private const val TLS_SERVER_NAME = "xenon.local"
private const val CONNECT_TIMEOUT_MS = 5_000
private const val HANDSHAKE_TIMEOUT_MS = 15_000

class ClientIdentity(private val key: PrivateKey, private val certificate: X509Certificate) {
    val fingerprint: String = fingerprint(certificate.encoded)

    internal val keyManager = object : X509KeyManager {
        override fun chooseClientAlias(keyType: Array<out String>?, issuers: Array<out Principal>?, socket: Socket?) = "xenon"
        override fun getCertificateChain(alias: String?) = arrayOf(certificate)
        override fun getPrivateKey(alias: String?) = key
        override fun getClientAliases(keyType: String?, issuers: Array<out Principal>?) = arrayOf("xenon")
        override fun chooseServerAlias(keyType: String?, issuers: Array<out Principal>?, socket: Socket?) = null
        override fun getServerAliases(keyType: String?, issuers: Array<out Principal>?) = null
    }
}

sealed class XenonException(message: String) : IOException(message) {
    class Rejected(val reason: RejectReason, message: String) : XenonException(message)
    class EngineNotAuthenticated : XenonException("The PC could not prove its identity")
    class PairingCancelled : XenonException("Pairing was cancelled")
    class Protocol(message: String) : XenonException(message)
}

data class ConnectRequest(
    val host: String,
    val port: Int,
    val deviceName: String,
    val screenWidth: Int,
    val screenHeight: Int,
    val expectedFingerprint: String? = null,
    val version: Int = PROTOCOL_VERSION,
)

fun interface PairingHandler {
    fun requestPin(digits: Int, secondsLeft: Long): String?
}

private object AcceptAnyEngine : X509TrustManager {
    override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) =
        throw java.security.cert.CertificateException("engines never authenticate clients here")

    override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
        if (chain.isNullOrEmpty()) throw java.security.cert.CertificateException("no engine certificate")
    }

    override fun getAcceptedIssuers() = emptyArray<X509Certificate>()
}

class XenonClient private constructor(
    private val socket: SSLSocket,
    val engineFingerprint: String,
) : Closeable {
    private val input = DataInputStream(BufferedInputStream(socket.inputStream, 256 * 1024))
    private val output = BufferedOutputStream(socket.outputStream)

    var serverName: String = ""
        private set

    var features: Int = 0
        private set

    fun supports(feature: Int) = features and feature != 0

    fun send(frame: Frame) = synchronized(output) { output.writeFrame(frame) }

    fun receive(): ServerMessage = input.readServerMessage()

    fun setReadTimeout(millis: Int) {
        socket.soTimeout = millis
    }

    override fun close() {
        runCatching { send(ClientMessages.bye()) }
        runCatching { socket.close() }
    }

    private fun expectWelcome(message: ServerMessage) = when (message) {
        is ServerMessage.Welcome -> {
            serverName = message.serverName
            features = message.features
        }
        is ServerMessage.Reject -> throw XenonException.Rejected(message.reason, message.message)
        else -> throw XenonException.Protocol("Unexpected reply from the PC")
    }

    private fun pair(required: ServerMessage.PairRequired, identity: ClientIdentity, handler: PairingHandler) {
        val pin = handler.requestPin(required.digits, required.secondsLeft) ?: throw XenonException.PairingCancelled()
        val pairing = ClientPairing(pin)
        send(ClientMessages.pairRequest(pairing.message))
        val challenge = when (val reply = receive()) {
            is ServerMessage.PairChallenge -> reply.message
            is ServerMessage.Reject -> throw XenonException.Rejected(reply.reason, reply.message)
            else -> throw XenonException.Protocol("Unexpected reply while pairing")
        }
        val keys = pairing.finish(challenge, engineFingerprint, identity.fingerprint)
            ?: throw XenonException.EngineNotAuthenticated()
        send(ClientMessages.pairConfirm(keys.clientMac))
        when (val reply = receive()) {
            is ServerMessage.PairConfirm -> if (!keys.verifyServer(reply.mac)) throw XenonException.EngineNotAuthenticated()
            is ServerMessage.Reject -> throw XenonException.Rejected(reply.reason, reply.message)
            else -> throw XenonException.Protocol("Unexpected reply while pairing")
        }
    }

    companion object {
        /** The version to retry with after [error], or null when retrying won't help. */
        fun fallbackVersion(version: Int, error: Throwable): Int? =
            LEGACY_PROTOCOL_VERSION.takeIf {
                version > LEGACY_PROTOCOL_VERSION &&
                    error is XenonException.Rejected && error.reason == RejectReason.UnsupportedVersion
            }

        internal fun verifyExpectedEngine(expected: String?, actual: String) {
            if (expected != null && !expected.equals(actual, ignoreCase = true)) {
                throw XenonException.EngineNotAuthenticated()
            }
        }

        fun connect(
            request: ConnectRequest,
            identity: ClientIdentity,
            trustedEngines: Set<String>,
            handler: PairingHandler,
        ): XenonClient {
            val context = SSLContext.getInstance("TLSv1.3").apply {
                init(arrayOf(identity.keyManager), arrayOf(AcceptAnyEngine), SecureRandom())
            }
            val plain = Socket().apply {
                tcpNoDelay = true
                connect(InetSocketAddress(request.host, request.port), CONNECT_TIMEOUT_MS)
                soTimeout = HANDSHAKE_TIMEOUT_MS
            }
            val socket = (context.socketFactory.createSocket(plain, TLS_SERVER_NAME, request.port, true) as SSLSocket).apply {
                enabledProtocols = arrayOf("TLSv1.3")
                useClientMode = true
            }
            try {
                socket.startHandshake()
                val certificate = socket.session.peerCertificates.firstOrNull()
                    ?: throw XenonException.EngineNotAuthenticated()
                val engineFingerprint = fingerprint(certificate.encoded)
                verifyExpectedEngine(request.expectedFingerprint, engineFingerprint)
                val client = XenonClient(socket, engineFingerprint)
                client.send(ClientMessages.hello(request.deviceName, request.screenWidth, request.screenHeight, request.version))
                when (val reply = client.receive()) {
                    is ServerMessage.PairRequired -> {
                        client.pair(reply, identity, handler)
                        client.expectWelcome(client.receive())
                    }
                    is ServerMessage.Welcome -> {
                        val trusted = trustedEngines + listOfNotNull(request.expectedFingerprint)
                        if (client.engineFingerprint !in trusted) throw XenonException.EngineNotAuthenticated()
                        client.expectWelcome(reply)
                    }
                    else -> client.expectWelcome(reply)
                }
                return client
            } catch (error: Throwable) {
                runCatching { socket.close() }
                throw error
            }
        }
    }
}
