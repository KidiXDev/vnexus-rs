package com.kidixdev.vnexusplay.data

import com.kidixdev.vnexusplay.xenon.DEFAULT_PORT

data class EngineAddress(val host: String, val port: Int)

fun parseEngineAddress(text: String): EngineAddress? {
    val value = text.trim()
    if (value.isEmpty() || value.any { it.isWhitespace() }) return null
    val colon = value.lastIndexOf(':')
    if (colon < 0) return EngineAddress(value, DEFAULT_PORT)
    val port = value.substring(colon + 1).toIntOrNull()?.takeIf { it in 1..65535 } ?: return null
    val host = value.substring(0, colon).takeIf { it.isNotEmpty() && ':' !in it } ?: return null
    return EngineAddress(host, port)
}
