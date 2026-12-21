package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.kidixdev.vnexusplay.stream.StatsSnapshot
import java.util.Locale

@Composable
fun StatsOverlay(stats: StatsSnapshot, modifier: Modifier = Modifier) {
    fun ms(value: Double?) = value?.let { String.format(Locale.US, "%.0f ms", it) } ?: "-"
    val lines = listOf(
        "${stats.width}x${stats.height}",
        String.format(Locale.US, "%.0f fps", stats.fps),
        String.format(Locale.US, "%.1f Mbps", stats.bitrateKbps / 1000),
        "RTT ${ms(stats.rttMs)}",
        "Jitter ${ms(stats.jitterMs)}",
        "Keyframes ${stats.keyframeRequests}",
    )
    Text(
        lines.joinToString("\n"),
        color = Color.White,
        fontFamily = FontFamily.Monospace,
        fontSize = 11.sp,
        lineHeight = 14.sp,
        modifier = modifier
            .background(Color.Black.copy(alpha = 0.6f), RoundedCornerShape(6.dp))
            .padding(horizontal = 8.dp, vertical = 6.dp),
    )
}
