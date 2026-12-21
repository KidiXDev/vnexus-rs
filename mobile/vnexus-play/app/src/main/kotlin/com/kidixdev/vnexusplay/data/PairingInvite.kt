package com.kidixdev.vnexusplay.data

import java.net.URI
import java.net.URLDecoder

data class PairingInvite(
    val host: String,
    val port: Int,
    val fingerprint: String,
    val pin: String,
    val name: String,
) {
    companion object {
        private val FINGERPRINT = Regex("[0-9a-f]{64}")
        private val PIN = Regex("[0-9]{4,10}")

        fun parse(link: String): PairingInvite? {
            val uri = runCatching { URI(link.trim()) }.getOrNull() ?: return null
            if (!uri.scheme.equals("vnexusplay", ignoreCase = true) || uri.host != "pair") return null
            val params = uri.rawQuery.orEmpty().split('&').mapNotNull { pair ->
                val key = pair.substringBefore('=', "").takeIf { it.isNotEmpty() } ?: return@mapNotNull null
                key to URLDecoder.decode(pair.substringAfter('='), Charsets.UTF_8)
            }.toMap()
            val host = params["h"]?.takeIf { it.isNotBlank() && it.none(Char::isWhitespace) } ?: return null
            val port = params["p"]?.toIntOrNull()?.takeIf { it in 1..65535 } ?: return null
            val fingerprint = params["fp"]?.lowercase()?.takeIf(FINGERPRINT::matches) ?: return null
            val pin = params["pin"]?.takeIf(PIN::matches) ?: return null
            val name = params["n"]?.trim()?.takeIf { it.isNotEmpty() } ?: host
            return PairingInvite(host, port, fingerprint, pin, name)
        }
    }
}
