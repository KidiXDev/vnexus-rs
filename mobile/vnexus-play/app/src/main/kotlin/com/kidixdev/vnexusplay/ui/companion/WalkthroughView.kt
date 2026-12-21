package com.kidixdev.vnexusplay.ui.companion

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import org.json.JSONObject
import kotlin.coroutines.cancellation.CancellationException

private val tones = mapOf(
    "red" to Color(0xFFF87171),
    "orange" to Color(0xFFFB923C),
    "yellow" to Color(0xFFFACC15),
    "green" to Color(0xFF4ADE80),
    "cyan" to Color(0xFF22D3EE),
    "blue" to Color(0xFF60A5FA),
    "purple" to Color(0xFFC084FC),
    "pink" to Color(0xFFF472B6),
)

private sealed interface Loaded {
    data object Loading : Loaded
    data object None : Loaded
    data class Failed(val message: String) : Loaded
    data class Page(val page: WalkPage) : Loaded
}

/** The walkthrough for a game, read natively. Seiya Saiga links open here too. */
@Composable
fun WalkthroughView(
    gameId: String,
    call: suspend (String, Map<String, Any?>) -> JSONObject?,
    ticks: WalkthroughTicks,
    modifier: Modifier = Modifier,
) {
    val history = remember(gameId) { mutableStateListOf<String>() }
    var loaded by remember(gameId) { mutableStateOf<Loaded>(Loaded.Loading) }
    val url = history.lastOrNull()
    BackHandler(enabled = history.size > 1) { history.removeAt(history.lastIndex) }

    LaunchedEffect(gameId) {
        loaded = Loaded.Loading
        try {
            val found = call("walkthrough.find", mapOf("gameId" to gameId))?.stringOrNull("url")
            if (found == null) loaded = Loaded.None else history += found
        } catch (error: Exception) {
            if (error is CancellationException) throw error
            loaded = Loaded.Failed(error.message ?: "The walkthrough couldn't be loaded.")
        }
    }
    LaunchedEffect(url) {
        url ?: return@LaunchedEffect
        loaded = Loaded.Loading
        loaded = try {
            call("walkthrough.page", mapOf("url" to url))?.let { Loaded.Page(parseWalkthroughPage(it)) } ?: Loaded.None
        } catch (error: Exception) {
            if (error is CancellationException) throw error
            Loaded.Failed(error.message ?: "The walkthrough couldn't be loaded.")
        }
    }

    Surface(modifier, color = Color.Transparent, contentColor = MaterialTheme.colorScheme.onSurface) { Column {
        if (history.size > 1) {
            IconButton(onClick = { history.removeAt(history.lastIndex) }) {
                Icon(painterResource(R.drawable.ic_back), contentDescription = "Back")
            }
        }
        when (val current = loaded) {
            Loaded.Loading -> Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { CircularProgressIndicator() }
            Loaded.None -> Message("No walkthrough found for this game.")
            is Loaded.Failed -> Message(current.message, error = true)
            is Loaded.Page -> PageContent(current.page, ticks, onLink = { history += it })
        }
    } }
}

@Composable
private fun Message(text: String, error: Boolean = false) {
    Box(Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
        Text(text, textAlign = TextAlign.Center, color = if (error) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
private fun PageContent(page: WalkPage, ticks: WalkthroughTicks, onLink: (String) -> Unit) {
    var checked by remember(page.url) { mutableStateOf(ticks.get(page.url)) }
    val toggle = { choice: Int, on: Boolean ->
        checked = if (on) checked + choice else checked - choice
        ticks.set(page.url, checked)
    }
    LazyColumn(Modifier.fillMaxSize(), contentPadding = androidx.compose.foundation.layout.PaddingValues(12.dp)) {
        item { Text(page.title, style = MaterialTheme.typography.titleMedium, modifier = Modifier.padding(bottom = 8.dp)) }
        itemsIndexed(page.rows) { _, row ->
            if (row.isEmpty()) {
                Spacer(Modifier.height(16.dp))
                return@itemsIndexed
            }
            // shortcut: rowSpan is ignored, so spanning cells sit in their first row only. Fine for Seiya Saiga's choice tables.
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(1.dp)) {
                row.forEach { cell -> CellContent(cell, checked, toggle, onLink, Modifier.weight(cell.colSpan.toFloat())) }
            }
        }
    }
}

@Composable
private fun CellContent(
    cell: WalkCell,
    checked: Set<Int>,
    onCheck: (Int, Boolean) -> Unit,
    onLink: (String) -> Unit,
    modifier: Modifier,
) {
    val colors = MaterialTheme.colorScheme
    Column(
        modifier
            .background(if (cell.header) colors.surfaceVariant else colors.surfaceContainer)
            .padding(horizontal = 8.dp, vertical = 6.dp),
        horizontalAlignment = if (cell.centered) Alignment.CenterHorizontally else Alignment.Start,
    ) {
        cell.lines.forEach { line ->
            when (line) {
                WalkLine.Gap -> Spacer(Modifier.height(8.dp))
                WalkLine.Rule -> HorizontalDivider(Modifier.padding(vertical = 6.dp))
                is WalkLine.Text -> {
                    val text = spansText(line.spans, onLink, colors.primary, colors.onSurfaceVariant, cell.header)
                    val choice = line.choice
                    if (choice == null) {
                        Text(text, style = MaterialTheme.typography.bodyMedium, textAlign = if (cell.centered) TextAlign.Center else TextAlign.Start)
                    } else {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Checkbox(checked = choice in checked, onCheckedChange = { onCheck(choice, it) })
                            Text(text, style = MaterialTheme.typography.bodyMedium, overflow = TextOverflow.Clip)
                        }
                    }
                }
            }
        }
    }
}

private fun spansText(spans: List<WalkSpan>, onLink: (String) -> Unit, linkColor: Color, muted: Color, header: Boolean): AnnotatedString =
    buildAnnotatedString {
        spans.forEach { span ->
            val style = SpanStyle(
                color = if (span.tone == "muted") muted else span.tone?.let(tones::get) ?: Color.Unspecified,
                fontWeight = if (span.bold || header) FontWeight.SemiBold else null,
            )
            val href = span.href
            if (href == null) {
                withStyle(style) { append(span.text) }
            } else {
                val link = LinkAnnotation.Clickable(
                    tag = href,
                    styles = TextLinkStyles(SpanStyle(color = linkColor, textDecoration = TextDecoration.Underline)),
                ) { onLink(href) }
                withLink(link) { withStyle(style) { append(span.text) } }
            }
        }
    }

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun WalkthroughScreen(
    gameId: String,
    call: suspend (String, Map<String, Any?>) -> JSONObject?,
    ticks: WalkthroughTicks,
    onBack: () -> Unit,
) {
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("Walkthrough") },
                navigationIcon = { IconButton(onClick = onBack) { Icon(painterResource(R.drawable.ic_back), contentDescription = "Back") } },
            )
        },
    ) { padding -> WalkthroughView(gameId, call, ticks, Modifier.fillMaxSize().padding(padding)) }
}
