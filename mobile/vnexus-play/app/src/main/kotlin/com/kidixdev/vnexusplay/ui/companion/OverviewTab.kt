package com.kidixdev.vnexusplay.ui.companion

import androidx.annotation.DrawableRes
import androidx.compose.animation.animateContentSize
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
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.kidixdev.vnexusplay.R
import com.kidixdev.vnexusplay.ui.components.PanelCard
import com.kidixdev.vnexusplay.ui.components.TagPill
import com.kidixdev.vnexusplay.ui.components.VndbText
import com.kidixdev.vnexusplay.ui.theme.VNexusBlueInk
import com.kidixdev.vnexusplay.ui.theme.VNexusBlueWash
import com.kidixdev.vnexusplay.ui.theme.tabular

private const val INITIAL_TAG_LIMIT = 10

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun OverviewTab(
    game: GameInfo,
    overview: VndbOverview?,
    onWalkthrough: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = MaterialTheme.colorScheme
    val uriHandler = LocalUriHandler.current
    val tags = remember(game.customTags, game.remoteTags) { game.allTags }
    var expandTags by remember(game.id) { mutableStateOf(false) }

    Column(modifier = modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(14.dp)) {
        // Description Card
        PanelCard(modifier = Modifier.fillMaxWidth()) {
            SectionTitle("Description")
            Spacer(Modifier.height(10.dp))
            if (game.description.isNotBlank()) {
                VndbText(
                    text = game.description,
                    style = MaterialTheme.typography.bodyMedium,
                    color = colors.onSurfaceVariant,
                )
            } else {
                Text(
                    text = "No description available.",
                    style = MaterialTheme.typography.bodyMedium,
                    color = colors.onSurfaceVariant.copy(alpha = 0.7f),
                )
            }
        }

        // Game Information Card (matches desktop OverviewTab)
        PanelCard(modifier = Modifier.fillMaxWidth()) {
            SectionTitle("Game Information")
            Spacer(Modifier.height(12.dp))
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                InfoRow(
                    icon = R.drawable.ic_person,
                    label = "Developer",
                    value = game.developer.ifBlank { "Unknown" },
                )
                HorizontalDivider(color = colors.outlineVariant.copy(alpha = 0.6f))
                InfoRow(
                    icon = R.drawable.ic_calendar,
                    label = "Release Date",
                    value = formatReleaseDate(game.releaseDate),
                )
                HorizontalDivider(color = colors.outlineVariant.copy(alpha = 0.6f))
                InfoRow(
                    icon = R.drawable.ic_clock,
                    label = "Playtime",
                    value = playtimeLabel(game.playtimeSecs),
                    tabular = true,
                )
                HorizontalDivider(color = colors.outlineVariant.copy(alpha = 0.6f))
                InfoRow(
                    icon = R.drawable.ic_calendar,
                    label = "Last Played",
                    value = formatLastPlayed(game.lastPlayedAt),
                )
                HorizontalDivider(color = colors.outlineVariant.copy(alpha = 0.6f))
                InfoRow(
                    icon = R.drawable.ic_storage,
                    label = "Install Size",
                    value = formatBytes(game.installSizeBytes),
                    tabular = true,
                )
                if (game.steam || game.launchInJapanese) {
                    HorizontalDivider(color = colors.outlineVariant.copy(alpha = 0.6f))
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        if (game.steam) {
                            TagPill(
                                text = "Steam Game",
                                icon = R.drawable.ic_gamepad,
                                containerColor = VNexusBlueWash,
                                contentColor = VNexusBlueInk,
                                borderColor = colors.primary.copy(alpha = 0.35f),
                            )
                        }
                        if (game.launchInJapanese) {
                            TagPill(
                                text = "Japanese Locale",
                                icon = R.drawable.ic_language,
                                containerColor = colors.surfaceContainerHigh,
                                contentColor = colors.onSurface,
                                borderColor = colors.outlineVariant,
                            )
                        }
                    }
                }
            }
        }

        // Tags Card
        PanelCard(modifier = Modifier.fillMaxWidth().animateContentSize()) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                SectionTitle("Tags")
                if (tags.isNotEmpty()) {
                    Text(
                        text = "${tags.size}",
                        style = MaterialTheme.typography.labelMedium.tabular(),
                        color = colors.onSurfaceVariant,
                    )
                }
            }
            Spacer(Modifier.height(10.dp))
            if (tags.isNotEmpty()) {
                val visible = if (expandTags) tags else tags.take(INITIAL_TAG_LIMIT)
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                    itemVerticalAlignment = Alignment.CenterVertically,
                ) {
                    visible.forEach { tag ->
                        TagPill(text = tag)
                    }
                    if (!expandTags && tags.size > INITIAL_TAG_LIMIT) {
                        Box(
                            modifier = Modifier
                                .clip(CircleShape)
                                .background(VNexusBlueWash)
                                .border(1.dp, colors.primary.copy(alpha = 0.35f), CircleShape)
                                .clickable { expandTags = true }
                                .padding(horizontal = 10.dp, vertical = 5.dp),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = "+${tags.size - INITIAL_TAG_LIMIT} more",
                                style = MaterialTheme.typography.labelMedium.tabular(),
                                color = VNexusBlueInk,
                            )
                        }
                    }
                }
                if (expandTags && tags.size > INITIAL_TAG_LIMIT) {
                    TextButton(
                        onClick = { expandTags = false },
                        contentPadding = PaddingValues(horizontal = 4.dp, vertical = 0.dp),
                    ) {
                        Text("Show less", style = MaterialTheme.typography.labelMedium)
                    }
                }
            } else {
                Text(
                    text = "No tags available.",
                    style = MaterialTheme.typography.bodyMedium,
                    color = colors.onSurfaceVariant.copy(alpha = 0.7f),
                )
            }
        }

        // External Resources Card
        PanelCard(modifier = Modifier.fillMaxWidth()) {
            SectionTitle("Resources & Links")
            Spacer(Modifier.height(12.dp))
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                ResourceButton(
                    icon = R.drawable.ic_book,
                    label = "View Walkthrough",
                    onClick = onWalkthrough,
                )
                if (!game.vndbId.isNullOrBlank()) {
                    ResourceButton(
                        icon = R.drawable.ic_open_external,
                        label = "View on VNDB (${game.vndbId})",
                        onClick = { runCatching { uriHandler.openUri("https://vndb.org/${game.vndbId}") } },
                    )
                }
                overview?.externalLinks?.forEach { link ->
                    ResourceButton(
                        icon = R.drawable.ic_open_external,
                        label = link.label,
                        onClick = { runCatching { uriHandler.openUri(link.url) } },
                    )
                }
            }
        }
    }
}

@Composable
private fun SectionTitle(title: String) {
    Text(
        text = title,
        style = MaterialTheme.typography.titleMedium,
        color = MaterialTheme.colorScheme.onSurface,
    )
}

@Composable
private fun InfoRow(
    @DrawableRes icon: Int,
    label: String,
    value: String,
    tabular: Boolean = false,
) {
    val colors = MaterialTheme.colorScheme
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Icon(
            painterResource(icon),
            contentDescription = null,
            tint = colors.onSurfaceVariant,
            modifier = Modifier.size(18.dp),
        )
        Text(
            text = label,
            style = MaterialTheme.typography.bodyMedium,
            color = colors.onSurfaceVariant,
            modifier = Modifier.weight(1f),
        )
        Text(
            text = value,
            style = if (tabular) MaterialTheme.typography.bodyMedium.tabular() else MaterialTheme.typography.bodyMedium,
            color = colors.onSurface,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

@Composable
private fun ResourceButton(
    @DrawableRes icon: Int,
    label: String,
    onClick: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    OutlinedButton(
        onClick = onClick,
        modifier = Modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.medium,
        border = BorderStroke(1.dp, colors.outlineVariant),
        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 11.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                painterResource(icon),
                contentDescription = null,
                tint = colors.primary,
                modifier = Modifier.size(18.dp),
            )
            Spacer(Modifier.width(10.dp))
            Text(
                text = label,
                style = MaterialTheme.typography.labelLarge,
                color = colors.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
        }
    }
}
