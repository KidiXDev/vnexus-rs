package com.kidixdev.vnexusplay.stream

import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong

data class StatsSnapshot(
    val width: Int,
    val height: Int,
    val fps: Double,
    val bitrateKbps: Double,
    val rttMs: Double?,
    val jitterMs: Double?,
    val keyframeRequests: Int,
)

/** Counts what the phone receives and decodes, summarized once per [snapshot]. */
class StreamStats {
    private val frames = AtomicInteger()
    private val bytes = AtomicLong()
    private val keyframeRequests = AtomicInteger()
    private var lastAt: Long? = null

    fun onDecoded() {
        frames.incrementAndGet()
    }

    fun onVideoBytes(size: Int) {
        bytes.addAndGet(size.toLong())
    }

    fun onKeyframeRequest() {
        keyframeRequests.incrementAndGet()
    }

    @Synchronized
    fun snapshot(nowMs: Long, width: Int, height: Int, rttMs: Double?, jitterMs: Double?): StatsSnapshot {
        val seconds = lastAt?.let { (nowMs - it) / 1000.0 }?.takeIf { it > 0 }
        lastAt = nowMs
        val decoded = frames.getAndSet(0)
        val received = bytes.getAndSet(0)
        return StatsSnapshot(
            width = width,
            height = height,
            fps = seconds?.let { decoded / it } ?: 0.0,
            bitrateKbps = seconds?.let { received * 8 / 1000.0 / it } ?: 0.0,
            rttMs = rttMs,
            jitterMs = jitterMs,
            keyframeRequests = keyframeRequests.get(),
        )
    }
}
