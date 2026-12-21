package com.kidixdev.vnexusplay.stream

import com.kidixdev.vnexusplay.data.StreamPrefs
import com.kidixdev.vnexusplay.data.StreamResolution
import kotlin.math.abs
import kotlin.math.roundToInt

const val PROBE_BYTES = 6 * 1024 * 1024

class LatencyStats(private val capacity: Int = 20) {
    private val samples = ArrayDeque<Double>()

    val count: Int get() = synchronized(samples) { samples.size }

    fun add(rttMs: Double) = synchronized(samples) {
        samples.addLast(rttMs)
        while (samples.size > capacity) samples.removeFirst()
    }

    fun rttMs(): Double? = synchronized(samples) { samples.takeIf { it.isNotEmpty() }?.average() }

    /** Mean difference between consecutive round trips. */
    fun jitterMs(): Double? = synchronized(samples) {
        samples.zipWithNext { a, b -> abs(b - a) }.takeIf { it.isNotEmpty() }?.average()
    }
}

/** Throughput from the first probe chunk to `ProbeDone`; the first chunk only starts the clock. */
class ProbeMeter {
    private var startNanos = 0L
    private var bytes = 0L

    fun onData(size: Int, nowNanos: Long) {
        if (startNanos == 0L) startNanos = nowNanos else bytes += size
    }

    fun goodputMbps(nowNanos: Long): Double? {
        val seconds = (nowNanos - startNanos) / 1e9
        return if (startNanos == 0L || bytes == 0L || seconds <= 0.0) null else bytes * 8 / 1e6 / seconds
    }
}

data class WifiLink(val linkMbps: Int, val band: String)

data class ConnectionResult(
    val goodputMbps: Double,
    val rttMs: Double,
    val jitterMs: Double,
    val wifi: WifiLink?,
) {
    val recommendation: StreamPrefs get() = recommend(goodputMbps, jitterMs)
}

/** Visual novels are mostly still text, so frame rate goes before resolution. */
fun recommend(goodputMbps: Double, jitterMs: Double): StreamPrefs {
    val bitrateMbps = (goodputMbps * 0.5).coerceIn(3.0, 40.0)
    val kbps = bitrateMbps.roundToInt() * 1000
    val fps = if (bitrateMbps >= 10 && jitterMs < 10) 60 else 30
    val resolution = when {
        bitrateMbps < 4 -> StreamResolution.P540
        bitrateMbps < 6 -> StreamResolution.P720
        else -> StreamResolution.FitScreen
    }
    return StreamPrefs(resolution, fps, kbps, adaptive = true)
}
