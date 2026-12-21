package com.kidixdev.vnexusplay.ui.engines

import android.text.format.Formatter
import android.widget.Toast
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.data.AppUpdater
import com.kidixdev.vnexusplay.data.UpdateState
import com.kidixdev.vnexusplay.ui.components.BrandDialog

@Composable
fun AppMenu(updater: AppUpdater) {
    var open by remember { mutableStateOf(false) }
    var autoCheck by remember { mutableStateOf(updater.autoCheck) }
    Box {
        IconButton(onClick = { open = true }) {
            Icon(painterResource(R.drawable.ic_more), contentDescription = "More")
        }
        DropdownMenu(
            expanded = open,
            onDismissRequest = { open = false },
            shape = MaterialTheme.shapes.medium,
            containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
        ) {
            DropdownMenuItem(
                text = { Text("Check for Updates") },
                onClick = {
                    open = false
                    updater.check()
                },
            )
            DropdownMenuItem(
                text = { Text("Check Automatically") },
                trailingIcon = {
                    if (autoCheck) {
                        Icon(painterResource(R.drawable.ic_check), contentDescription = null, tint = MaterialTheme.colorScheme.primary)
                    }
                },
                onClick = {
                    autoCheck = !autoCheck
                    updater.autoCheck = autoCheck
                },
            )
            DropdownMenuItem(text = { Text("Version ${updater.currentVersion}") }, onClick = {}, enabled = false)
        }
    }
}

@Composable
fun UpdateDialog(state: UpdateState, updater: AppUpdater) {
    val context = LocalContext.current
    LaunchedEffect(state) {
        if (state is UpdateState.UpToDate) {
            Toast.makeText(context, "VNexus Play is up to date", Toast.LENGTH_SHORT).show()
            updater.dismiss()
        }
    }
    when (state) {
        is UpdateState.Available -> BrandDialog(
            title = "Update Available",
            confirmLabel = "Install",
            onConfirm = { updater.install(state.release) },
            onDismiss = updater::dismiss,
        ) {
            Text(
                "VNexus Play ${updater.currentVersion} → ${state.release.version}",
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        is UpdateState.Downloading -> BrandDialog(
            title = "Downloading Update",
            confirmLabel = "Install",
            confirmEnabled = false,
            dismissible = false,
            onConfirm = {},
            onDismiss = updater::dismiss,
        ) {
            val total = state.release.size
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (total > 0) {
                    LinearProgressIndicator(
                        progress = { (state.downloaded.toFloat() / total).coerceIn(0f, 1f) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                } else {
                    LinearProgressIndicator(Modifier.fillMaxWidth())
                }
                Text(
                    buildString {
                        append(Formatter.formatShortFileSize(context, state.downloaded))
                        if (total > 0) append(" of ").append(Formatter.formatShortFileSize(context, total))
                    },
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        is UpdateState.Failed -> BrandDialog(
            title = "Update Failed",
            confirmLabel = "Retry",
            onConfirm = { state.release?.let(updater::install) ?: updater.check() },
            onDismiss = updater::dismiss,
        ) {
            Text(state.message, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        else -> Unit
    }
}
