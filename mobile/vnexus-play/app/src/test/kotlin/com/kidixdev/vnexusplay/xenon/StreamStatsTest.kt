package com.kidixdev.vnexusplay.xenon

import com.kidixdev.vnexusplay.stream.StreamStats
import org.junit.Assert.assertEquals
import org.junit.Test

class StreamStatsTest {
    @Test
    fun ratesCoverTheTimeSinceTheLastSnapshot() {
        val stats = StreamStats()
        stats.snapshot(0, 1280, 720, null, null)
        repeat(60) { stats.onDecoded() }
        stats.onVideoBytes(500_000)
        stats.onVideoBytes(500_000)
        stats.onKeyframeRequest()
        val busy = stats.snapshot(2_000, 1280, 720, 12.5, 1.5)
        assertEquals(30.0, busy.fps, 0.001)
        assertEquals(4_000.0, busy.bitrateKbps, 0.001)
        assertEquals(1, busy.keyframeRequests)
        assertEquals(12.5, busy.rttMs!!, 0.001)

        val still = stats.snapshot(3_000, 1280, 720, 13.0, 0.5)
        assertEquals(0.0, still.fps, 0.001)
        assertEquals(0.0, still.bitrateKbps, 0.001)
        assertEquals(1, still.keyframeRequests)
        assertEquals(13.0, still.rttMs!!, 0.001)
    }
}
