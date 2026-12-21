package com.kidixdev.vnexusplay.data

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File

private val COVER_KEY = Regex("[A-Za-z0-9._-]{1,128}")

/** Covers by content key: a key never changes its image, so a cached file is never refetched. */
class CoverCache(private val dir: File) {
    private val memory = LruCache<String, ImageBitmap>(96)

    fun cached(key: String): ImageBitmap? = memory.get(key)

    suspend fun load(key: String, fetch: suspend () -> ByteArray?): ImageBitmap? {
        if (!COVER_KEY.matches(key)) return null
        memory.get(key)?.let { return it }
        val file = File(dir, key)
        val bytes = withContext(Dispatchers.IO) { file.takeIf(File::isFile)?.readBytes() }
            ?: fetch()?.also { fetched ->
                withContext(Dispatchers.IO) {
                    dir.mkdirs()
                    val partial = File(dir, "$key.part")
                    partial.writeBytes(fetched)
                    partial.renameTo(file)
                }
            }
            ?: return null
        val image = withContext(Dispatchers.Default) {
            BitmapFactory.decodeByteArray(bytes, 0, bytes.size, BitmapFactory.Options().apply { inPreferredConfig = Bitmap.Config.HARDWARE })?.asImageBitmap()
        } ?: return null
        memory.put(key, image)
        return image
    }
}
