package com.kidixdev.vnexusplay.xenon

import com.kidixdev.vnexusplay.stream.AppCallException
import com.kidixdev.vnexusplay.stream.AppClient
import kotlinx.coroutines.async
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Test
import java.nio.ByteBuffer
import java.util.concurrent.CopyOnWriteArrayList

class AppClientTest {
    private val sent = CopyOnWriteArrayList<Frame>()
    private val client = AppClient { sent += it }

    private fun lastRequest(): Pair<Int, JSONObject> {
        val payload = sent.last().payload
        val id = ByteBuffer.wrap(payload).int
        return id to JSONObject(String(payload, 4, payload.size - 4, Charsets.UTF_8))
    }

    @Test
    fun reassemblesMultiChunkReplies() = runBlocking {
        val reply = async { client.call("library.list", mapOf("search" to "ever")) }
        while (sent.isEmpty()) yield()
        val (id, request) = lastRequest()
        assertEquals(0x0D, sent.last().type)
        assertEquals("library.list", request.getString("method"))
        assertEquals("ever", request.getString("search"))
        val body = """{"result":{"items":[{"title":"${"x".repeat(100)}"}]}}""".toByteArray()
        client.onReply(id + 1, false, "{}".toByteArray())
        client.onReply(id, true, body.copyOfRange(0, 40))
        client.onReply(id, false, body.copyOfRange(40, body.size))
        val result = reply.await()!!
        assertEquals(100, result.getJSONArray("items").getJSONObject(0).getString("title").length)
    }

    @Test
    fun errorsBecomeExceptionsAndEmptyResultsNull() = runBlocking {
        val busy = async { runCatching { client.call("game.get") } }
        while (sent.isEmpty()) yield()
        client.onReply(lastRequest().first, false, """{"error":{"code":"busy","message":"busy"}}""".toByteArray())
        val error = busy.await().exceptionOrNull() as AppCallException
        assertEquals("busy", error.code)

        val launch = async { client.call("session.launch", mapOf("id" to "g")) }
        while (sent.size < 2) yield()
        client.onReply(lastRequest().first, false, """{"result":null}""".toByteArray())
        assertNull(launch.await())
    }

    @Test
    fun timesOutAndRefusesOversizedRequests() {
        val timeout = assertThrows(AppCallException::class.java) {
            runBlocking { client.call("session.current", timeoutMs = 50) }
        }
        assertEquals("timeout", timeout.code)
        assertThrows(AppCallException::class.java) {
            runBlocking { client.call("walkthrough.page", mapOf("url" to "x".repeat(5_000))) }
        }
    }
}
