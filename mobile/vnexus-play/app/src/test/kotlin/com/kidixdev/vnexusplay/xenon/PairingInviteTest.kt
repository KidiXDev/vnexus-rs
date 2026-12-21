package com.kidixdev.vnexusplay.xenon

import com.kidixdev.vnexusplay.data.PairingInvite
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class PairingInviteTest {
    private val fingerprint = "ab".repeat(32)
    private val valid = "vnexusplay://pair?h=192.168.1.20&p=48010&fp=$fingerprint&pin=482913&n=Living%20Room%20PC"

    @Test
    fun parsesTheLinkVNexusShows() {
        assertEquals(
            PairingInvite("192.168.1.20", 48010, fingerprint, "482913", "Living Room PC"),
            PairingInvite.parse(valid),
        )
    }

    @Test
    fun decodesReservedCharactersAndFallsBackToTheHostName() {
        assertEquals("A&B=C", PairingInvite.parse(valid.replace("Living%20Room%20PC", "A%26B%3DC"))?.name)
        assertEquals("192.168.1.20", PairingInvite.parse(valid.substringBefore("&n="))?.name)
    }

    @Test
    fun rejectsLinksThatAreNotPairingInvites() {
        listOf(
            "https://example.com/pair?h=1",
            "vnexusplay://other?h=192.168.1.20&p=48010&fp=$fingerprint&pin=482913",
            valid.replace("p=48010", "p=abc"),
            valid.replace("p=48010", "p=70000"),
            valid.replace(fingerprint, "ab".repeat(31)),
            valid.replace(fingerprint, "zz".repeat(32)),
            valid.replace("pin=482913", "pin=48a913"),
            valid.replace("h=192.168.1.20", "h="),
            "not a link",
        ).forEach { assertNull(it, PairingInvite.parse(it)) }
    }
}
