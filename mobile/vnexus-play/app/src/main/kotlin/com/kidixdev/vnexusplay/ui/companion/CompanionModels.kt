package com.kidixdev.vnexusplay.ui.companion

import org.json.JSONArray
import org.json.JSONObject
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale

data class GameItem(
    val id: String,
    val title: String,
    val developer: String = "",
    val coverKey: String?,
    val running: Boolean,
    val favorite: Boolean = false,
    val steam: Boolean = false,
    val playtimeSecs: Long,
    val lastPlayedAt: Long? = null,
)

data class VndbContentConfig(
    val explicit: String = "explicit",
    val violence: String = "mild",
    val filtered: String = "show",
    val spoiler: String = "none",
) {
    fun explicitLimit(): Int = when (explicit) {
        "safe" -> 0
        "suggestive" -> 1
        else -> 2
    }

    fun violenceLimit(): Int = when (violence) {
        "safe" -> 0
        "mild" -> 1
        else -> 2
    }

    fun imageAllowed(image: VndbImage): Boolean =
        filtered == "show" || (image.sexual <= explicitLimit() && image.violence <= violenceLimit())

    /** Returns blur radius in dp (0 = clear, 8 = mild blur, 16 = strong blur), matching desktop `imageBlur`. */
    fun imageBlurDp(image: VndbImage): Int = when {
        image.sexual > explicitLimit() && image.sexual > 1f -> 16
        image.sexual > explicitLimit() || image.violence > violenceLimit() -> 8
        else -> 0
    }
}

data class GameInfo(
    val id: String,
    val vndbId: String? = null,
    val title: String,
    val alternateTitle: String? = null,
    val developer: String,
    val description: String,
    val releaseDate: String? = null,
    val rating: Float? = null,
    val favorite: Boolean = false,
    val customTags: List<String> = emptyList(),
    val remoteTags: List<String> = emptyList(),
    val platforms: List<String> = emptyList(),
    val installSizeBytes: Long? = null,
    val launchInJapanese: Boolean = false,
    val coverKey: String?,
    val coverLargeKey: String? = null,
    val playtimeSecs: Long,
    val lastPlayedAt: Long? = null,
    val running: Boolean,
    val missing: Boolean,
    val steam: Boolean,
    val walkthroughUrl: String? = null,
    val vndbContent: VndbContentConfig = VndbContentConfig(),
) {
    val allTags: List<String> get() = (customTags + remoteTags).distinct()
}

data class VndbImage(
    val url: String,
    val thumbnailUrl: String?,
    val width: Int?,
    val height: Int?,
    val sexual: Float,
    val violence: Float,
) {
    fun previewUrl(): String = thumbnailUrl ?: url
}

data class VndbExternalLink(
    val label: String,
    val url: String,
)

data class VndbOverview(
    val vndbId: String,
    val externalLinks: List<VndbExternalLink>,
)

data class VndbScreenshot(
    val image: VndbImage,
)

data class VndbVoiceActor(
    val staffId: String,
    val name: String,
    val note: String?,
)

data class VndbTrait(
    val id: String,
    val name: String,
    val groupName: String?,
    val spoiler: Int,
)

data class VndbCharacter(
    val vndbId: String,
    val name: String,
    val originalName: String?,
    val description: String,
    val image: VndbImage?,
    val role: String,
    val spoiler: Int,
    val sex: String?,
    val gender: String?,
    val age: Int?,
    val birthday: List<Int>?,
    val height: Int?,
    val weight: Int?,
    val bloodType: String?,
    val measurements: List<Int>?,
    val traits: List<VndbTrait>,
    val voiceActors: List<VndbVoiceActor>,
)

enum class LibrarySort(val label: String, val key: String, val direction: String) {
    LastPlayed("Last Played", "lastPlayed", "desc"),
    Title("Title", "title", "asc"),
    Playtime("Playtime", "playtime", "desc"),
    DateAdded("Date Added", "dateAdded", "desc"),
    ReleaseDate("Release Date", "releaseDate", "desc"),
}

enum class LibraryFilter(val label: String, val key: String) {
    All("All Games", "all"),
    Favorite("Favorites", "favorite"),
    Recent("Recent", "recent"),
    Steam("Steam", "steam"),
    HighPlaytime("Most Played", "highPlaytime"),
    Hidden("Hidden", "hidden"),
}

enum class SpoilerLevel(val key: String, val label: String, val description: String, val maxLevel: Int) {
    None("none", "No Spoilers", "Hide all spoiler content", 0),
    Minor("minor", "Minor Spoilers", "Show minor plot details", 1),
    Major("major", "Major Spoilers", "Show major plot details", 2);

    companion object {
        fun fromKey(key: String?): SpoilerLevel = entries.firstOrNull { it.key == key } ?: None
    }
}

fun JSONObject.stringOrNull(key: String): String? =
    if (!has(key) || isNull(key)) null else optString(key).takeIf(String::isNotEmpty)

fun JSONObject.longOrNull(key: String): Long? =
    if (!has(key) || isNull(key)) null else optLong(key)

fun JSONObject.intOrNull(key: String): Int? =
    if (!has(key) || isNull(key)) null else optInt(key)

fun JSONObject.floatOrNull(key: String): Float? =
    if (!has(key) || isNull(key)) null else optDouble(key).takeIf { !it.isNaN() }?.toFloat()

fun JSONObject.stringList(key: String): List<String> {
    val array = optJSONArray(key) ?: return emptyList()
    return (0 until array.length()).mapNotNull { index ->
        if (array.isNull(index)) null else array.optString(index).takeIf(String::isNotEmpty)
    }
}

fun JSONObject.intListOrNull(key: String): List<Int>? {
    val array = optJSONArray(key) ?: return null
    return (0 until array.length()).map { array.optInt(it) }
}

private fun JSONArray.objects(): List<JSONObject> = (0 until length()).map(::getJSONObject)

fun JSONObject.toGameItem() = GameItem(
    id = getString("id"),
    title = optString("title"),
    developer = optString("developer"),
    coverKey = stringOrNull("coverKey"),
    running = optBoolean("running"),
    favorite = optBoolean("favorite"),
    steam = optBoolean("steam"),
    playtimeSecs = optLong("playtimeSecs"),
    lastPlayedAt = longOrNull("lastPlayedAt"),
)

fun JSONObject.toVndbContentConfig() = VndbContentConfig(
    explicit = optString("explicit", "explicit"),
    violence = optString("violence", "mild"),
    filtered = optString("filtered", "show"),
    spoiler = optString("spoiler", "none"),
)

fun JSONObject.toGameInfo() = GameInfo(
    id = getString("id"),
    vndbId = stringOrNull("vndbId"),
    title = optString("title"),
    alternateTitle = stringOrNull("alternateTitle"),
    developer = optString("developer"),
    description = optString("description"),
    releaseDate = stringOrNull("releaseDate"),
    rating = floatOrNull("rating"),
    favorite = optBoolean("favorite"),
    customTags = stringList("customTags"),
    remoteTags = stringList("remoteTags"),
    platforms = stringList("platforms"),
    installSizeBytes = longOrNull("installSizeBytes"),
    launchInJapanese = optBoolean("launchInJapanese"),
    coverKey = stringOrNull("coverKey"),
    coverLargeKey = stringOrNull("coverLargeKey") ?: stringOrNull("coverKey"),
    playtimeSecs = optLong("playtimeSecs"),
    lastPlayedAt = longOrNull("lastPlayedAt"),
    running = optBoolean("running"),
    missing = optBoolean("missing"),
    steam = optBoolean("steam"),
    walkthroughUrl = stringOrNull("walkthroughUrl"),
    vndbContent = optJSONObject("vndbContent")?.toVndbContentConfig() ?: VndbContentConfig(),
)

fun JSONObject.toVndbImage() = VndbImage(
    url = optString("url"),
    thumbnailUrl = stringOrNull("thumbnailUrl"),
    width = intOrNull("width"),
    height = intOrNull("height"),
    sexual = optDouble("sexual", 0.0).toFloat(),
    violence = optDouble("violence", 0.0).toFloat(),
)

fun JSONObject.toVndbOverview() = VndbOverview(
    vndbId = optString("vndbId"),
    externalLinks = optJSONArray("externalLinks")?.objects().orEmpty().mapNotNull { link ->
        val label = link.stringOrNull("label") ?: return@mapNotNull null
        val url = link.stringOrNull("url") ?: return@mapNotNull null
        VndbExternalLink(label, url)
    },
)

fun JSONObject.toVndbScreenshots(): List<VndbScreenshot> =
    optJSONArray("items")?.objects().orEmpty().mapNotNull { item ->
        val image = item.optJSONObject("image")?.toVndbImage()?.takeIf { it.url.isNotEmpty() } ?: return@mapNotNull null
        VndbScreenshot(image)
    }

fun JSONObject.toVndbCharacters(): List<VndbCharacter> =
    optJSONArray("items")?.objects().orEmpty().map { item ->
        VndbCharacter(
            vndbId = item.optString("vndbId"),
            name = item.optString("name"),
            originalName = item.stringOrNull("originalName"),
            description = item.optString("description"),
            image = item.optJSONObject("image")?.toVndbImage()?.takeIf { it.url.isNotEmpty() },
            role = item.optString("role", "appears"),
            spoiler = item.optInt("spoiler", 0),
            sex = item.stringOrNull("sex"),
            gender = item.stringOrNull("gender"),
            age = item.intOrNull("age"),
            birthday = item.intListOrNull("birthday"),
            height = item.intOrNull("height"),
            weight = item.intOrNull("weight"),
            bloodType = item.stringOrNull("bloodType"),
            measurements = item.intListOrNull("measurements"),
            traits = item.optJSONArray("traits")?.objects().orEmpty().map { trait ->
                VndbTrait(
                    id = trait.optString("id"),
                    name = trait.optString("name"),
                    groupName = trait.stringOrNull("groupName"),
                    spoiler = trait.optInt("spoiler", 0),
                )
            },
            voiceActors = item.optJSONArray("voiceActors")?.objects().orEmpty().map { actor ->
                VndbVoiceActor(
                    staffId = actor.optString("staffId"),
                    name = actor.optString("name"),
                    note = actor.stringOrNull("note"),
                )
            },
        )
    }

fun playtimeLabel(seconds: Long): String {
    val hours = seconds / 3600
    val minutes = seconds % 3600 / 60
    return when {
        seconds < 60 -> "Not played"
        hours == 0L -> "${minutes}m"
        minutes == 0L -> "${hours}h"
        else -> "${hours}h ${minutes}m"
    }
}

private val DATE_FORMATTER = DateTimeFormatter.ofPattern("MMM d, yyyy", Locale.US)

fun formatReleaseDate(raw: String?): String {
    if (raw.isNullOrBlank()) return "Unknown"
    return runCatching { LocalDate.parse(raw).format(DATE_FORMATTER) }.getOrDefault(raw)
}

fun formatLastPlayed(epochSeconds: Long?): String {
    if (epochSeconds == null || epochSeconds <= 0L) return "Never played"
    return runCatching {
        val zone = ZoneId.systemDefault()
        val date = Instant.ofEpochSecond(epochSeconds).atZone(zone).toLocalDate()
        val today = LocalDate.now(zone)
        when {
            date == today -> "Today"
            date == today.minusDays(1) -> "Yesterday"
            else -> date.format(DATE_FORMATTER)
        }
    }.getOrDefault("Unknown")
}

fun formatBytes(bytes: Long?): String {
    if (bytes == null || bytes <= 0L) return "Unknown"
    val kb = 1024.0
    val mb = kb * 1024.0
    val gb = mb * 1024.0
    return when {
        bytes >= gb -> String.format(Locale.US, "%.2f GB", bytes / gb)
        bytes >= mb -> String.format(Locale.US, "%.1f MB", bytes / mb)
        bytes >= kb -> String.format(Locale.US, "%.0f KB", bytes / kb)
        else -> "$bytes B"
    }
}

/** Appends a page, dropping games already listed so a shifted page never shows a game twice. */
fun appendPage(current: List<GameItem>, page: List<GameItem>): List<GameItem> {
    val seen = current.mapTo(HashSet()) { it.id }
    return current + page.filter { seen.add(it.id) }
}
