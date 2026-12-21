package com.kidixdev.vnexusplay.stream

import com.kidixdev.vnexusplay.data.StreamPrefs
import com.kidixdev.vnexusplay.data.StreamResolution
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.roundToInt

const val PROBE_BYTES = 12 * 1024 * 1024
const val PROBE_COOLDOWN_MS = 10_500L

enum class StreamPreset(
    val label: String,
    val subtitle: String,
    val prefs: StreamPrefs,
    val targetMbps: Double,
    val minSmoothMbps: Double,
    val minPlayableMbps: Double,
    val maxSmoothJitterMs: Double,
    val minSmoothStability: Int,
) {
    DataSaver(
        label = "Data Saver",
        subtitle = "720p · 30 fps · 5 Mbps",
        prefs = StreamPrefs(StreamResolution.P720, 30, 5_000, adaptive = true),
        targetMbps = 5.0,
        minSmoothMbps = 8.0,
        minPlayableMbps = 5.0,
        maxSmoothJitterMs = 35.0,
        minSmoothStability = 45,
    ),
    Balanced(
        label = "Balanced",
        subtitle = "Fit · 30 fps · 12 Mbps",
        prefs = StreamPrefs(StreamResolution.FitScreen, 30, 12_000, adaptive = true),
        targetMbps = 12.0,
        minSmoothMbps = 18.0,
        minPlayableMbps = 12.0,
        maxSmoothJitterMs = 20.0,
        minSmoothStability = 60,
    ),
    HighQuality(
        label = "High",
        subtitle = "Fit · 60 fps · 20 Mbps",
        prefs = StreamPrefs(StreamResolution.FitScreen, 60, 20_000, adaptive = true),
        targetMbps = 20.0,
        minSmoothMbps = 32.0,
        minPlayableMbps = 22.0,
        maxSmoothJitterMs = 10.0,
        minSmoothStability = 72,
    ),
    Ultra(
        label = "Ultra",
        subtitle = "Fit · 60 fps · 35 Mbps",
        prefs = StreamPrefs(StreamResolution.FitScreen, 60, 35_000, adaptive = true),
        targetMbps = 35.0,
        minSmoothMbps = 55.0,
        minPlayableMbps = 38.0,
        maxSmoothJitterMs = 6.0,
        minSmoothStability = 82,
    );

    companion object {
        fun matching(prefs: StreamPrefs): StreamPreset? = entries.firstOrNull { it.prefs == prefs }
    }
}

enum class StabilityGrade(val label: String) {
    Excellent("Excellent"),
    Good("Good"),
    Fair("Fair"),
    Unstable("Unstable"),
}

enum class ScenarioVerdict(val label: String) {
    Smooth("Smooth"),
    Playable("Playable"),
    Unstable("Unstable"),
}

data class ScenarioAssessment(
    val preset: StreamPreset,
    val verdict: ScenarioVerdict,
    val note: String,
)

enum class ConnectionTestPhase(val label: String) {
    Connecting("Connecting to PC..."),
    Latency("Measuring latency & jitter..."),
    Throughput("Stress testing throughput & load..."),
    Stability("Analyzing stability across speeds..."),
}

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

    fun minMs(): Double? = synchronized(samples) { samples.minOrNull() }

    fun p95Ms(): Double? = synchronized(samples) {
        if (samples.isEmpty()) return null
        val sorted = samples.sorted()
        val index = (ceil(sorted.size * 0.95).toInt() - 1).coerceIn(0, sorted.lastIndex)
        sorted[index]
    }
}

/**
 * Throughput meter from the first probe chunk to `ProbeDone` (the first chunk only starts the clock).
 * Also captures multi-segment windowed speeds across the transfer to measure sustained stability.
 */
class ProbeMeter(private val expectedBytes: Int = PROBE_BYTES, private val windows: Int = 4) {
    private var startNanos = 0L
    private var bytes = 0L
    private var windowStartNanos = 0L
    private var windowBytes = 0L
    private val segmentSamples = mutableListOf<Double>()
    private val segmentTargetBytes = (expectedBytes / windows.coerceAtLeast(1)).coerceAtLeast(256 * 1024).toLong()

    val receivedBytes: Long get() = bytes

    fun progress(): Float = if (expectedBytes <= 0) 0f else (bytes.toFloat() / expectedBytes).coerceIn(0f, 1f)

    fun onData(size: Int, nowNanos: Long) {
        if (startNanos == 0L) {
            startNanos = nowNanos
            windowStartNanos = nowNanos
            return
        }
        bytes += size
        windowBytes += size
        if (windowBytes >= segmentTargetBytes && segmentSamples.size < windows) {
            recordWindow(nowNanos)
        }
    }

    fun goodputMbps(nowNanos: Long): Double? {
        val seconds = (nowNanos - startNanos) / 1e9
        return if (startNanos == 0L || bytes == 0L || seconds <= 0.0) null else bytes * 8 / 1e6 / seconds
    }

    fun windowMbps(nowNanos: Long): List<Double> {
        if (windowBytes > 0L && segmentSamples.size < windows) {
            recordWindow(nowNanos)
        }
        if (segmentSamples.isNotEmpty()) return segmentSamples.toList()
        return listOfNotNull(goodputMbps(nowNanos))
    }

    private fun recordWindow(nowNanos: Long) {
        val seconds = (nowNanos - windowStartNanos) / 1e9
        if (seconds > 0.0 && windowBytes > 0L) {
            segmentSamples += windowBytes * 8 / 1e6 / seconds
        }
        windowStartNanos = nowNanos
        windowBytes = 0L
    }
}

data class WifiLink(val linkMbps: Int, val band: String)

data class ConnectionResult(
    val goodputMbps: Double,
    val rttMs: Double,
    val jitterMs: Double,
    val wifi: WifiLink?,
    val p95RttMs: Double = rttMs,
    val loadSpikeMs: Double = 0.0,
    val windowMbps: List<Double> = listOf(goodputMbps),
) {
    val consistencyPercent: Int get() = throughputConsistency(windowMbps)
    val stabilityScore: Int get() = computeStabilityScore(goodputMbps, jitterMs, loadSpikeMs, consistencyPercent)
    val grade: StabilityGrade get() = gradeFor(stabilityScore)
    val scenarios: List<ScenarioAssessment>
        get() = evaluateScenarios(goodputMbps, windowMbps.minOrNull() ?: goodputMbps, jitterMs, loadSpikeMs, stabilityScore)
    val recommendedPreset: StreamPreset get() = pickRecommendedPreset(scenarios)
    val recommendation: StreamPrefs get() = recommend(goodputMbps, jitterMs)
}

fun throughputConsistency(windows: List<Double>): Int {
    if (windows.size < 2) return 100
    val min = windows.min()
    val max = windows.max()
    if (max <= 0.0) return 0
    return ((min / max) * 100.0).roundToInt().coerceIn(0, 100)
}

fun computeStabilityScore(
    goodputMbps: Double,
    jitterMs: Double,
    loadSpikeMs: Double,
    consistencyPercent: Int,
): Int {
    val consistencyScore = consistencyPercent * 0.45
    val jitterScore = (100.0 - (jitterMs * 3.0)).coerceIn(0.0, 100.0) * 0.30
    val bufferbloatScore = (100.0 - (loadSpikeMs * 1.6)).coerceIn(0.0, 100.0) * 0.15
    val throughputScore = ((goodputMbps / 40.0).coerceIn(0.0, 1.0) * 100.0) * 0.10
    return (consistencyScore + jitterScore + bufferbloatScore + throughputScore).roundToInt().coerceIn(0, 100)
}

fun gradeFor(score: Int): StabilityGrade = when {
    score >= 85 -> StabilityGrade.Excellent
    score >= 70 -> StabilityGrade.Good
    score >= 50 -> StabilityGrade.Fair
    else -> StabilityGrade.Unstable
}

fun evaluateScenarios(
    goodputMbps: Double,
    minWindowMbps: Double,
    jitterMs: Double,
    loadSpikeMs: Double,
    stabilityScore: Int,
): List<ScenarioAssessment> = StreamPreset.entries.map { preset ->
    val headroom = if (preset.targetMbps > 0) goodputMbps / preset.targetMbps else 0.0
    val dipBelowTarget = minWindowMbps < preset.targetMbps * 0.9
    val verdict = when {
        goodputMbps >= preset.minSmoothMbps &&
            !dipBelowTarget &&
            jitterMs <= preset.maxSmoothJitterMs &&
            stabilityScore >= preset.minSmoothStability &&
            loadSpikeMs <= preset.maxSmoothJitterMs * 2.5 -> ScenarioVerdict.Smooth
        goodputMbps >= preset.minPlayableMbps &&
            !dipBelowTarget &&
            jitterMs <= preset.maxSmoothJitterMs * 2.2 -> ScenarioVerdict.Playable
        else -> ScenarioVerdict.Unstable
    }
    val note = when (verdict) {
        ScenarioVerdict.Smooth -> "%.1f× headroom · rock solid".format(headroom)
        ScenarioVerdict.Playable -> when {
            loadSpikeMs > preset.maxSmoothJitterMs * 2.5 -> "Latency spikes under load"
            jitterMs > preset.maxSmoothJitterMs -> "Mild jitter at ${preset.prefs.fps} fps"
            stabilityScore < preset.minSmoothStability -> "Throughput dips under load"
            else -> "Tight headroom (%.1f×)".format(headroom)
        }
        ScenarioVerdict.Unstable -> when {
            goodputMbps < preset.minPlayableMbps -> "Needs %.0f+ Mbps sustained".format(preset.minPlayableMbps)
            dipBelowTarget -> "Drops to %.0f Mbps under load".format(minWindowMbps)
            else -> "High jitter (%.1f ms)".format(jitterMs)
        }
    }
    ScenarioAssessment(preset, verdict, note)
}

fun pickRecommendedPreset(scenarios: List<ScenarioAssessment>): StreamPreset =
    scenarios.lastOrNull { it.verdict == ScenarioVerdict.Smooth }?.preset
        ?: scenarios.lastOrNull { it.verdict == ScenarioVerdict.Playable }?.preset
        ?: StreamPreset.DataSaver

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
