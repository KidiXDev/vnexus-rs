package com.kidixdev.vnexusplay.xenon

import java.security.MessageDigest
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec

internal fun sha256(vararg parts: ByteArray): ByteArray =
    MessageDigest.getInstance("SHA-256").run {
        parts.forEach(::update)
        digest()
    }

internal fun hmacSha256(key: ByteArray, data: ByteArray): ByteArray {
    val usable = if (key.isEmpty()) ByteArray(32) else key
    return Mac.getInstance("HmacSHA256").run {
        init(SecretKeySpec(usable, "HmacSHA256"))
        doFinal(data)
    }
}

internal fun hkdfSha256(salt: ByteArray, ikm: ByteArray, info: ByteArray, length: Int): ByteArray {
    val prk = hmacSha256(salt, ikm)
    val output = ByteArray(length)
    var previous = ByteArray(0)
    var offset = 0
    var counter = 1
    while (offset < length) {
        previous = hmacSha256(prk, previous + info + byteArrayOf(counter.toByte()))
        val count = minOf(previous.size, length - offset)
        previous.copyInto(output, offset, 0, count)
        offset += count
        counter++
    }
    return output
}

fun ByteArray.toHex(): String = joinToString("") { "%02x".format(it) }

fun String.hexToBytes(): ByteArray = chunked(2).map { it.toInt(16).toByte() }.toByteArray()

fun fingerprint(der: ByteArray): String = sha256(der).toHex()
