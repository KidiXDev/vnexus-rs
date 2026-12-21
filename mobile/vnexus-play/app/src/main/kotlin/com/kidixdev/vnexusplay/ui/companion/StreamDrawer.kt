package com.kidixdev.vnexusplay.ui.companion

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.PrimaryTabRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject
import kotlin.coroutines.cancellation.CancellationException

private val tabs = listOf("Walkthrough", "Translation", "Controls")

data class TranslatedLine(val id: Long, val original: String, val results: Map<String, String>)

@Composable
fun StreamDrawer(
    gameId: String?,
    call: suspend (String, Map<String, Any?>) -> JSONObject?,
    events: Flow<JSONObject>,
    ticks: WalkthroughTicks,
    onStopGame: () -> Unit,
    modifier: Modifier = Modifier,
) {
    var tab by rememberSaveable { mutableStateOf(0) }
    Surface(modifier, color = MaterialTheme.colorScheme.surfaceContainer) {
        Column {
            PrimaryTabRow(selectedTabIndex = tab) {
                tabs.forEachIndexed { index, title ->
                    Tab(selected = tab == index, onClick = { tab = index }, text = { Text(title) })
                }
            }
            when (tab) {
                0 -> if (gameId == null) Centered("No game is running.") else WalkthroughView(gameId, call, ticks, Modifier.fillMaxSize())
                1 -> TranslationPanel(call, events)
                else -> ControlsPanel(call, onStopGame)
            }
        }
    }
}

@Composable
private fun Centered(text: String, error: Boolean = false) {
    Box(Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
        Text(text, textAlign = TextAlign.Center, color = if (error) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

private fun JSONArray.objects() = (0 until length()).map(::getJSONObject)

private fun JSONObject.toLine() = TranslatedLine(
    id = getLong("id"),
    original = optString("original"),
    results = optJSONArray("results")?.objects().orEmpty().associate { it.optString("providerId") to it.optString("text") },
)

@Composable
private fun TranslationPanel(call: suspend (String, Map<String, Any?>) -> JSONObject?, events: Flow<JSONObject>) {
    val lines = remember { mutableStateListOf<TranslatedLine>() }
    var attached by remember { mutableStateOf<Boolean?>(null) }
    var error by remember { mutableStateOf<String?>(null) }
    val list = rememberLazyListState()

    LaunchedEffect(Unit) {
        try {
            val history = call("translator.history", emptyMap())
            attached = history?.optBoolean("attached") == true
            lines += history?.optJSONArray("lines")?.objects().orEmpty().map { it.toLine() }
        } catch (failure: Exception) {
            if (failure is CancellationException) throw failure
            error = failure.message
        }
        events.collect { event ->
            val payload = event.optJSONObject("payload") ?: return@collect
            when (event.optString("event")) {
                "translator-line" -> {
                    attached = true
                    lines += payload.toLine()
                }
                "translator-result" -> {
                    val index = lines.indexOfLast { it.id == payload.optLong("lineId") }
                    if (index >= 0) {
                        val line = lines[index]
                        lines[index] = line.copy(results = line.results + (payload.optString("providerId") to payload.optString("text")))
                    }
                }
            }
        }
    }
    LaunchedEffect(lines.size) { if (lines.isNotEmpty()) list.animateScrollToItem(lines.lastIndex) }

    when {
        error != null -> Centered(error!!, error = true)
        attached == false && lines.isEmpty() -> Centered("The translator is off.")
        else -> LazyColumn(Modifier.fillMaxSize(), state = list, contentPadding = androidx.compose.foundation.layout.PaddingValues(12.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            items(lines, key = { it.id }) { line ->
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(line.original, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    line.results.values.filter(String::isNotBlank).forEach { Text(it, style = MaterialTheme.typography.bodyLarge) }
                }
            }
        }
    }
}

@Composable
private fun ControlsPanel(call: suspend (String, Map<String, Any?>) -> JSONObject?, onStopGame: () -> Unit) {
    val scope = rememberCoroutineScope()
    var error by remember { mutableStateOf<String?>(null) }
    val run = { action: String ->
        scope.launch {
            error = null
            try {
                call("translator.action", mapOf("action" to action))
            } catch (failure: Exception) {
                if (failure is CancellationException) throw failure
                error = failure.message
            }
        }
    }
    Column(Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        listOf(
            "Translator On/Off" to "toggleTranslator",
            "Pause Translation" to "togglePause",
            "Retranslate" to "retranslate",
            "Overlay On/Off" to "toggleOverlay",
        ).forEach { (label, action) ->
            FilledTonalButton(onClick = { run(action) }, modifier = Modifier.fillMaxWidth()) { Text(label) }
        }
        OutlinedButton(onClick = onStopGame, modifier = Modifier.fillMaxWidth()) { Text("Stop Game") }
        error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
    }
}
