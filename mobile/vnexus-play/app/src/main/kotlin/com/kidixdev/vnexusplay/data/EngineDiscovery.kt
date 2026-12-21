package com.kidixdev.vnexusplay.data

import android.content.Context
import android.net.ConnectivityManager
import com.kidixdev.vnexusplay.xenon.DEFAULT_PORT
import com.kidixdev.vnexusplay.xenon.PROTOCOL_VERSION
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import org.json.JSONObject
import java.net.DatagramPacket
import java.net.DatagramSocket
import java.net.Inet4Address
import java.net.InetAddress
import java.net.SocketTimeoutException

data class DiscoveredEngine(
    val id: String,
    val name: String,
    val host: String,
    val port: Int,
    val busy: Boolean,
)

class EngineDiscovery(private val context: Context) {
    suspend fun scan(durationMs: Long = 1_200): List<DiscoveredEngine> = withContext(Dispatchers.IO) {
        DatagramSocket().use { socket ->
            socket.broadcast = true
            socket.soTimeout = 250
            targets().forEach { target ->
                runCatching { socket.send(DatagramPacket(PROBE, PROBE.size, target, DISCOVERY_PORT)) }
            }
            val found = linkedMapOf<String, DiscoveredEngine>()
            val buffer = ByteArray(1024)
            val deadline = System.currentTimeMillis() + durationMs
            while (System.currentTimeMillis() < deadline) {
                ensureActive()
                val packet = DatagramPacket(buffer, buffer.size)
                try {
                    socket.receive(packet)
                } catch (_: SocketTimeoutException) {
                    continue
                }
                parse(String(packet.data, 0, packet.length), packet.address)?.let { found[it.id] = it }
            }
            found.values.toList()
        }
    }

    private fun targets(): List<InetAddress> {
        val connectivity = context.getSystemService(ConnectivityManager::class.java)
        val subnets = connectivity.getLinkProperties(connectivity.activeNetwork)?.linkAddresses.orEmpty()
            .mapNotNull { link ->
                val address = link.address as? Inet4Address ?: return@mapNotNull null
                val mask = if (link.prefixLength == 0) 0 else -1 shl (32 - link.prefixLength)
                val broadcast = address.address.fold(0) { acc, byte -> (acc shl 8) or (byte.toInt() and 0xFF) } or mask.inv()
                InetAddress.getByAddress(ByteArray(4) { (broadcast shr (24 - 8 * it)).toByte() })
            }
        return (subnets + InetAddress.getByName("255.255.255.255")).distinct()
    }

    private fun parse(text: String, from: InetAddress): DiscoveredEngine? = runCatching {
        val json = JSONObject(text)
        if (json.optString("service") != "xenon" || json.optInt("version") != PROTOCOL_VERSION) return null
        DiscoveredEngine(
            id = json.getString("id"),
            name = json.getString("name"),
            host = from.hostAddress ?: return null,
            port = json.getInt("port"),
            busy = json.optBoolean("busy"),
        )
    }.getOrNull()

    private companion object {
        val PROBE = "XENON-DISCOVER".toByteArray()
        const val DISCOVERY_PORT = DEFAULT_PORT + 1
    }
}
