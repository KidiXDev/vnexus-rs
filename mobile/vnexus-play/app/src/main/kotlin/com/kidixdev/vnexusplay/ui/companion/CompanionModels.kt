package com.kidixdev.vnexusplay.ui.companion

import org.json.JSONObject

data class GameItem(
    val id: String,
    val title: String,
    val coverKey: String?,
    val running: Boolean,
    val playtimeSecs: Long,
)

data class GameInfo(
    val id: String,
    val title: String,
    val developer: String,
    val description: String,
    val coverKey: String?,
    val playtimeSecs: Long,
    val running: Boolean,
    val missing: Boolean,
    val steam: Boolean,
)

enum class LibrarySort(val label: String, val key: String, val direction: String) {
    LastPlayed("Last Played", "lastPlayed", "desc"),
    Title("Title", "title", "asc"),
    Playtime("Playtime", "playtime", "desc"),
    DateAdded("Date Added", "dateAdded", "desc"),
}

fun JSONObject.stringOrNull(key: String): String? = if (isNull(key)) null else optString(key)

fun JSONObject.toGameItem() = GameItem(
    id = getString("id"),
    title = optString("title"),
    coverKey = stringOrNull("coverKey"),
    running = optBoolean("running"),
    playtimeSecs = optLong("playtimeSecs"),
)

fun JSONObject.toGameInfo() = GameInfo(
    id = getString("id"),
    title = optString("title"),
    developer = optString("developer"),
    description = optString("description"),
    coverKey = stringOrNull("coverKey"),
    playtimeSecs = optLong("playtimeSecs"),
    running = optBoolean("running"),
    missing = optBoolean("missing"),
    steam = optBoolean("steam"),
)

fun playtimeLabel(seconds: Long): String {
    val hours = seconds / 3600
    val minutes = seconds % 3600 / 60
    return when {
        seconds < 60 -> "Not played"
        hours == 0L -> "${minutes}m"
        else -> "${hours}h ${minutes}m"
    }
}

/** Appends a page, dropping games already listed so a shifted page never shows a game twice. */
fun appendPage(current: List<GameItem>, page: List<GameItem>): List<GameItem> {
    val seen = current.mapTo(HashSet()) { it.id }
    return current + page.filter { seen.add(it.id) }
}
