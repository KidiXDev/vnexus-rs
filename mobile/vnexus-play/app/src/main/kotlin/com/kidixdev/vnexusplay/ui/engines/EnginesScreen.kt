package com.kidixdev.vnexusplay.ui.engines

import android.widget.Toast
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
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridItemScope
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.LargeTopAppBar
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.TopAppBarScrollBehavior
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.data.PairedEngine
import com.kidixdev.vnexusplay.ui.components.IconTile
import com.kidixdev.vnexusplay.ui.components.StatusPill
import com.kidixdev.vnexusplay.ui.components.VNexusLogo
import com.kidixdev.vnexusplay.ui.stream.StreamSettingsSheet
import com.kidixdev.vnexusplay.ui.theme.AmberWarning
import com.kidixdev.vnexusplay.ui.theme.appBackground
import com.kidixdev.vnexusplay.xenon.DEFAULT_PORT

private val MaxContentWidth = 1040.dp

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EnginesScreen(
    onConnect: (host: String, port: Int, name: String) -> Unit,
    onScanned: (link: String) -> Unit,
    viewModel: EnginesViewModel = viewModel(factory = EnginesViewModel.Factory),
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    var addingAddress by rememberSaveable { mutableStateOf(false) }
    var forgetting by remember { mutableStateOf<PairedEngine?>(null) }
    var tuning by remember { mutableStateOf<PairedEngine?>(null) }
    val scrollBehavior = TopAppBarDefaults.exitUntilCollapsedScrollBehavior()
    val gridState = rememberLazyGridState()
    val fabExpanded by remember { derivedStateOf { gridState.firstVisibleItemIndex == 0 } }
    val context = LocalContext.current
    val scan = {
        scanQrCode(context, onScanned) {
            Toast.makeText(context, "The QR scanner isn't available on this phone.", Toast.LENGTH_LONG).show()
        }
    }

    LaunchedEffect(Unit) { viewModel.scanContinuously() }

    Scaffold(
        modifier = Modifier.appBackground().nestedScroll(scrollBehavior.nestedScrollConnection),
        containerColor = Color.Transparent,
        contentColor = MaterialTheme.colorScheme.onBackground,
        topBar = {
            EnginesTopBar(scanning = state.scanning, onRefresh = viewModel::refresh, onScan = scan, scrollBehavior = scrollBehavior)
        },
        floatingActionButton = {
            ExtendedFloatingActionButton(
                onClick = { addingAddress = true },
                expanded = fabExpanded,
                icon = { Icon(painterResource(R.drawable.ic_add), contentDescription = null) },
                text = { Text("Add by Address") },
                containerColor = MaterialTheme.colorScheme.primary,
                contentColor = MaterialTheme.colorScheme.onPrimary,
                shape = MaterialTheme.shapes.large,
            )
        },
    ) { padding ->
        LazyVerticalGrid(
            columns = GridCells.Adaptive(minSize = 300.dp),
            state = gridState,
            modifier = Modifier
                .fillMaxSize()
                .wrapContentWidth()
                .widthIn(max = MaxContentWidth),
            contentPadding = PaddingValues(
                start = 16.dp,
                end = 16.dp,
                top = padding.calculateTopPadding() + 4.dp,
                bottom = padding.calculateBottomPadding() + 96.dp,
            ),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            header("network") {
                SectionHeader("On This Network") { ScanPing(active = state.scanning) }
            }
            if (state.engines.isEmpty()) {
                header("empty") { EmptyNetwork(searching = !state.scannedOnce) }
            }
            items(state.engines, key = { "network-${it.engine.id}" }) { item ->
                EngineCard(
                    name = item.engine.name,
                    address = addressLabel(item.engine.host, item.engine.port),
                    onClick = { onConnect(item.engine.host, item.engine.port, item.engine.name) },
                    modifier = Modifier.animateItem(),
                    status = when {
                        item.engine.busy -> ({ StatusPill("In Use", AmberWarning) })
                        item.paired -> ({ StatusPill("Paired", MaterialTheme.colorScheme.primary, icon = R.drawable.ic_lock) })
                        else -> null
                    },
                    action = { ConnectButton { onConnect(item.engine.host, item.engine.port, item.engine.name) } },
                )
            }
            if (state.paired.isNotEmpty()) {
                header("paired") { SectionHeader("Paired PCs") }
                items(state.paired, key = { "paired-${it.fingerprint}" }) { engine ->
                    EngineCard(
                        name = engine.name,
                        address = addressLabel(engine.host, engine.port),
                        onClick = { onConnect(engine.host, engine.port, engine.name) },
                        modifier = Modifier.animateItem(),
                        tinted = false,
                        action = {
                            Row {
                                IconButton(onClick = { tuning = engine }) {
                                    Icon(
                                        painterResource(R.drawable.ic_tune),
                                        contentDescription = "Stream Settings for ${engine.name}",
                                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                    )
                                }
                                IconButton(onClick = { forgetting = engine }) {
                                    Icon(
                                        painterResource(R.drawable.ic_delete),
                                        contentDescription = "Forget ${engine.name}",
                                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                    )
                                }
                            }
                        },
                    )
                }
            }
        }
    }

    if (addingAddress) {
        AddEngineDialog(
            onDismiss = { addingAddress = false },
            onConnect = { address ->
                addingAddress = false
                onConnect(address.host, address.port, address.host)
            },
        )
    }

    tuning?.let { engine ->
        var prefs by remember(engine) { mutableStateOf(viewModel.prefs(engine)) }
        StreamSettingsSheet(
            prefs = prefs,
            onChange = {
                prefs = it
                viewModel.setPrefs(engine, it)
            },
            onDismiss = { tuning = null },
        )
    }

    forgetting?.let { engine ->
        ForgetEngineDialog(
            name = engine.name,
            onDismiss = { forgetting = null },
            onConfirm = {
                viewModel.forget(engine)
                forgetting = null
            },
        )
    }
}

private fun addressLabel(host: String, port: Int) = if (port == DEFAULT_PORT) host else "$host:$port"

private fun LazyGridScope.header(key: String, content: @Composable LazyGridItemScope.() -> Unit) {
    item(key = key, span = { GridItemSpan(maxLineSpan) }) {
        Column(Modifier.animateItem()) { content() }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun EnginesTopBar(
    scanning: Boolean,
    onRefresh: () -> Unit,
    onScan: () -> Unit,
    scrollBehavior: TopAppBarScrollBehavior,
) {
    LargeTopAppBar(
        title = { Text("VNexus Play", maxLines = 1, overflow = TextOverflow.Ellipsis) },
        navigationIcon = { VNexusLogo(Modifier.padding(start = 12.dp, end = 4.dp).size(36.dp)) },
        actions = {
            IconButton(onClick = onScan) {
                Icon(painterResource(R.drawable.ic_qr_scan), contentDescription = "Scan QR Code")
            }
            IconButton(onClick = onRefresh, enabled = !scanning) {
                Icon(painterResource(R.drawable.ic_refresh), contentDescription = "Refresh")
            }
        },
        colors = TopAppBarDefaults.topAppBarColors(
            containerColor = Color.Transparent,
            scrolledContainerColor = MaterialTheme.colorScheme.surfaceContainer,
        ),
        scrollBehavior = scrollBehavior,
    )
}

@Composable
private fun SectionHeader(title: String, trailing: @Composable () -> Unit = {}) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(start = 4.dp, top = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(title, style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        trailing()
    }
}

@Composable
private fun EngineCard(
    name: String,
    address: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tinted: Boolean = true,
    status: (@Composable () -> Unit)? = null,
    action: @Composable () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Card(
        onClick = onClick,
        modifier = modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.large,
        colors = CardDefaults.cardColors(containerColor = colors.surfaceContainer),
        border = BorderStroke(1.dp, colors.outlineVariant),
    ) {
        Row(
            modifier = Modifier.padding(start = 14.dp, end = 10.dp, top = 14.dp, bottom = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconTile(
                icon = R.drawable.ic_desktop,
                container = if (tinted) colors.primaryContainer else colors.surfaceVariant,
                content = if (tinted) colors.onPrimaryContainer else colors.onSurfaceVariant,
            )
            Column(Modifier.weight(1f).padding(horizontal = 14.dp)) {
                Text(name, style = MaterialTheme.typography.titleMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Spacer(Modifier.height(2.dp))
                Text(
                    address,
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (status != null) Box(Modifier.padding(top = 6.dp)) { status() }
            }
            action()
        }
    }
}

@Composable
private fun ConnectButton(onClick: () -> Unit) {
    FilledIconButton(
        onClick = onClick,
        colors = IconButtonDefaults.filledIconButtonColors(containerColor = MaterialTheme.colorScheme.primary),
    ) {
        Icon(painterResource(R.drawable.ic_play), contentDescription = "Connect", modifier = Modifier.size(20.dp))
    }
}

@Composable
private fun EmptyNetwork(searching: Boolean) {
    Column(
        modifier = Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 16.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Radar()
        AnimatedContent(
            targetState = searching,
            transitionSpec = { fadeIn(tween(220, delayMillis = 90)) togetherWith fadeOut(tween(90)) },
            label = "empty-network",
        ) { stillSearching ->
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    if (stillSearching) "Searching" else "No PCs Found",
                    style = MaterialTheme.typography.titleMedium,
                )
                if (!stillSearching) {
                    Spacer(Modifier.height(4.dp))
                    Text(
                        "Start a game or show a pairing PIN in VNexus on your PC.",
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.widthIn(max = 320.dp).padding(horizontal = 24.dp),
                    )
                }
            }
        }
    }
}
