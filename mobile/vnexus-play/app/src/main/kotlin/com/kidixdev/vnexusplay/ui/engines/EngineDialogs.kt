package com.kidixdev.vnexusplay.ui.engines

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import com.kidixdev.vnexusplay.data.EngineAddress
import com.kidixdev.vnexusplay.data.parseEngineAddress
import com.kidixdev.vnexusplay.ui.components.BrandDialog

@Composable
fun AddEngineDialog(onDismiss: () -> Unit, onConnect: (EngineAddress) -> Unit) {
    var text by rememberSaveable { mutableStateOf("") }
    val address = parseEngineAddress(text)
    val invalid = text.isNotBlank() && address == null
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }

    BrandDialog(
        title = "Add by Address",
        confirmLabel = "Connect",
        confirmEnabled = address != null,
        onConfirm = { address?.let(onConnect) },
        onDismiss = onDismiss,
    ) {
        OutlinedTextField(
            value = text,
            onValueChange = { text = it },
            label = { Text("Address") },
            placeholder = { Text("192.168.1.20") },
            singleLine = true,
            isError = invalid,
            supportingText = if (invalid) ({ Text("Enter an IP address or host name, with an optional port.") }) else null,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Go),
            keyboardActions = KeyboardActions(onGo = { address?.let(onConnect) }),
            shape = MaterialTheme.shapes.medium,
            modifier = Modifier.fillMaxWidth().focusRequester(focus),
        )
    }
}

@Composable
fun ForgetEngineDialog(name: String, onDismiss: () -> Unit, onConfirm: () -> Unit) {
    BrandDialog(
        title = "Forget $name?",
        confirmLabel = "Forget",
        destructive = true,
        onConfirm = onConfirm,
        onDismiss = onDismiss,
    ) {
        Text(
            "You will need to pair again to connect to this PC.",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}
