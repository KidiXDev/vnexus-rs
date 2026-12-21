package com.kidixdev.vnexusplay.xenon

import com.kidixdev.vnexusplay.data.RemoteImageCache
import com.kidixdev.vnexusplay.ui.companion.VndbContentConfig
import com.kidixdev.vnexusplay.ui.companion.VndbImage
import com.kidixdev.vnexusplay.ui.companion.formatBytes
import com.kidixdev.vnexusplay.ui.companion.formatReleaseDate
import com.kidixdev.vnexusplay.ui.companion.playtimeLabel
import com.kidixdev.vnexusplay.ui.companion.toGameInfo
import com.kidixdev.vnexusplay.ui.companion.toGameItem
import com.kidixdev.vnexusplay.ui.companion.toVndbCharacters
import com.kidixdev.vnexusplay.ui.companion.toVndbOverview
import com.kidixdev.vnexusplay.ui.companion.toVndbScreenshots
import com.kidixdev.vnexusplay.ui.components.VndbNode
import com.kidixdev.vnexusplay.ui.components.parseVndbBbCode
import com.kidixdev.vnexusplay.ui.components.plainVndbText
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class CompanionModelsTest {
    @Test
    fun parsesEnrichedGameDetailAndFallbacks() {
        val json = JSONObject(
            """{
                "id": "g1",
                "vndbId": "v17",
                "title": "Ever17",
                "alternateTitle": "Ever17 -the out of infinity-",
                "developer": "KID",
                "description": "[b]Deep[/b] underwater [spoiler]secret[/spoiler].",
                "releaseDate": "2002-08-29",
                "rating": 8.47,
                "favorite": true,
                "customTags": ["Favorite", "Sci-Fi"],
                "remoteTags": ["Sci-Fi", "Mystery"],
                "installSizeBytes": 2147483648,
                "launchInJapanese": true,
                "coverKey": "a-320.webp",
                "coverLargeKey": "a-640.webp",
                "playtimeSecs": 3720,
                "running": false,
                "missing": false,
                "steam": false,
                "vndbContent": { "explicit": "safe", "violence": "mild", "filtered": "hide", "spoiler": "minor" }
            }""",
        )
        val info = json.toGameInfo()
        assertEquals("v17", info.vndbId)
        assertEquals("Ever17 -the out of infinity-", info.alternateTitle)
        assertEquals(8.47f, info.rating!!, 0.001f)
        assertTrue(info.favorite)
        assertTrue(info.launchInJapanese)
        assertEquals(listOf("Favorite", "Sci-Fi", "Mystery"), info.allTags)
        assertEquals("a-640.webp", info.coverLargeKey)
        assertEquals("safe", info.vndbContent.explicit)
        assertEquals("minor", info.vndbContent.spoiler)

        val item = JSONObject("""{"id":"g1","title":"Ever17","developer":"KID","coverKey":null,"running":true,"favorite":true,"steam":true,"playtimeSecs":90}""").toGameItem()
        assertEquals("KID", item.developer)
        assertTrue(item.favorite)
        assertTrue(item.steam)
        assertNull(item.coverKey)
    }

    @Test
    fun parsesScreenshotsCharactersAndOverview() {
        val screenshots = JSONObject(
            """{"items":[{"image":{"url":"https://t.vndb.org/sf/01.jpg","thumbnailUrl":"https://t.vndb.org/sf.t/01.jpg","width":1280,"height":720,"sexual":1.5,"violence":0.0}}]}""",
        ).toVndbScreenshots()
        assertEquals(1, screenshots.size)
        assertEquals("https://t.vndb.org/sf.t/01.jpg", screenshots[0].image.previewUrl())

        val characters = JSONObject(
            """{"items":[{
                "vndbId":"c1",
                "name":"Tsugumi Komachi",
                "originalName":"小町 つぐみ",
                "description":"Mysterious girl.",
                "image":{"url":"https://t.vndb.org/ch/01.jpg","thumbnailUrl":null,"width":256,"height":320,"sexual":0,"violence":0},
                "role":"primary",
                "spoiler":0,
                "sex":"f",
                "age":17,
                "birthday":[7,19],
                "height":162,
                "weight":46,
                "bloodType":"a",
                "measurements":[82,58,83],
                "traits":[{"id":"i1","name":"Long Hair","groupName":"Hair","spoiler":0}],
                "voiceActors":[{"staffId":"s1","name":"Yu Asakawa","note":"PC"}]
            }]}""",
        ).toVndbCharacters()
        assertEquals(1, characters.size)
        val c = characters[0]
        assertEquals("Tsugumi Komachi", c.name)
        assertEquals(listOf(82, 58, 83), c.measurements)
        assertEquals("Yu Asakawa", c.voiceActors[0].name)
        assertEquals("Long Hair", c.traits[0].name)

        val overview = JSONObject(
            """{"vndbId":"v17","externalLinks":[{"label":"Official","url":"https://example.com"}]}""",
        ).toVndbOverview()
        assertEquals(1, overview.externalLinks.size)
        assertEquals("Official", overview.externalLinks[0].label)
    }

    @Test
    fun contentFilterAndBlurMatchDesktopRules() {
        val explicit = VndbImage("https://t.vndb.org/sf/1.jpg", null, null, null, sexual = 2f, violence = 0f)
        val safeHide = VndbContentConfig(explicit = "safe", violence = "safe", filtered = "hide")
        val safeShow = VndbContentConfig(explicit = "safe", violence = "safe", filtered = "show")
        assertFalse(safeHide.imageAllowed(explicit))
        assertTrue(safeShow.imageAllowed(explicit))
        assertEquals(16, safeShow.imageBlurDp(explicit))

        val mild = VndbImage("https://t.vndb.org/sf/2.jpg", null, null, null, sexual = 0.8f, violence = 0f)
        assertEquals(8, safeShow.imageBlurDp(mild))
        assertEquals(0, VndbContentConfig(explicit = "explicit").imageBlurDp(explicit))
    }

    @Test
    fun parsesVndbBbCodeAndUrlAllowlist() {
        val input = "Hello [b]world[/b] [url=/c42]Alice[/url] [spoiler]twist[/spoiler]"
        val nodes = parseVndbBbCode(input)
        assertTrue(nodes.any { it is VndbNode.Tag && it.name == "url" && it.argument == "/c42" })
        assertEquals("Hello world Alice twist", plainVndbText(input))

        assertTrue(RemoteImageCache.isAllowedUrl("https://t.vndb.org/sf/01.jpg"))
        assertTrue(RemoteImageCache.isAllowedUrl("https://vndb.org/img.png"))
        assertFalse(RemoteImageCache.isAllowedUrl("http://t.vndb.org/sf/01.jpg"))
        assertFalse(RemoteImageCache.isAllowedUrl("https://evil.example.com/sf/01.jpg"))
    }

    @Test
    fun formatsMetadataCleanly() {
        assertEquals("Aug 29, 2002", formatReleaseDate("2002-08-29"))
        assertEquals("Unknown", formatReleaseDate(null))
        assertEquals("2.00 GB", formatBytes(2L * 1024 * 1024 * 1024))
        assertEquals("1h 2m", playtimeLabel(3720))
        assertEquals("Not played", playtimeLabel(30))
    }
}
