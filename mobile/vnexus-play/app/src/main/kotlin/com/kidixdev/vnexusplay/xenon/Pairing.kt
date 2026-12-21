package com.kidixdev.vnexusplay.xenon

import java.math.BigInteger
import java.nio.ByteBuffer
import java.security.MessageDigest
import java.security.SecureRandom

private val CLIENT_ID = "xenon-client".toByteArray()
private val SERVER_ID = "xenon-server".toByteArray()
private const val SIDE_A: Byte = 0x41
private const val SIDE_B: Byte = 0x42

private val M = requireNotNull(Ed25519.decompress("15cfd18e385952982b6a8f8c7854963b58e34388c8e6dae891db756481a02312".hexToBytes()))
private val N = requireNotNull(Ed25519.decompress("f04f2e7eb734b2a8f8b472eaf9c3c632576ac64aea650b496a8a20ff00e583c3".hexToBytes()))

class Spake2A(private val password: ByteArray, seed: ByteArray = randomSeed()) {
    private val passwordScalar = BigInteger(1, hkdfSha256(ByteArray(0), password, "SPAKE2 pw".toByteArray(), 48)).mod(Ed25519.L)
    private val secret = BigInteger(1, seed.reversedArray()).mod(Ed25519.L)
    private val element = Ed25519.compress(
        Ed25519.add(Ed25519.multiply(Ed25519.BASE, secret), Ed25519.multiply(M, passwordScalar)),
    )

    val message: ByteArray = byteArrayOf(SIDE_A) + element

    fun finish(reply: ByteArray): ByteArray? {
        if (reply.size != 33 || reply[0] != SIDE_B) return null
        val peer = reply.copyOfRange(1, 33)
        val peerPoint = Ed25519.decompress(peer) ?: return null
        val unblinded = Ed25519.add(peerPoint, Ed25519.multiply(N, Ed25519.L.subtract(passwordScalar).mod(Ed25519.L)))
        val key = Ed25519.compress(Ed25519.multiply(unblinded, secret))
        return sha256(sha256(password), sha256(CLIENT_ID), sha256(SERVER_ID), element, peer, key)
    }
}

class ConfirmKeys(private val client: ByteArray, private val server: ByteArray) {
    val clientMac: ByteArray get() = hmacSha256(client, "client confirms".toByteArray())

    fun verifyServer(mac: ByteArray) =
        MessageDigest.isEqual(hmacSha256(server, "server confirms".toByteArray()), mac)

    companion object {
        fun derive(shared: ByteArray, messageA: ByteArray, messageB: ByteArray, serverFingerprint: String, clientFingerprint: String): ConfirmKeys {
            val parts = listOf(messageA, messageB, serverFingerprint.toByteArray(), clientFingerprint.toByteArray())
            val transcript = sha256(
                "xenon-pair-v1".toByteArray(),
                *parts.flatMap { listOf(ByteBuffer.allocate(4).putInt(it.size).array(), it) }.toTypedArray(),
            )
            val okm = hkdfSha256(transcript, shared, "xenon confirm keys".toByteArray(), 64)
            return ConfirmKeys(okm.copyOfRange(0, 32), okm.copyOfRange(32, 64))
        }
    }
}

class ClientPairing(pin: String, seed: ByteArray = randomSeed()) {
    private val spake = Spake2A(pin.trim().toByteArray(), seed)
    val message: ByteArray get() = spake.message

    fun finish(reply: ByteArray, serverFingerprint: String, clientFingerprint: String): ConfirmKeys? {
        val shared = spake.finish(reply) ?: return null
        return ConfirmKeys.derive(shared, message, reply, serverFingerprint, clientFingerprint)
    }
}

private fun randomSeed() = ByteArray(64).also { SecureRandom().nextBytes(it) }
