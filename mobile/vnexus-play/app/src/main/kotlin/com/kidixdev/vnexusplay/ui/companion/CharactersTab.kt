package com.kidixdev.vnexusplay.ui.companion

import androidx.annotation.DrawableRes
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.animateContentSize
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
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.stream.AppCallException
import com.kidixdev.vnexusplay.ui.components.EmptyStateView
import com.kidixdev.vnexusplay.ui.components.ErrorStateView
import com.kidixdev.vnexusplay.ui.components.PanelCard
import com.kidixdev.vnexusplay.ui.components.RemoteImage
import com.kidixdev.vnexusplay.ui.components.ShimmerBox
import com.kidixdev.vnexusplay.ui.components.ShimmerState
import com.kidixdev.vnexusplay.ui.components.TagPill
import com.kidixdev.vnexusplay.ui.components.VndbText
import com.kidixdev.vnexusplay.ui.components.rememberShimmerState
import com.kidixdev.vnexusplay.ui.theme.AmberWarning
import com.kidixdev.vnexusplay.ui.theme.FavoriteRed
import com.kidixdev.vnexusplay.ui.theme.RoleAppearsColor
import com.kidixdev.vnexusplay.ui.theme.RoleMainColor
import com.kidixdev.vnexusplay.ui.theme.RoleProtagonistColor
import com.kidixdev.vnexusplay.ui.theme.RoleSideColor
import com.kidixdev.vnexusplay.ui.theme.SpoilerPink
import com.kidixdev.vnexusplay.ui.theme.VNexusBlueInk
import com.kidixdev.vnexusplay.ui.theme.VNexusBlueWash
import com.kidixdev.vnexusplay.ui.theme.tabular
import org.json.JSONObject
import kotlin.coroutines.cancellation.CancellationException

private const val TRAIT_LIMIT = 5
private val ROLE_ORDER = listOf("main", "primary", "side", "appears")
private val PREFERRED_TRAIT_GROUPS = listOf("Hair", "Eyes", "Body", "Clothes", "Items", "Personality", "Role")
private val LAST_TRAIT_GROUPS = listOf("Engages in", "Subject of", "Engages in (Sexual)", "Subject of (Sexual)")

private data class RoleStyle(val label: String, @DrawableRes val icon: Int, val color: Color)

private fun roleStyle(role: String): RoleStyle = when (role) {
    "main" -> RoleStyle("Protagonist", R.drawable.ic_person, RoleProtagonistColor)
    "primary" -> RoleStyle("Main Character", R.drawable.ic_heart_filled, RoleMainColor)
    "side" -> RoleStyle("Side Character", R.drawable.ic_group, RoleSideColor)
    else -> RoleStyle("Makes an Appearance", R.drawable.ic_star, RoleAppearsColor)
}

private fun normalizedRole(role: String): String = if (role in ROLE_ORDER) role else "appears"

sealed interface CharactersState {
    data object Idle : CharactersState
    data object Loading : CharactersState
    data class Ready(val items: List<VndbCharacter>) : CharactersState
    data object Unsupported : CharactersState
    data class Failed(val message: String) : CharactersState
}

@Composable
fun CharactersTab(
    vndbId: String?,
    content: VndbContentConfig,
    state: CharactersState,
    refreshing: Boolean,
    onLoad: (refresh: Boolean) -> Unit,
    cachedRemoteImage: (String, Int) -> ImageBitmap?,
    loadRemoteImage: suspend (String, Int) -> ImageBitmap?,
    modifier: Modifier = Modifier,
) {
    var spoiler by remember(vndbId, content.spoiler) { mutableStateOf(SpoilerLevel.fromKey(content.spoiler)) }
    var selectedCharacter by remember(vndbId) { mutableStateOf<VndbCharacter?>(null) }

    LaunchedEffect(vndbId, state) {
        if (!vndbId.isNullOrBlank() && state is CharactersState.Idle) {
            onLoad(false)
        }
    }

    if (vndbId.isNullOrBlank()) {
        EmptyStateView(
            icon = R.drawable.ic_person,
            title = "Not linked to VNDB",
            subtitle = "Link this game to VNDB in VNexus on your PC to browse characters.",
            modifier = modifier,
        )
        return
    }

    when (state) {
        CharactersState.Idle, CharactersState.Loading -> CharactersSkeleton(modifier)
        CharactersState.Unsupported -> EmptyStateView(
            icon = R.drawable.ic_person,
            title = "PC update needed",
            subtitle = "Update VNexus on your PC to view VNDB characters in VNexus Play.",
            modifier = modifier,
        )
        is CharactersState.Failed -> ErrorStateView(
            title = "Couldn't load characters",
            message = state.message,
            onRetry = { onLoad(false) },
            modifier = modifier,
        )
        is CharactersState.Ready -> {
            val visible = remember(state.items, spoiler) {
                state.items.filter { it.spoiler <= spoiler.maxLevel }
            }
            val groups = remember(visible) {
                ROLE_ORDER.mapNotNull { role ->
                    val members = visible
                        .filter { normalizedRole(it.role) == role }
                        .sortedBy { it.name.lowercase() }
                    if (members.isEmpty()) null else role to members
                }
            }

            Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(18.dp)) {
                // Header toolbar: total count + Refresh + Spoiler selector
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = "${visible.size} character${if (visible.size == 1) "" else "s"}",
                        style = MaterialTheme.typography.labelMedium.tabular(),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        RefreshCharactersButton(refreshing = refreshing, onClick = { onLoad(true) })
                        SpoilerSelector(value = spoiler, onChange = { spoiler = it })
                    }
                }

                if (groups.isEmpty()) {
                    EmptyStateView(
                        icon = R.drawable.ic_person,
                        title = "No characters shown",
                        subtitle = if (state.items.isEmpty()) {
                            "VNDB doesn't have characters listed for this game yet."
                        } else {
                            "No characters match your current spoiler filter."
                        },
                        actionLabel = if (state.items.isNotEmpty() && spoiler != SpoilerLevel.Major) "Show Spoilers" else null,
                        onAction = if (state.items.isNotEmpty() && spoiler != SpoilerLevel.Major) ({ spoiler = SpoilerLevel.Major }) else null,
                    )
                } else {
                    groups.forEachIndexed { groupIndex, (role, members) ->
                        val style = roleStyle(role)
                        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                TagPill(
                                    text = style.label,
                                    icon = style.icon,
                                    containerColor = style.color.copy(alpha = 0.16f),
                                    contentColor = style.color,
                                    borderColor = style.color.copy(alpha = 0.35f),
                                )
                                Text(
                                    text = "${members.size}",
                                    style = MaterialTheme.typography.labelMedium.tabular(),
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }

                            val rows = remember(members) { members.chunked(3) }
                            rows.forEach { triplet ->
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                                ) {
                                    triplet.forEach { character ->
                                        CharacterCard(
                                            character = character,
                                            content = content,
                                            cachedRemoteImage = cachedRemoteImage,
                                            loadRemoteImage = loadRemoteImage,
                                            onClick = { selectedCharacter = character },
                                            modifier = Modifier.weight(1f),
                                        )
                                    }
                                    repeat(3 - triplet.size) {
                                        Spacer(Modifier.weight(1f))
                                    }
                                }
                            }
                        }
                        if (groupIndex < groups.lastIndex) {
                            HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.6f))
                        }
                    }
                }
            }

            selectedCharacter?.let { active ->
                CharacterDetailSheet(
                    character = active,
                    allCharacters = state.items,
                    spoiler = spoiler,
                    content = content,
                    cachedRemoteImage = cachedRemoteImage,
                    loadRemoteImage = loadRemoteImage,
                    onSelectCharacter = { selectedCharacter = it },
                    onDismiss = { selectedCharacter = null },
                )
            }
        }
    }
}

@Composable
private fun CharacterCard(
    character: VndbCharacter,
    content: VndbContentConfig,
    cachedRemoteImage: (String, Int) -> ImageBitmap?,
    loadRemoteImage: suspend (String, Int) -> ImageBitmap?,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val shape = RoundedCornerShape(12.dp)
    val allowedImage = character.image?.takeIf { content.imageAllowed(it) }

    Surface(
        onClick = onClick,
        modifier = modifier,
        shape = shape,
        color = colors.surfaceContainer,
        border = BorderStroke(1.dp, colors.outlineVariant),
    ) {
        Column {
            RemoteImage(
                url = allowedImage?.previewUrl(),
                load = loadRemoteImage,
                cached = cachedRemoteImage,
                maxDimension = 480,
                blurDp = allowedImage?.let { content.imageBlurDp(it).dp } ?: 0.dp,
                fallbackIcon = R.drawable.ic_person,
                contentDescription = character.name,
                modifier = Modifier.fillMaxWidth().aspectRatio(4f / 5f),
            )
            Text(
                text = character.name,
                style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
                color = colors.onSurface,
                textAlign = TextAlign.Center,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 9.dp),
            )
        }
    }
}

@Composable
private fun RefreshCharactersButton(refreshing: Boolean, onClick: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    val angle = if (refreshing) {
        val anim by rememberInfiniteTransition(label = "char-refresh").animateFloat(
            initialValue = 0f,
            targetValue = 360f,
            animationSpec = infiniteRepeatable(tween(900, easing = LinearEasing), RepeatMode.Restart),
            label = "char-refresh-angle",
        )
        anim
    } else {
        0f
    }
    Surface(
        onClick = onClick,
        enabled = !refreshing,
        shape = MaterialTheme.shapes.small,
        color = colors.surfaceContainer,
        border = BorderStroke(1.dp, colors.outlineVariant),
    ) {
        Box(Modifier.size(34.dp), contentAlignment = Alignment.Center) {
            Icon(
                painterResource(R.drawable.ic_refresh),
                contentDescription = "Refresh characters",
                tint = if (refreshing) colors.primary else colors.onSurfaceVariant,
                modifier = Modifier.size(16.dp).rotate(angle),
            )
        }
    }
}

@Composable
private fun SpoilerSelector(value: SpoilerLevel, onChange: (SpoilerLevel) -> Unit) {
    val colors = MaterialTheme.colorScheme
    var open by remember { mutableStateOf(false) }
    val isMajor = value == SpoilerLevel.Major
    val tint = if (isMajor) FavoriteRed else colors.onSurface
    val border = if (isMajor) FavoriteRed.copy(alpha = 0.45f) else colors.outlineVariant

    Box {
        Surface(
            onClick = { open = true },
            shape = MaterialTheme.shapes.small,
            color = if (isMajor) FavoriteRed.copy(alpha = 0.12f) else colors.surfaceContainer,
            border = BorderStroke(1.dp, border),
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Icon(
                    painterResource(if (value == SpoilerLevel.None) R.drawable.ic_eye_off else R.drawable.ic_eye),
                    contentDescription = null,
                    tint = tint,
                    modifier = Modifier.size(15.dp),
                )
                Text(value.label, style = MaterialTheme.typography.labelMedium, color = tint)
            }
        }
        DropdownMenu(
            expanded = open,
            onDismissRequest = { open = false },
            shape = MaterialTheme.shapes.medium,
            containerColor = colors.surfaceContainerHigh,
        ) {
            SpoilerLevel.entries.forEach { option ->
                val optionMajor = option == SpoilerLevel.Major
                val selected = option == value
                DropdownMenuItem(
                    text = {
                        Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                            Text(
                                text = option.label,
                                style = MaterialTheme.typography.labelLarge,
                                color = if (optionMajor) FavoriteRed else colors.onSurface,
                            )
                            Text(
                                text = option.description,
                                style = MaterialTheme.typography.labelSmall,
                                color = colors.onSurfaceVariant,
                            )
                        }
                    },
                    trailingIcon = if (selected) {
                        {
                            Icon(
                                painterResource(R.drawable.ic_check),
                                contentDescription = null,
                                tint = if (optionMajor) FavoriteRed else colors.primary,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                    } else {
                        null
                    },
                    onClick = {
                        open = false
                        onChange(option)
                    },
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
private fun CharacterDetailSheet(
    character: VndbCharacter,
    allCharacters: List<VndbCharacter>,
    spoiler: SpoilerLevel,
    content: VndbContentConfig,
    cachedRemoteImage: (String, Int) -> ImageBitmap?,
    loadRemoteImage: suspend (String, Int) -> ImageBitmap?,
    onSelectCharacter: (VndbCharacter) -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        containerColor = colors.surfaceContainerLow,
        contentColor = colors.onSurface,
    ) {
        AnimatedContent(
            targetState = character,
            transitionSpec = { fadeIn(tween(220)) togetherWith fadeOut(tween(140)) },
            label = "character-sheet-content",
        ) { current ->
            val allowedImage = current.image?.takeIf { content.imageAllowed(it) }
            val role = roleStyle(normalizedRole(current.role))
            val gender = (current.gender ?: current.sex).orEmpty()
            val birthday = current.birthday?.takeIf { it.size == 2 }?.let { "${it[0]}/${it[1]}" } ?: "Unknown"
            val measurements = current.measurements?.takeIf { it.size == 3 }

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 20.dp)
                    .padding(bottom = 32.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                // Header: Portrait + Name + Original Name + Role
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.Top,
                ) {
                    RemoteImage(
                        url = allowedImage?.url,
                        load = loadRemoteImage,
                        cached = cachedRemoteImage,
                        maxDimension = 960,
                        blurDp = allowedImage?.let { content.imageBlurDp(it).dp } ?: 0.dp,
                        fallbackIcon = R.drawable.ic_person,
                        contentDescription = current.name,
                        modifier = Modifier
                            .width(112.dp)
                            .aspectRatio(4f / 5f)
                            .clip(MaterialTheme.shapes.large)
                            .border(1.dp, colors.outlineVariant, MaterialTheme.shapes.large),
                    )
                    Column(
                        modifier = Modifier.weight(1f),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            Text(
                                text = current.name,
                                style = MaterialTheme.typography.titleLarge,
                                color = colors.onSurface,
                                modifier = Modifier.weight(1f, fill = false),
                            )
                            val symbol = when {
                                gender.startsWith("m", ignoreCase = true) -> "♂"
                                gender.startsWith("f", ignoreCase = true) -> "♀"
                                else -> null
                            }
                            if (symbol != null) {
                                Text(
                                    text = symbol,
                                    style = MaterialTheme.typography.titleMedium,
                                    color = if (symbol == "♂") RoleProtagonistColor else SpoilerPink,
                                )
                            }
                        }
                        if (!current.originalName.isNullOrBlank()) {
                            Text(
                                text = current.originalName,
                                style = MaterialTheme.typography.bodySmall,
                                color = colors.onSurfaceVariant,
                            )
                        }
                        TagPill(
                            text = role.label,
                            icon = role.icon,
                            containerColor = role.color.copy(alpha = 0.16f),
                            contentColor = role.color,
                            borderColor = role.color.copy(alpha = 0.35f),
                        )
                    }
                }

                // Voiced By Card
                PanelCard(
                    modifier = Modifier.fillMaxWidth(),
                    contentPadding = PaddingValues(14.dp),
                ) {
                    Text(
                        text = "Voiced By",
                        style = MaterialTheme.typography.labelMedium,
                        color = colors.onSurfaceVariant,
                    )
                    Spacer(Modifier.height(6.dp))
                    if (current.voiceActors.isNotEmpty()) {
                        Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            current.voiceActors.forEach { actor ->
                                Text(
                                    text = if (!actor.note.isNullOrBlank()) "${actor.name} (${actor.note})" else actor.name,
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = colors.onSurface,
                                )
                            }
                        }
                    } else {
                        Text(
                            text = "Not voiced",
                            style = MaterialTheme.typography.bodyMedium.copy(fontStyle = FontStyle.Italic),
                            color = colors.onSurfaceVariant.copy(alpha = 0.7f),
                        )
                    }
                }

                // Facts 2-column grid (Age, Height, Weight, Birthday, Blood Type, Gender)
                val facts = listOf(
                    "Age" to (current.age?.toString() ?: "Unknown"),
                    "Height" to (current.height?.let { "${it} cm" } ?: "—"),
                    "Weight" to (current.weight?.let { "${it} kg" } ?: "—"),
                    "Birthday" to birthday,
                    "Blood Type" to (current.bloodType?.uppercase() ?: "—"),
                    "Gender" to (gender.replaceFirstChar { it.uppercase() }.ifBlank { "—" }),
                )
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    facts.chunked(2).forEach { pair ->
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            pair.forEach { (label, value) ->
                                FactCell(label = label, value = value, modifier = Modifier.weight(1f))
                            }
                        }
                    }
                }

                // Measurements (Bust / Waist / Hips)
                if (measurements != null) {
                    PanelCard(
                        modifier = Modifier.fillMaxWidth(),
                        contentPadding = PaddingValues(14.dp),
                    ) {
                        Text("Measurements", style = MaterialTheme.typography.labelMedium, color = colors.onSurfaceVariant)
                        Spacer(Modifier.height(8.dp))
                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            MeasurementChip("Bust", measurements[0], Modifier.weight(1f))
                            MeasurementChip("Waist", measurements[1], Modifier.weight(1f))
                            MeasurementChip("Hips", measurements[2], Modifier.weight(1f))
                        }
                    }
                }

                // About section with interactive VndbText (including character links!)
                PanelCard(
                    modifier = Modifier.fillMaxWidth(),
                    contentPadding = PaddingValues(14.dp),
                ) {
                    Text("About", style = MaterialTheme.typography.titleSmall, color = colors.onSurface)
                    Spacer(Modifier.height(8.dp))
                    if (current.description.isNotBlank()) {
                        VndbText(
                            text = current.description,
                            style = MaterialTheme.typography.bodyMedium,
                            color = colors.onSurfaceVariant,
                            onCharacter = { targetId ->
                                allCharacters.firstOrNull { it.vndbId.equals(targetId, ignoreCase = true) }
                                    ?.let(onSelectCharacter)
                            },
                        )
                    } else {
                        Text(
                            text = "No description available.",
                            style = MaterialTheme.typography.bodyMedium.copy(fontStyle = FontStyle.Italic),
                            color = colors.onSurfaceVariant.copy(alpha = 0.7f),
                        )
                    }
                }

                // Traits grouped by category
                if (current.traits.isNotEmpty()) {
                    CharacterTraitsSection(
                        traits = current.traits,
                        spoiler = spoiler,
                        content = content,
                    )
                }
            }
        }
    }
}

@Composable
private fun FactCell(label: String, value: String, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    Surface(
        modifier = modifier,
        shape = MaterialTheme.shapes.medium,
        color = colors.surfaceContainer,
        border = BorderStroke(1.dp, colors.outlineVariant),
    ) {
        Column(Modifier.padding(horizontal = 12.dp, vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(label, style = MaterialTheme.typography.labelSmall, color = colors.onSurfaceVariant)
            Text(
                text = value,
                style = MaterialTheme.typography.bodyMedium.tabular().copy(fontWeight = FontWeight.Medium),
                color = colors.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun MeasurementChip(label: String, cm: Int, modifier: Modifier = Modifier) {
    val colors = MaterialTheme.colorScheme
    Surface(
        modifier = modifier,
        shape = MaterialTheme.shapes.small,
        color = colors.surfaceContainerHigh,
        border = BorderStroke(1.dp, colors.outlineVariant),
    ) {
        Column(
            modifier = Modifier.padding(vertical = 8.dp, horizontal = 8.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Text(label, style = MaterialTheme.typography.labelSmall, color = colors.onSurfaceVariant)
            Text("${cm} cm", style = MaterialTheme.typography.labelLarge.tabular(), color = colors.onSurface)
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun CharacterTraitsSection(
    traits: List<VndbTrait>,
    spoiler: SpoilerLevel,
    content: VndbContentConfig,
) {
    val colors = MaterialTheme.colorScheme
    val expanded = remember(traits) { mutableStateMapOf<String, Boolean>() }

    val grouped = remember(traits, spoiler, content.explicit) {
        val map = linkedMapOf<String, MutableList<VndbTrait>>()
        traits.forEach { trait ->
            if (trait.spoiler <= spoiler.maxLevel) {
                val group = trait.groupName ?: "Other"
                if (group.contains("(Sexual)") && content.explicit != "explicit") return@forEach
                map.getOrPut(group) { mutableListOf() }.add(trait)
            }
        }
        val middle = map.keys.filter { it !in PREFERRED_TRAIT_GROUPS && it !in LAST_TRAIT_GROUPS }.sorted()
        val orderedKeys = PREFERRED_TRAIT_GROUPS.filter { it in map } + middle + LAST_TRAIT_GROUPS.filter { it in map }
        orderedKeys.map { key -> key to map.getValue(key).sortedBy { it.name.lowercase() } }
    }

    if (grouped.isEmpty()) return

    PanelCard(
        modifier = Modifier.fillMaxWidth().animateContentSize(),
        contentPadding = PaddingValues(14.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Icon(painterResource(R.drawable.ic_star), contentDescription = null, tint = colors.primary, modifier = Modifier.size(18.dp))
            Text("Traits", style = MaterialTheme.typography.titleSmall, color = colors.onSurface)
        }
        Spacer(Modifier.height(12.dp))
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            grouped.forEach { (group, list) ->
                val isExpanded = expanded[group] == true
                val shown = if (isExpanded) list else list.take(TRAIT_LIMIT)
                Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(group, style = MaterialTheme.typography.labelMedium, color = colors.onSurfaceVariant)
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                        itemVerticalAlignment = Alignment.CenterVertically,
                    ) {
                        shown.forEach { trait ->
                            val (bg, fg, border) = when {
                                trait.spoiler == 2 -> Triple(FavoriteRed.copy(alpha = 0.16f), FavoriteRed, FavoriteRed.copy(alpha = 0.35f))
                                trait.spoiler == 1 -> Triple(AmberWarning.copy(alpha = 0.16f), AmberWarning, AmberWarning.copy(alpha = 0.35f))
                                group.contains("(Sexual)") -> Triple(SpoilerPink.copy(alpha = 0.16f), SpoilerPink, SpoilerPink.copy(alpha = 0.35f))
                                else -> Triple(colors.surfaceContainerHigh, colors.onSurface, colors.outlineVariant)
                            }
                            TagPill(text = trait.name, containerColor = bg, contentColor = fg, borderColor = border)
                        }
                        if (!isExpanded && list.size > TRAIT_LIMIT) {
                            Box(
                                modifier = Modifier
                                    .clip(CircleShape)
                                    .background(VNexusBlueWash)
                                    .border(1.dp, colors.primary.copy(alpha = 0.35f), CircleShape)
                                    .clickable { expanded[group] = true }
                                    .padding(horizontal = 10.dp, vertical = 5.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    text = "+${list.size - TRAIT_LIMIT} more",
                                    style = MaterialTheme.typography.labelMedium.tabular(),
                                    color = VNexusBlueInk,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun CharactersSkeleton(modifier: Modifier = Modifier) {
    val shimmer = rememberShimmerState()
    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(14.dp)) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            ShimmerBox(Modifier.size(width = 110.dp, height = 24.dp), CircleShape, shimmer)
            ShimmerBox(Modifier.size(width = 120.dp, height = 30.dp), RoundedCornerShape(10.dp), shimmer)
        }
        repeat(2) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                repeat(3) {
                    Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        ShimmerBox(Modifier.fillMaxWidth().aspectRatio(4f / 5f), RoundedCornerShape(12.dp), shimmer)
                        ShimmerBox(Modifier.fillMaxWidth(0.75f).height(12.dp).align(Alignment.CenterHorizontally), RoundedCornerShape(6.dp), shimmer)
                    }
                }
            }
        }
    }
}

suspend fun fetchCharacters(
    vndbId: String,
    refresh: Boolean,
    call: suspend (String, Map<String, Any?>, Long) -> JSONObject?,
): CharactersState = try {
    val params = if (refresh) mapOf("vndbId" to vndbId, "refresh" to true) else mapOf("vndbId" to vndbId)
    val result = call("vndb.characters", params, 30_000)
    CharactersState.Ready(result?.toVndbCharacters().orEmpty())
} catch (error: Exception) {
    if (error is CancellationException) throw error
    if (error is AppCallException && error.code == "unsupported") {
        CharactersState.Unsupported
    } else {
        CharactersState.Failed(error.message ?: "Characters couldn't be loaded.")
    }
}
