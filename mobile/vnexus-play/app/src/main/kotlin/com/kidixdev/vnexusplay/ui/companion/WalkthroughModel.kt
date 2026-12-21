package com.kidixdev.vnexusplay.ui.companion

import android.content.Context
import android.util.LruCache
import androidx.core.content.edit
import org.json.JSONObject

data class WalkSpan(val text: String, val bold: Boolean, val tone: String?, val href: String?)

sealed interface WalkLine {
    /** `choice` numbers tickable lines across the page, matching the desktop reader. */
    data class Text(val spans: List<WalkSpan>, val choice: Int?) : WalkLine
    data object Gap : WalkLine
    data object Rule : WalkLine
}

data class WalkCell(val header: Boolean, val centered: Boolean, val colSpan: Int, val lines: List<WalkLine>)

data class WalkPage(val url: String, val title: String, val rows: List<List<WalkCell>>)

fun parseWalkthroughPage(json: JSONObject): WalkPage {
    var choices = 0
    val rows = mutableListOf<List<WalkCell>>()
    val tables = json.getJSONArray("tables")
    for (t in 0 until tables.length()) {
        val tableRows = tables.getJSONObject(t).getJSONArray("rows")
        for (r in 0 until tableRows.length()) {
            val cells = tableRows.getJSONArray(r)
            rows += (0 until cells.length()).map { c ->
                val cell = cells.getJSONObject(c)
                val lines = cell.getJSONArray("lines")
                WalkCell(
                    header = cell.optBoolean("header"),
                    centered = cell.optBoolean("centered"),
                    colSpan = cell.optInt("colSpan", 1).coerceAtLeast(1),
                    lines = (0 until lines.length()).map { l ->
                        val line = lines.getJSONObject(l)
                        when (line.optString("kind")) {
                            "gap" -> WalkLine.Gap
                            "rule" -> WalkLine.Rule
                            else -> {
                                val spans = line.getJSONArray("spans")
                                WalkLine.Text(
                                    spans = (0 until spans.length()).map { s ->
                                        val span = spans.getJSONObject(s)
                                        WalkSpan(span.optString("text"), span.optBoolean("bold"), span.stringOrNull("tone"), span.stringOrNull("href"))
                                    },
                                    choice = if (line.optBoolean("choice")) choices++ else null,
                                )
                            }
                        }
                    },
                )
            }
        }
        if (t < tables.length() - 1) rows += emptyList<WalkCell>()
    }
    return WalkPage(json.optString("url"), json.optString("title"), rows)
}

val walkthroughLanguages = listOf(
    "" to "Original (Japanese)",
    "en" to "English",
    "zh" to "Simplified Chinese",
    "cht" to "Traditional Chinese",
    "ko" to "Korean",
    "ru" to "Russian",
    "es" to "Spanish",
    "fr" to "French",
    "de" to "German",
    "it" to "Italian",
    "pt" to "Portuguese",
    "pt-br" to "Brazilian Portuguese",
    "vi" to "Vietnamese",
    "th" to "Thai",
    "id" to "Indonesian",
    "ms" to "Malay",
    "tr" to "Turkish",
    "pl" to "Polish",
    "uk" to "Ukrainian",
    "ar" to "Arabic",
    "nl" to "Dutch",
    "sv" to "Swedish",
    "cs" to "Czech",
    "hu" to "Hungarian",
    "la" to "Latin",
)

class WalkthroughStore(context: Context) {
    private val ticks = context.getSharedPreferences("walkthrough_ticks", Context.MODE_PRIVATE)
    private val settings = context.getSharedPreferences("walkthrough", Context.MODE_PRIVATE)
    private val found = LruCache<String, String>(64)
    private val pages = LruCache<String, WalkPage>(32)
    private val histories = LruCache<String, List<String>>(64)

    var language: String
        get() = settings.getString("language", "").orEmpty().takeIf { code -> walkthroughLanguages.any { it.first == code } }.orEmpty()
        set(value) = settings.edit { putString("language", value) }

    fun ticks(url: String): Set<Int> =
        ticks.getStringSet(url, emptySet()).orEmpty().mapNotNullTo(HashSet()) { it.toIntOrNull() }

    fun setTicks(url: String, checked: Set<Int>) = ticks.edit { putStringSet(url, checked.mapTo(HashSet()) { it.toString() }) }

    fun found(gameId: String): String? = found.get(gameId)

    fun setFound(gameId: String, url: String?) {
        found.put(gameId, url.orEmpty())
    }

    fun page(url: String, language: String): WalkPage? = pages.get("$language $url")

    fun setPage(url: String, language: String, page: WalkPage) {
        pages.put("$language $url", page)
    }

    fun history(gameId: String): List<String> = histories.get(gameId).orEmpty()

    fun setHistory(gameId: String, history: List<String>) {
        histories.put(gameId, history)
    }
}
