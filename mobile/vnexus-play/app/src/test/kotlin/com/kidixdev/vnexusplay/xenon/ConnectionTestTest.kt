package com.kidixdev.vnexusplay.xenon

import com.kidixdev.vnexusplay.data.StreamPrefs
import com.kidixdev.vnexusplay.data.StreamResolution
import com.kidixdev.vnexusplay.stream.ConnectionResult
import com.kidixdev.vnexusplay.stream.LatencyStats
import com.kidixdev.vnexusplay.stream.ProbeMeter
import com.kidixdev.vnexusplay.stream.ScenarioVerdict
import com.kidixdev.vnexusplay.stream.StabilityGrade
import com.kidixdev.vnexusplay.stream.StreamPreset
import com.kidixdev.vnexusplay.stream.recommend
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ConnectionTestTest {
    @Test
    fun jitterIsTheMeanChangeBetweenRoundTrips() {
        val stats = LatencyStats(capacity = 4)
        assertNull(stats.jitterMs())
        listOf(10.0, 14.0, 12.0, 12.0).forEach(stats::add)
        assertEquals(12.0, stats.rttMs()!!, 1e-9)
        assertEquals(2.0, stats.jitterMs()!!, 1e-9)
        assertEquals(14.0, stats.p95Ms()!!, 1e-9)
        stats.add(100.0)
        assertEquals(4, stats.count)
        assertEquals((2.0 + 0.0 + 88.0) / 3, stats.jitterMs()!!, 1e-9)
    }

    @Test
    fun throughputStartsAtTheFirstChunkAndCapturesWindows() {
        val meter = ProbeMeter(expectedBytes = 4 * 256 * 1024, windows = 4)
        assertNull(meter.goodputMbps(1))
        meter.onData(65_536, 1_000_000_000)
        repeat(10) { meter.onData(125_000, 1_500_000_000) }
        assertEquals(20.0, meter.goodputMbps(1_500_000_000)!!, 1e-9)
        assertTrue(meter.windowMbps(1_500_000_000).isNotEmpty())
    }

    @Test
    fun fastLinksGetFitScreenAt60() {
        assertEquals(StreamPrefs(StreamResolution.FitScreen, 60, 40_000, true), recommend(200.0, 2.0))
        assertEquals(StreamPrefs(StreamResolution.FitScreen, 60, 25_000, true), recommend(50.0, 4.0))
    }

    @Test
    fun jitteryOrMediumLinksDropFrameRateFirst() {
        assertEquals(StreamPrefs(StreamResolution.FitScreen, 30, 25_000, true), recommend(50.0, 25.0))
        assertEquals(StreamPrefs(StreamResolution.FitScreen, 30, 8_000, true), recommend(16.0, 1.0))
    }

    @Test
    fun slowLinksLowerResolutionAndStayUnderHalfTheThroughput() {
        assertEquals(StreamPrefs(StreamResolution.P720, 30, 5_000, true), recommend(10.0, 1.0))
        assertEquals(StreamPrefs(StreamResolution.P540, 30, 3_000, true), recommend(4.0, 1.0))
    }

    @Test
    fun scenarioMatrixGradesFastStableAndSlowUnstableLinks() {
        val strong = ConnectionResult(
            goodputMbps = 95.0,
            rttMs = 3.0,
            jitterMs = 1.0,
            wifi = null,
            p95RttMs = 4.5,
            loadSpikeMs = 1.5,
            windowMbps = listOf(92.0, 96.0, 95.0, 97.0),
        )
        assertEquals(StabilityGrade.Excellent, strong.grade)
        assertEquals(StreamPreset.Ultra, strong.recommendedPreset)
        assertTrue(strong.scenarios.all { it.verdict == ScenarioVerdict.Smooth })

        val congested = ConnectionResult(
            goodputMbps = 14.0,
            rttMs = 18.0,
            jitterMs = 22.0,
            wifi = null,
            p95RttMs = 42.0,
            loadSpikeMs = 28.0,
            windowMbps = listOf(22.0, 15.0, 8.0, 11.0),
        )
        assertEquals(StreamPreset.DataSaver, congested.recommendedPreset)
        assertEquals(
            ScenarioVerdict.Unstable,
            congested.scenarios.first { it.preset == StreamPreset.Ultra }.verdict,
        )
        assertEquals(StreamPreset.Balanced, StreamPreset.matching(StreamPreset.Balanced.prefs))
    }
}
