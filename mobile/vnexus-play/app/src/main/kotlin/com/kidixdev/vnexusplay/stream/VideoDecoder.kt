package com.kidixdev.vnexusplay.stream

import android.media.MediaCodec
import android.media.MediaFormat
import android.os.Handler
import android.os.HandlerThread
import android.util.Log
import android.view.Surface
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.TimeUnit

private const val TAG = "VideoDecoder"
private const val INPUT_WAIT_MS = 50L

class VideoDecoder(private val onDecoded: () -> Unit = {}) {
    private val thread = HandlerThread("video-decoder").apply { start() }
    private val inputs = LinkedBlockingQueue<Int>()

    @Volatile
    private var codec: MediaCodec? = null
    private var surface: Surface? = null
    private var size: Pair<Int, Int>? = null

    @Volatile
    private var awaitingKeyframe = true

    @Volatile
    private var failed = false

    @Synchronized
    fun setSurface(surface: Surface?) {
        this.surface = surface
        restart()
    }

    @Synchronized
    fun setSize(width: Int, height: Int) {
        if (size == width to height) return
        size = width to height
        restart()
    }

    fun decode(data: ByteArray, ptsUs: Long, keyframe: Boolean): Boolean {
        val codec = synchronized(this) {
            if (failed && keyframe) restart()
            codec
        } ?: return failed
        if (awaitingKeyframe && !keyframe) return true
        val index = inputs.poll(INPUT_WAIT_MS, TimeUnit.MILLISECONDS)
        if (index == null) {
            awaitingKeyframe = true
            return true
        }
        return try {
            codec.getInputBuffer(index)?.apply {
                clear()
                put(data)
            }
            codec.queueInputBuffer(index, 0, data.size, ptsUs, 0)
            awaitingKeyframe = false
            false
        } catch (error: IllegalStateException) {
            awaitingKeyframe = true
            true
        }
    }

    @Synchronized
    fun release() {
        stop()
        thread.quitSafely()
    }

    private fun restart() {
        stop()
        awaitingKeyframe = true
        failed = false
        val surface = surface?.takeIf { it.isValid } ?: return
        val (width, height) = size ?: return
        val format = MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_AVC, width, height).apply {
            setInteger(MediaFormat.KEY_LOW_LATENCY, 1)
            setInteger(MediaFormat.KEY_PRIORITY, 0)
        }
        runCatching {
            val created = MediaCodec.createDecoderByType(MediaFormat.MIMETYPE_VIDEO_AVC)
            codec = created
            created.setCallback(callback, Handler(thread.looper))
            created.configure(format, surface, null, 0)
            created.start()
        }.onFailure {
            Log.e(TAG, "decoder failed to start", it)
            stop()
            failed = true
        }
    }

    private fun stop() {
        codec?.let { runCatching { it.stop() }; it.release() }
        codec = null
        inputs.clear()
    }

    private val callback = object : MediaCodec.Callback() {
        override fun onInputBufferAvailable(codec: MediaCodec, index: Int) {
            if (codec === this@VideoDecoder.codec) inputs.offer(index)
        }

        override fun onOutputBufferAvailable(codec: MediaCodec, index: Int, info: MediaCodec.BufferInfo) {
            runCatching { codec.releaseOutputBuffer(index, true) }.onSuccess { onDecoded() }
        }

        override fun onError(codec: MediaCodec, error: MediaCodec.CodecException) {
            Log.e(TAG, "decoder error", error)
            if (codec !== this@VideoDecoder.codec) return
            awaitingKeyframe = true
            failed = true
        }

        override fun onOutputFormatChanged(codec: MediaCodec, format: MediaFormat) = Unit
    }
}
