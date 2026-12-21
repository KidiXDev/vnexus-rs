package com.kidixdev.vnexusplay.data

import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.net.HttpURLConnection
import java.net.URI
import java.net.URL
import java.security.MessageDigest
import java.util.concurrent.ConcurrentHashMap

private const val CONNECT_TIMEOUT_MS = 8_000
private const val READ_TIMEOUT_MS = 15_000
private const val MAX_IMAGE_BYTES = 20 * 1024 * 1024

/** Disk + memory cache for HTTPS VNDB images (screenshots and character portraits). */
class RemoteImageCache(private val dir: File) {
    private val memory = LruCache<String, ImageBitmap>(128)
    private val inFlight = ConcurrentHashMap<String, CompletableDeferred<ImageBitmap?>>()

    fun cached(url: String, maxDimension: Int): ImageBitmap? = memory.get(memoryKey(url, maxDimension))

    suspend fun load(url: String, maxDimension: Int = 720): ImageBitmap? {
        if (!isAllowedUrl(url)) return null
        val key = memoryKey(url, maxDimension)
        memory.get(key)?.let { return it }

        val newDeferred = CompletableDeferred<ImageBitmap?>()
        val existing = inFlight.putIfAbsent(key, newDeferred)
        if (existing != null) return existing.await()

        return try {
            val loaded = fetchAndDecode(url, maxDimension)
            if (loaded != null) memory.put(key, loaded)
            newDeferred.complete(loaded)
            loaded
        } catch (_: Throwable) {
            newDeferred.complete(null)
            null
        } finally {
            inFlight.remove(key, newDeferred)
        }
    }

    private suspend fun fetchAndDecode(url: String, maxDimension: Int): ImageBitmap? {
        val file = File(dir, sha256Hex(url))
        val bytes = withContext(Dispatchers.IO) {
            file.takeIf(File::isFile)?.readBytes() ?: download(url)?.also { downloaded ->
                dir.mkdirs()
                val partial = File(dir, "${file.name}.part")
                partial.writeBytes(downloaded)
                partial.renameTo(file)
            }
        } ?: return null

        return withContext(Dispatchers.Default) {
            decodeSampled(bytes, maxDimension)?.asImageBitmap()
        }
    }

    private fun download(url: String): ByteArray? {
        val connection = (URL(url).openConnection() as? HttpURLConnection) ?: return null
        return try {
            connection.connectTimeout = CONNECT_TIMEOUT_MS
            connection.readTimeout = READ_TIMEOUT_MS
            connection.instanceFollowRedirects = true
            connection.setRequestProperty("User-Agent", "VNexusPlay/0.1")
            if (connection.responseCode !in 200..299) return null
            val contentLength = connection.contentLengthLong
            if (contentLength > MAX_IMAGE_BYTES) return null
            connection.inputStream.use { input ->
                val data = input.readBytes()
                if (data.size <= MAX_IMAGE_BYTES) data else null
            }
        } catch (_: Exception) {
            null
        } finally {
            connection.disconnect()
        }
    }

    private fun decodeSampled(bytes: ByteArray, maxDimension: Int): android.graphics.Bitmap? {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
        val width = bounds.outWidth
        val height = bounds.outHeight
        if (width <= 0 || height <= 0) return null

        var sample = 1
        while (maxOf(width / sample, height / sample) > maxDimension) {
            sample *= 2
        }
        val opts = BitmapFactory.Options().apply {
            inSampleSize = sample
            inPreferredConfig = android.graphics.Bitmap.Config.HARDWARE
        }
        return BitmapFactory.decodeByteArray(bytes, 0, bytes.size, opts)
    }

    companion object {
        internal fun isAllowedUrl(url: String): Boolean {
            val uri = runCatching { URI(url) }.getOrNull() ?: return false
            if (!uri.scheme.equals("https", ignoreCase = true)) return false
            val host = uri.host?.lowercase() ?: return false
            return host == "vndb.org" || host.endsWith(".vndb.org")
        }

        private fun memoryKey(url: String, maxDimension: Int) = "$url@$maxDimension"

        private fun sha256Hex(value: String): String {
            val digest = MessageDigest.getInstance("SHA-256").digest(value.toByteArray(Charsets.UTF_8))
            return digest.joinToString("") { "%02x".format(it) }
        }
    }
}
