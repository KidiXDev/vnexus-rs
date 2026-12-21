package com.kidixdev.vnexusplay.ui.companion

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.ui.components.BrandDialog
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import org.json.JSONObject
import kotlin.coroutines.cancellation.CancellationException

private const val LAUNCH_TIMEOUT_MS = 150_000L

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun GameScreen(
    gameId: String,
    running: Boolean,
    call: suspend (String, Map<String, Any?>, Long) -> JSONObject?,
    cover: suspend (String, String) -> ImageBitmap?,
    onPlay: () -> Unit,
    onResume: () -> Unit,
    onWalkthrough: () -> Unit,
    onBack: () -> Unit,
) {
    val scope = rememberCoroutineScope()
    var game by remember(gameId) { mutableStateOf<GameInfo?>(null) }
    var error by remember(gameId) { mutableStateOf<String?>(null) }
    var launching by remember(gameId) { mutableStateOf(false) }
    var confirmStop by remember { mutableStateOf(false) }

    LaunchedEffect(gameId) {
        try {
            game = call("game.get", mapOf("id" to gameId), 30_000)?.toGameInfo()
        } catch (failure: Exception) {
            if (failure is CancellationException) throw failure
            error = failure.message
        }
    }
    LaunchedEffect(launching) {
        if (launching) {
            delay(LAUNCH_TIMEOUT_MS)
            launching = false
        }
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(game?.title.orEmpty(), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                navigationIcon = { IconButton(onClick = onBack) { Icon(painterResource(R.drawable.ic_back), contentDescription = "Back") } },
            )
        },
    ) { padding ->
        val current = game
        if (current == null) {
            Box(Modifier.fillMaxSize().padding(padding), contentAlignment = Alignment.Center) {
                error?.let { Text(it, color = MaterialTheme.colorScheme.error) } ?: CircularProgressIndicator()
            }
            return@Scaffold
        }
        Column(
            Modifier.fillMaxSize().padding(padding).verticalScroll(rememberScrollState()).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                Cover(current.coverKey, { current.coverKey?.let { cover(it, current.id) } }, Modifier.width(120.dp).aspectRatio(0.7f))
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(current.title, style = MaterialTheme.typography.titleLarge)
                    if (current.developer.isNotBlank()) {
                        Text(current.developer, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    Text(playtimeLabel(current.playtimeSecs), style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
            error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
            Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                when {
                    running -> {
                        Button(onClick = onResume) { Text("Resume") }
                        OutlinedButton(onClick = { confirmStop = true }) { Text("Stop Game") }
                    }
                    launching -> Row(horizontalArrangement = Arrangement.spacedBy(12.dp), verticalAlignment = Alignment.CenterVertically) {
                        CircularProgressIndicator(Modifier.width(24.dp))
                        Text("Starting")
                    }
                    else -> Button(
                        enabled = !current.missing,
                        onClick = {
                            error = null
                            launching = true
                            onPlay()
                            scope.launch {
                                try {
                                    call("session.launch", mapOf("id" to current.id), LAUNCH_TIMEOUT_MS)
                                } catch (failure: Exception) {
                                    if (failure is CancellationException) throw failure
                                    launching = false
                                    error = failure.message
                                }
                            }
                        },
                    ) { Text("Play") }
                }
                OutlinedButton(onClick = onWalkthrough) { Text("Walkthrough") }
            }
            if (current.missing) {
                Text("The game's executable is missing on the PC.", color = MaterialTheme.colorScheme.error)
            }
            if (current.description.isNotBlank()) {
                Text(current.description, style = MaterialTheme.typography.bodyMedium, modifier = Modifier.fillMaxWidth())
            }
        }
    }

    if (confirmStop) {
        StopGameDialog(
            title = game?.title.orEmpty(),
            onDismiss = { confirmStop = false },
            onConfirm = {
                confirmStop = false
                scope.launch {
                    try {
                        call("session.stop", mapOf("id" to gameId), 30_000)
                    } catch (failure: Exception) {
                        if (failure is CancellationException) throw failure
                        error = failure.message
                    }
                }
            },
        )
    }
}

@Composable
fun StopGameDialog(title: String, onDismiss: () -> Unit, onConfirm: () -> Unit) {
    BrandDialog(
        title = "Stop $title?",
        confirmLabel = "Stop Game",
        destructive = true,
        onConfirm = onConfirm,
        onDismiss = onDismiss,
    ) {
        Text(
            "The game closes on the PC. Unsaved progress is lost.",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}
