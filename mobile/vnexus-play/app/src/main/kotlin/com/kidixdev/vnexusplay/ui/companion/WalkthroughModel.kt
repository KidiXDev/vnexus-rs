package com.kidixdev.vnexusplay.ui.companion

import android.content.Context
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

/** Ticked choices per walkthrough page, kept on the phone. */
class WalkthroughTicks(context: Context) {
    private val prefs = context.getSharedPreferences("walkthrough_ticks", Context.MODE_PRIVATE)

    fun get(url: String): Set<Int> =
        prefs.getStringSet(url, emptySet()).orEmpty().mapNotNullTo(HashSet()) { it.toIntOrNull() }

    fun set(url: String, ticks: Set<Int>) = prefs.edit { putStringSet(url, ticks.mapTo(HashSet()) { it.toString() }) }
}
