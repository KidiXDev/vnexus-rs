package com.kidixdev.vnexusplay.ui.companion

import androidx.annotation.DrawableRes
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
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
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.ui.components.EmptyStateView
import com.kidixdev.vnexusplay.ui.components.ErrorStateView
import com.kidixdev.vnexusplay.ui.components.PanelCard
import com.kidixdev.vnexusplay.ui.components.SegmentItem
import com.kidixdev.vnexusplay.ui.components.SegmentedControl
import com.kidixdev.vnexusplay.ui.components.VNexusMotion
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch
import org.json.JSONArray
import org.json.JSONObject
import kotlin.coroutines.cancellation.CancellationException

private val drawerTabs = listOf(
    SegmentItem("Guide"),
    SegmentItem("Translate"),
    SegmentItem("Controls"),
)

data class TranslatedLine(val id: Long, val original: String, val results: Map<String, String>)

@Composable
fun StreamDrawer(
    gameId: String?,
    call: suspend (String, Map<String, Any?>) -> JSONObject?,
    events: Flow<JSONObject>,
    walkthroughs: WalkthroughStore,
    onStopGame: () -> Unit,
    modifier: Modifier = Modifier,
) {
    TabbedDrawer(drawerTabs, modifier) { tab ->
        when (tab) {
            0 -> if (gameId == null) {
                EmptyStateView(
                    icon = R.drawable.ic_book,
                    title = "No game running",
                    subtitle = "Launch a visual novel to view its walkthrough here.",
                    modifier = Modifier.fillMaxSize(),
                )
            } else {
                WalkthroughView(gameId, call, walkthroughs, Modifier.fillMaxSize())
            }
            1 -> TranslationPanel(call, events)
            else -> ControlsPanel(call, onStopGame)
        }
    }
}

@Composable
internal fun TabbedDrawer(tabs: List<SegmentItem>, modifier: Modifier = Modifier, content: @Composable (tab: Int) -> Unit) {
    var tab by rememberSaveable { mutableStateOf(0) }
    val colors = MaterialTheme.colorScheme
    Surface(
        modifier = modifier,
        color = colors.background,
        border = BorderStroke(1.dp, colors.outlineVariant),
    ) {
        Column(Modifier.fillMaxSize()) {
            Box(Modifier.padding(10.dp)) {
                SegmentedControl(
                    items = tabs,
                    selectedIndex = tab,
                    onSelect = { tab = it },
                )
            }
            HorizontalDivider(color = colors.outlineVariant)
            AnimatedContent(
                targetState = tab,
                transitionSpec = {
                    fadeIn(tween(VNexusMotion.CONTENT_SWITCH_MS, easing = VNexusMotion.EaseOutExpo))
                        .togetherWith(fadeOut(tween(120)))
                },
                label = "drawer-tab",
                modifier = Modifier.weight(1f),
            ) { current -> content(current) }
        }
    }
}

@Composable
internal fun DrawerButton(
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    @DrawableRes icon: Int? = null,
    enabled: Boolean = true,
) {
    val colors = MaterialTheme.colorScheme
    FilledTonalButton(
        onClick = onClick,
        enabled = enabled,
        shape = MaterialTheme.shapes.medium,
        colors = ButtonDefaults.filledTonalButtonColors(
            containerColor = colors.surfaceContainerHigh,
            contentColor = colors.onSurface,
        ),
        modifier = modifier,
    ) {
        if (icon != null) {
            Icon(painterResource(icon), contentDescription = null, modifier = Modifier.size(18.dp))
            Spacer(Modifier.width(8.dp))
        }
        Text(label, maxLines = 1)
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

    val colors = MaterialTheme.colorScheme
    when {
        error != null -> ErrorStateView(title = "Translation unavailable", message = error!!, modifier = Modifier.fillMaxSize())
        attached == false && lines.isEmpty() -> EmptyStateView(
            icon = R.drawable.ic_translate,
            title = "Translator is off",
            subtitle = "Turn on the translator from Controls or VNexus on your PC.",
            modifier = Modifier.fillMaxSize(),
        )
        lines.isEmpty() -> EmptyStateView(
            icon = R.drawable.ic_translate,
            title = "Waiting for dialogue",
            subtitle = "Translated lines will appear here as you read.",
            modifier = Modifier.fillMaxSize(),
        )
        else -> LazyColumn(
            modifier = Modifier.fillMaxSize(),
            state = list,
            contentPadding = PaddingValues(12.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            items(lines, key = { it.id }) { line ->
                PanelCard(
                    modifier = Modifier.fillMaxWidth(),
                    shape = MaterialTheme.shapes.medium,
                    contentPadding = PaddingValues(12.dp),
                ) {
                    Text(line.original, style = MaterialTheme.typography.bodySmall, color = colors.onSurfaceVariant)
                    val translations = line.results.values.filter(String::isNotBlank)
                    if (translations.isNotEmpty()) {
                        HorizontalDivider(Modifier.padding(vertical = 8.dp), color = colors.outlineVariant.copy(alpha = 0.6f))
                        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            translations.forEach { Text(it, style = MaterialTheme.typography.bodyMedium, color = colors.onSurface) }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ControlsPanel(call: suspend (String, Map<String, Any?>) -> JSONObject?, onStopGame: () -> Unit) {
    val scope = rememberCoroutineScope()
    val colors = MaterialTheme.colorScheme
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
    Column(Modifier.fillMaxWidth().padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Text("Translator", style = MaterialTheme.typography.labelMedium, color = colors.onSurfaceVariant)
        listOf(
            "Translator On/Off" to "toggleTranslator",
            "Pause Translation" to "togglePause",
            "Retranslate Line" to "retranslate",
            "Overlay On/Off" to "toggleOverlay",
        ).forEach { (label, action) ->
            DrawerButton(label, onClick = { run(action) }, Modifier.fillMaxWidth())
        }
        Spacer(Modifier.height(4.dp))
        HorizontalDivider(color = colors.outlineVariant)
        Spacer(Modifier.height(4.dp))
        OutlinedButton(
            onClick = onStopGame,
            shape = MaterialTheme.shapes.medium,
            border = BorderStroke(1.dp, colors.error.copy(alpha = 0.55f)),
            colors = ButtonDefaults.outlinedButtonColors(contentColor = colors.error),
            modifier = Modifier.fillMaxWidth(),
        ) {
            Icon(painterResource(R.drawable.ic_stop), contentDescription = null, modifier = Modifier.size(18.dp))
            Spacer(Modifier.width(8.dp))
            Text("Stop Game")
        }
        error?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = colors.error) }
    }
}
