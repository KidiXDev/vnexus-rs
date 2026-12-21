package com.kidixdev.vnexusplay.xenon

import com.kidixdev.vnexusplay.ui.companion.WalkLine
import com.kidixdev.vnexusplay.ui.companion.parseWalkthroughPage
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class WalkthroughParseTest {
    private fun text(choice: Boolean, vararg spans: String) =
        """{"kind":"text","choice":$choice,"spans":[${spans.joinToString(",")}]}"""

    @Test
    fun numbersChoicesAcrossTablesAndKeepsStyles() {
        val red = """{"text":"Bad End","bold":true,"tone":"red","href":null}"""
        val plain = """{"text":"Go to school","bold":false,"tone":null,"href":null}"""
        val link = """{"text":"Next","bold":false,"tone":null,"href":"https://www.seiya-saiga.com/game/a/b.html"}"""
        val cell = { lines: String, header: Boolean -> """{"header":$header,"centered":false,"colSpan":2,"rowSpan":1,"lines":[$lines]}""" }
        val page = JSONObject(
            """{"url":"u","title":"Route A","tables":[
                {"rows":[[${cell(text(true, plain) + "," + """{"kind":"gap"}""" + "," + text(false, red), true)}]]},
                {"rows":[[${cell(text(true, plain) + "," + """{"kind":"rule"}""" + "," + text(true, link), false)}]]}
            ]}""",
        )
        val parsed = parseWalkthroughPage(page)
        assertEquals("Route A", parsed.title)
        assertEquals(3, parsed.rows.size)
        assertTrue("an empty row separates tables", parsed.rows[1].isEmpty())
        val first = parsed.rows[0][0]
        assertTrue(first.header)
        assertEquals(2, first.colSpan)
        assertEquals(0, (first.lines[0] as WalkLine.Text).choice)
        assertEquals(WalkLine.Gap, first.lines[1])
        val styled = (first.lines[2] as WalkLine.Text).spans[0]
        assertEquals("red", styled.tone)
        assertTrue(styled.bold)
        val second = parsed.rows[2][0].lines
        assertEquals(1, (second[0] as WalkLine.Text).choice)
        assertEquals(WalkLine.Rule, second[1])
        assertEquals(2, (second[2] as WalkLine.Text).choice)
        assertEquals("https://www.seiya-saiga.com/game/a/b.html", (second[2] as WalkLine.Text).spans[0].href)
    }
}
