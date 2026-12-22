package com.kidixdev.vnexusplay.stream

import com.kidixdev.vnexusplay.xenon.ClientMessages
import com.kidixdev.vnexusplay.xenon.Frame
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.withTimeoutOrNull
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.atomic.AtomicInteger

private const val MAX_REQUEST_BYTES = 4_000
const val DEFAULT_CALL_TIMEOUT_MS = 30_000L

class AppCallException(val code: String, message: String) : Exception(message)

/** Requests to VNexus over Xenon's app channel. Replies may arrive in several chunks. */
class AppClient(private val send: (Frame) -> Unit) {
    private class Pending(val reply: CompletableDeferred<JSONObject>) {
        val buffer = ByteArrayOutputStream()
    }

    private val nextId = AtomicInteger(1)
    private val pending = ConcurrentHashMap<Int, Pending>()
    private val eventFlow = MutableSharedFlow<JSONObject>(extraBufferCapacity = 64)
    val events: SharedFlow<JSONObject> = eventFlow.asSharedFlow()

    /** The reply's `result`, or null when VNexus answered with none. */
    suspend fun call(
        method: String,
        params: Map<String, Any?> = emptyMap(),
        timeoutMs: Long = DEFAULT_CALL_TIMEOUT_MS,
    ): JSONObject? {
        val body = JSONObject(params).put("method", method).toString().toByteArray(Charsets.UTF_8)
        if (body.size > MAX_REQUEST_BYTES) throw AppCallException("too_large", "That request is too large.")
        val id = nextId.getAndIncrement()
        val request = Pending(CompletableDeferred())
        pending[id] = request
        try {
            send(ClientMessages.appRequest(id, body))
            val reply = withTimeoutOrNull(timeoutMs) { request.reply.await() }
                ?: throw AppCallException("timeout", "The PC took too long to answer.")
            reply.optJSONObject("error")?.let { error ->
                throw AppCallException(error.optString("code"), error.optString("message", "The PC couldn't do that."))
            }
            return reply.optJSONObject("result")
        } finally {
            pending.remove(id)
        }
    }

    fun onReply(id: Int, more: Boolean, chunk: ByteArray) {
        val request = pending[id] ?: return
        request.buffer.write(chunk)
        if (more) return
        val reply = runCatching { JSONObject(request.buffer.toString(Charsets.UTF_8)) }
        request.reply.complete(reply.getOrElse { JSONObject().put("error", JSONObject().put("code", "bad_reply").put("message", "The PC sent a reply this app can't read.")) })
    }

    fun onEvent(body: ByteArray) {
        runCatching { JSONObject(String(body, Charsets.UTF_8)) }.onSuccess { eventFlow.tryEmit(it) }
    }

    fun failAll(message: String) {
        pending.values.forEach { it.reply.completeExceptionally(AppCallException("disconnected", message)) }
    }
}
