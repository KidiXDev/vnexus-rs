package com.kidixdev.vnexusplay.ui.engines

import android.widget.Toast
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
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
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyGridItemScope
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.grid.rememberLazyGridState
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.LargeTopAppBar
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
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
import androidx.compose.ui.draw.rotate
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
import com.kidixdev.vnexusplay.ui.components.PanelCard
import com.kidixdev.vnexusplay.ui.components.StatusPill
import com.kidixdev.vnexusplay.ui.components.VNexusLogo
import com.kidixdev.vnexusplay.ui.stream.StreamSettingsSheet
import com.kidixdev.vnexusplay.ui.stream.XenonWatermark
import com.kidixdev.vnexusplay.ui.theme.AmberWarning
import com.kidixdev.vnexusplay.ui.theme.SignalGreen
import com.kidixdev.vnexusplay.ui.theme.appBackground
import com.kidixdev.vnexusplay.ui.theme.tabular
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
    val connectionTest by viewModel.connectionTest.collectAsStateWithLifecycle()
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

    val update by viewModel.updater.state.collectAsStateWithLifecycle()

    LaunchedEffect(Unit) { viewModel.scanContinuously() }
    LaunchedEffect(Unit) { viewModel.updater.checkOnLaunch() }
    UpdateDialog(update, viewModel.updater)

    Scaffold(
        modifier = Modifier.appBackground().nestedScroll(scrollBehavior.nestedScrollConnection),
        containerColor = Color.Transparent,
        contentColor = MaterialTheme.colorScheme.onBackground,
        topBar = {
            EnginesTopBar(
                scanning = state.scanning,
                onRefresh = viewModel::refresh,
                onScan = scan,
                scrollBehavior = scrollBehavior,
                menu = { AppMenu(viewModel.updater) },
            )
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
                SectionHeader(
                    title = "On This Network",
                    count = state.engines.size.takeIf { it > 0 },
                ) { ScanPing(active = state.scanning) }
            }
            if (state.engines.isEmpty()) {
                header("empty") {
                    EmptyNetwork(
                        searching = !state.scannedOnce,
                        onScanQr = scan,
                        onAddAddress = { addingAddress = true },
                    )
                }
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
                        else -> ({ StatusPill("Ready", SignalGreen, pulsing = true) })
                    },
                    action = { ConnectButton { onConnect(item.engine.host, item.engine.port, item.engine.name) } },
                )
            }
            if (state.paired.isNotEmpty()) {
                header("paired") {
                    SectionHeader(title = "Paired PCs", count = state.paired.size)
                }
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
                header("xenon-watermark") {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(top = 14.dp, bottom = 4.dp),
                        horizontalArrangement = Arrangement.Center,
                    ) {
                        XenonWatermark()
                    }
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
            onDismiss = {
                viewModel.resetConnectionTest()
                tuning = null
            },
            test = connectionTest,
            onTest = { viewModel.testConnection(engine) },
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
    menu: @Composable () -> Unit,
) {
    val refreshRotation = if (scanning) {
        val angle by rememberInfiniteTransition(label = "refresh-spin").animateFloat(
            initialValue = 0f,
            targetValue = 360f,
            animationSpec = infiniteRepeatable(tween(900, easing = LinearEasing), RepeatMode.Restart),
            label = "refresh-angle",
        )
        angle
    } else {
        0f
    }

    LargeTopAppBar(
        title = { Text("VNexus Play", maxLines = 1, overflow = TextOverflow.Ellipsis) },
        navigationIcon = { VNexusLogo(Modifier.padding(start = 12.dp, end = 4.dp).size(36.dp)) },
        actions = {
            IconButton(onClick = onScan) {
                Icon(painterResource(R.drawable.ic_qr_scan), contentDescription = "Scan QR Code")
            }
            IconButton(onClick = onRefresh, enabled = !scanning) {
                Icon(
                    painterResource(R.drawable.ic_refresh),
                    contentDescription = "Refresh",
                    modifier = Modifier.rotate(refreshRotation),
                )
            }
            menu()
        },
        colors = TopAppBarDefaults.topAppBarColors(
            containerColor = Color.Transparent,
            scrolledContainerColor = MaterialTheme.colorScheme.surfaceContainer.copy(alpha = 0.96f),
        ),
        scrollBehavior = scrollBehavior,
    )
}

@Composable
private fun SectionHeader(title: String, count: Int? = null, trailing: @Composable () -> Unit = {}) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(start = 4.dp, top = 12.dp, bottom = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text(title, style = MaterialTheme.typography.titleSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        if (count != null) {
            Text(
                text = "$count",
                style = MaterialTheme.typography.labelMedium.tabular(),
                color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.7f),
            )
        }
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
        border = BorderStroke(1.dp, if (tinted) colors.primary.copy(alpha = 0.22f) else colors.outlineVariant),
    ) {
        Row(
            modifier = Modifier.padding(start = 14.dp, end = 12.dp, top = 14.dp, bottom = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconTile(
                icon = R.drawable.ic_desktop,
                container = if (tinted) colors.primaryContainer else colors.surfaceContainerHigh,
                content = if (tinted) colors.onPrimaryContainer else colors.onSurfaceVariant,
                border = if (tinted) colors.primary.copy(alpha = 0.25f) else colors.outlineVariant,
            )
            Column(Modifier.weight(1f).padding(horizontal = 14.dp)) {
                Text(name, style = MaterialTheme.typography.titleMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Spacer(Modifier.height(2.dp))
                Text(
                    address,
                    style = MaterialTheme.typography.bodySmall.tabular(),
                    color = colors.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (status != null) Box(Modifier.padding(top = 8.dp)) { status() }
            }
            action()
        }
    }
}

@Composable
private fun ConnectButton(onClick: () -> Unit) {
    FilledIconButton(
        onClick = onClick,
        shape = MaterialTheme.shapes.medium,
        colors = IconButtonDefaults.filledIconButtonColors(containerColor = MaterialTheme.colorScheme.primary),
    ) {
        Icon(painterResource(R.drawable.ic_play), contentDescription = "Connect", modifier = Modifier.size(20.dp))
    }
}

@Composable
private fun EmptyNetwork(
    searching: Boolean,
    onScanQr: () -> Unit,
    onAddAddress: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    PanelCard(
        modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
        contentPadding = PaddingValues(horizontal = 20.dp, vertical = 24.dp),
    ) {
        Column(
            modifier = Modifier.fillMaxWidth(),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Radar()
            AnimatedContent(
                targetState = searching,
                transitionSpec = { fadeIn(tween(240, delayMillis = 60)) togetherWith fadeOut(tween(120)) },
                label = "empty-network",
            ) { stillSearching ->
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Text(
                        if (stillSearching) "Scanning local network..." else "No PCs found on this network",
                        style = MaterialTheme.typography.titleMedium,
                        textAlign = TextAlign.Center,
                    )
                    Spacer(Modifier.height(6.dp))
                    Text(
                        if (stillSearching) {
                            "Looking for VNexus instances running on your Wi-Fi."
                        } else {
                            "Enable Remote Play in VNexus on your PC, or scan a pairing QR code."
                        },
                        style = MaterialTheme.typography.bodyMedium,
                        color = colors.onSurfaceVariant,
                        textAlign = TextAlign.Center,
                        modifier = Modifier.widthIn(max = 320.dp),
                    )
                    if (!stillSearching) {
                        Spacer(Modifier.height(18.dp))
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Button(
                                onClick = onScanQr,
                                shape = MaterialTheme.shapes.medium,
                                colors = ButtonDefaults.buttonColors(containerColor = colors.primary),
                            ) {
                                Icon(painterResource(R.drawable.ic_qr_scan), contentDescription = null, modifier = Modifier.size(18.dp))
                                Spacer(Modifier.width(8.dp))
                                Text("Scan QR")
                            }
                            OutlinedButton(
                                onClick = onAddAddress,
                                shape = MaterialTheme.shapes.medium,
                                border = BorderStroke(1.dp, colors.outline),
                            ) {
                                Text("Add Address")
                            }
                        }
                    }
                }
            }
        }
    }
}
