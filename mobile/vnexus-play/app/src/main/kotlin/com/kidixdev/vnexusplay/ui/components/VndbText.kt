package com.kidixdev.vnexusplay.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withLink
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp

sealed interface VndbNode {
    data class Text(val text: String) : VndbNode
    data class Tag(val name: String, val argument: String?, val children: List<VndbNode>) : VndbNode
}

private val TAG_PATTERN = Regex("""\[(\/)?(b|i|u|s|quote|spoiler|url)(?:=([^\]]+))?\]""", RegexOption.IGNORE_CASE)
private val CHARACTER_LINK_PATTERN = Regex("""^/?(c[1-9]\d*)$""", RegexOption.IGNORE_CASE)

/** Parses VNDB BBCode matching VNexus Desktop's `src/components/VndbText.tsx`. */
fun parseVndbBbCode(value: String): List<VndbNode> {
    class MutableTag(val name: String, val argument: String?, val children: MutableList<VndbNode> = mutableListOf())
    val root = MutableTag("root", null)
    val stack = mutableListOf(root)
    var cursor = 0

    for (match in TAG_PATTERN.findAll(value)) {
        val index = match.range.first
        if (index > cursor) {
            stack.last().children += VndbNode.Text(value.substring(cursor, index))
        }
        val closing = match.groupValues[1].isNotEmpty()
        val tagName = match.groupValues[2].lowercase()
        val argument = match.groupValues[3].ifEmpty { null }
        if (!closing) {
            val tag = MutableTag(tagName, argument)
            stack.add(tag)
        } else if (stack.size > 1 && stack.last().name == tagName) {
            val finished = stack.removeAt(stack.lastIndex)
            stack.last().children += VndbNode.Tag(finished.name, finished.argument, finished.children.toList())
        } else {
            stack.last().children += VndbNode.Text(match.value)
        }
        cursor = match.range.last + 1
    }

    if (cursor < value.length) {
        stack.last().children += VndbNode.Text(value.substring(cursor))
    }

    while (stack.size > 1) {
        val unclosed = stack.removeAt(stack.lastIndex)
        stack.last().children += VndbNode.Tag(unclosed.name, unclosed.argument, unclosed.children.toList())
    }
    return root.children.toList()
}

fun plainVndbText(value: String): String = plainNodes(parseVndbBbCode(value))

private fun plainNodes(nodes: List<VndbNode>): String = buildString {
    nodes.forEach { node ->
        when (node) {
            is VndbNode.Text -> append(node.text)
            is VndbNode.Tag -> append(plainNodes(node.children))
        }
    }
}

private sealed interface VndbBlock {
    data class Inline(val nodes: List<VndbNode>) : VndbBlock
    data class Quote(val nodes: List<VndbNode>) : VndbBlock
}

private fun splitBlocks(nodes: List<VndbNode>): List<VndbBlock> {
    val result = mutableListOf<VndbBlock>()
    val inline = mutableListOf<VndbNode>()
    fun flush() {
        if (inline.isNotEmpty()) {
            result += VndbBlock.Inline(inline.toList())
            inline.clear()
        }
    }
    nodes.forEach { node ->
        if (node is VndbNode.Tag && node.name == "quote") {
            flush()
            result += VndbBlock.Quote(node.children)
        } else {
            inline += node
        }
    }
    flush()
    return result
}

@Composable
fun VndbText(
    text: String,
    modifier: Modifier = Modifier,
    style: TextStyle = MaterialTheme.typography.bodyMedium,
    color: Color = MaterialTheme.colorScheme.onSurfaceVariant,
    onCharacter: ((String) -> Unit)? = null,
) {
    val uriHandler = LocalUriHandler.current
    val colors = MaterialTheme.colorScheme
    val nodes = remember(text) { parseVndbBbCode(text) }
    val blocks = remember(nodes) { splitBlocks(nodes) }
    val revealedSpoilers = remember(text) { mutableStateMapOf<Int, Boolean>() }

    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        var spoilerCounter = 0
        blocks.forEach { block ->
            when (block) {
                is VndbBlock.Inline -> {
                    val annotated = buildInlineText(
                        nodes = block.nodes,
                        linkColor = colors.primary,
                        spoilerBgHidden = colors.surfaceContainerHighest,
                        spoilerBgRevealed = colors.primary.copy(alpha = 0.12f),
                        revealedTextColor = colors.onSurface,
                        revealedSpoilers = revealedSpoilers,
                        nextSpoilerId = { spoilerCounter++ },
                        onCharacter = onCharacter,
                        onOpenUrl = { url -> runCatching { uriHandler.openUri(url) } },
                    )
                    if (annotated.isNotEmpty()) {
                        Text(text = annotated, style = style, color = color)
                    }
                }
                is VndbBlock.Quote -> {
                    val annotated = buildInlineText(
                        nodes = block.nodes,
                        linkColor = colors.primary,
                        spoilerBgHidden = colors.surfaceContainerHighest,
                        spoilerBgRevealed = colors.primary.copy(alpha = 0.12f),
                        revealedTextColor = colors.onSurface,
                        revealedSpoilers = revealedSpoilers,
                        nextSpoilerId = { spoilerCounter++ },
                        onCharacter = onCharacter,
                        onOpenUrl = { url -> runCatching { uriHandler.openUri(url) } },
                    )
                    val accent = colors.primary
                    Text(
                        text = annotated,
                        style = style,
                        color = color,
                        modifier = Modifier
                            .fillMaxWidth()
                            .background(accent.copy(alpha = 0.08f), MaterialTheme.shapes.small)
                            .drawBehind {
                                drawLine(
                                    color = accent,
                                    start = Offset(0f, 0f),
                                    end = Offset(0f, size.height),
                                    strokeWidth = 3.dp.toPx(),
                                )
                            }
                            .padding(horizontal = 12.dp, vertical = 8.dp),
                    )
                }
            }
        }
    }
}

private fun buildInlineText(
    nodes: List<VndbNode>,
    linkColor: Color,
    spoilerBgHidden: Color,
    spoilerBgRevealed: Color,
    revealedTextColor: Color,
    revealedSpoilers: MutableMap<Int, Boolean>,
    nextSpoilerId: () -> Int,
    onCharacter: ((String) -> Unit)?,
    onOpenUrl: (String) -> Unit,
): AnnotatedString = buildAnnotatedString {
    fun appendNodes(list: List<VndbNode>) {
        list.forEach { node ->
            when (node) {
                is VndbNode.Text -> append(node.text)
                is VndbNode.Tag -> when (node.name) {
                    "b" -> withStyle(SpanStyle(fontWeight = FontWeight.Bold)) { appendNodes(node.children) }
                    "i" -> withStyle(SpanStyle(fontStyle = FontStyle.Italic)) { appendNodes(node.children) }
                    "u" -> withStyle(SpanStyle(textDecoration = TextDecoration.Underline)) { appendNodes(node.children) }
                    "s" -> withStyle(SpanStyle(textDecoration = TextDecoration.LineThrough)) { appendNodes(node.children) }
                    "spoiler" -> {
                        val id = nextSpoilerId()
                        val revealed = revealedSpoilers[id] == true
                        val link = LinkAnnotation.Clickable(tag = "spoiler-$id") {
                            revealedSpoilers[id] = !revealed
                        }
                        withLink(link) {
                            if (revealed) {
                                withStyle(SpanStyle(background = spoilerBgRevealed, color = revealedTextColor)) {
                                    appendNodes(node.children)
                                }
                            } else {
                                withStyle(SpanStyle(background = spoilerBgHidden, color = linkColor, fontWeight = FontWeight.Medium)) {
                                    append(" [Tap to reveal spoiler] ")
                                }
                            }
                        }
                    }
                    "url" -> {
                        val destination = (node.argument ?: plainNodes(node.children)).trim()
                        val characterId = CHARACTER_LINK_PATTERN.matchEntire(destination)?.groupValues?.get(1)
                        val linkStyle = TextLinkStyles(
                            SpanStyle(color = linkColor, textDecoration = TextDecoration.Underline),
                        )
                        when {
                            characterId != null && onCharacter != null -> {
                                withLink(LinkAnnotation.Clickable(tag = characterId, styles = linkStyle) { onCharacter(characterId) }) {
                                    appendNodes(node.children)
                                }
                            }
                            destination.startsWith("https://", ignoreCase = true) -> {
                                withLink(LinkAnnotation.Clickable(tag = destination, styles = linkStyle) { onOpenUrl(destination) }) {
                                    appendNodes(node.children)
                                }
                            }
                            else -> appendNodes(node.children)
                        }
                    }
                    else -> appendNodes(node.children)
                }
            }
        }
    }
    appendNodes(nodes)
}
