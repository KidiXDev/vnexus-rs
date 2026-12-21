package com.kidixdev.vnexusplay.ui.stream

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.ui.components.BrandDialog

@Composable
fun PinDialog(digits: Int, onSubmit: (String) -> Unit, onCancel: () -> Unit) {
    var pin by rememberSaveable { mutableStateOf("") }
    val focus = remember { FocusRequester() }
    val complete = pin.length == digits
    LaunchedEffect(Unit) { focus.requestFocus() }

    BrandDialog(
        title = "Enter PIN",
        confirmLabel = "Pair",
        confirmEnabled = complete,
        dismissible = false,
        onConfirm = { onSubmit(pin) },
        onDismiss = onCancel,
    ) {
        BasicTextField(
            value = pin,
            onValueChange = { value -> pin = value.filter(Char::isDigit).take(digits) },
            singleLine = true,
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.NumberPassword, imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(onDone = { if (complete) onSubmit(pin) }),
            modifier = Modifier.fillMaxWidth().focusRequester(focus),
            decorationBox = { PinCells(pin, digits) },
        )
        Spacer(Modifier.height(12.dp))
        Text(
            "Shown in VNexus on your PC",
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

@Composable
private fun PinCells(pin: String, digits: Int) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        repeat(digits) { index ->
            PinCell(digit = pin.getOrNull(index), active = index == pin.length, modifier = Modifier.weight(1f))
        }
    }
}

@Composable
private fun PinCell(digit: Char?, active: Boolean, modifier: Modifier) {
    val colors = MaterialTheme.colorScheme
    val border by animateColorAsState(
        when {
            active -> colors.primary
            digit != null -> colors.outline
            else -> colors.outlineVariant
        },
        tween(180),
        label = "pin-cell-border",
    )
    Box(
        modifier = modifier
            .height(56.dp)
            .background(colors.surfaceContainerHighest, MaterialTheme.shapes.medium)
            .border(if (active) 2.dp else 1.dp, border, MaterialTheme.shapes.medium),
        contentAlignment = Alignment.Center,
    ) {
        Text(digit?.toString().orEmpty(), style = MaterialTheme.typography.headlineSmall)
    }
}
