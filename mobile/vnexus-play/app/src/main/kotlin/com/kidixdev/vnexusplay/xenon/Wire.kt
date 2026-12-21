package com.kidixdev.vnexusplay.xenon

import java.io.DataInputStream
import java.io.IOException
import java.io.OutputStream
import java.nio.ByteBuffer

const val PROTOCOL_VERSION = 3
const val LEGACY_PROTOCOL_VERSION = 2
const val FEATURE_STREAM_SETTINGS = 1
const val FEATURE_PROBE = 2
const val FEATURE_APP_CHANNEL = 4
const val FEATURE_TEXT_INPUT = 8
const val CLIENT_FEATURES = FEATURE_STREAM_SETTINGS or FEATURE_PROBE or FEATURE_APP_CHANNEL or FEATURE_TEXT_INPUT
const val MAX_TEXT_CHARS = 256
const val DEFAULT_PORT = 48010
const val MAX_MESSAGE = 8 * 1024 * 1024
const val MAX_COMBO_KEYS = 8
const val CODEC_H264 = 1
const val AUDIO_PCM_S16LE = 1

class Frame(val type: Int, val payload: ByteArray)

enum class PointerAction(val code: Int) { Move(0), Down(1), Up(2) }

enum class MouseButton(val code: Int) { Left(0), Right(1), Middle(2) }

enum class RejectReason(val code: Int) {
    PairingFailed(1),
    PairingClosed(2),
    Busy(3),
    UnsupportedVersion(4),
    BadHandshake(5),
    NotPaired(6),
    Unknown(0);

    companion object {
        fun of(code: Int) = entries.firstOrNull { it.code == code } ?: Unknown
    }
}

object ClientMessages {
    private const val HELLO = 0x01
    private const val POINTER = 0x02
    private const val SCROLL = 0x03
    private const val KEY = 0x04
    private const val REQUEST_KEYFRAME = 0x05
    private const val PING = 0x06
    private const val BYE = 0x07
    private const val PAIR_REQUEST = 0x08
    private const val PAIR_CONFIRM = 0x09
    private const val KEY_COMBO = 0x0A
    private const val STREAM_SETTINGS = 0x0B
    private const val PROBE = 0x0C
    private const val APP_REQUEST = 0x0D
    private const val TEXT = 0x0E
    private const val SETTINGS_FLAG_ADAPTIVE = 0x01

    private fun frame(type: Int, size: Int, write: ByteBuffer.() -> Unit = {}) =
        Frame(type, ByteBuffer.allocate(size).apply(write).array())

    private fun ByteBuffer.putString(value: String) {
        val bytes = value.toByteArray(Charsets.UTF_8).let { it.copyOf(minOf(it.size, 0xFFFF)) }
        putShort(bytes.size.toShort())
        put(bytes)
    }

    private fun ByteBuffer.putBytes16(value: ByteArray) {
        putShort(value.size.toShort())
        put(value)
    }

    fun hello(
        deviceName: String,
        screenWidth: Int,
        screenHeight: Int,
        version: Int = PROTOCOL_VERSION,
        features: Int = CLIENT_FEATURES,
    ): Frame {
        val name = deviceName.toByteArray(Charsets.UTF_8).size.coerceAtMost(0xFFFF)
        val withFeatures = version >= 3
        return frame(HELLO, 2 + 2 + name + 2 + 2 + if (withFeatures) 4 else 0) {
            putShort(version.toShort())
            putString(deviceName)
            putShort(screenWidth.coerceIn(0, 0xFFFF).toShort())
            putShort(screenHeight.coerceIn(0, 0xFFFF).toShort())
            if (withFeatures) putInt(features)
        }
    }

    fun streamSettings(maxWidth: Int, maxHeight: Int, fps: Int, bitrateKbps: Int, adaptive: Boolean) =
        frame(STREAM_SETTINGS, 2 + 2 + 1 + 4 + 1) {
            putShort(maxWidth.coerceIn(0, 0xFFFF).toShort())
            putShort(maxHeight.coerceIn(0, 0xFFFF).toShort())
            put(fps.coerceIn(0, 0xFF).toByte())
            putInt(bitrateKbps.coerceAtLeast(0))
            put(if (adaptive) SETTINGS_FLAG_ADAPTIVE.toByte() else 0)
        }

    fun probe(bytes: Int) = frame(PROBE, 4) { putInt(bytes.coerceAtLeast(0)) }

    fun appRequest(id: Int, body: ByteArray) = frame(APP_REQUEST, 4 + body.size) {
        putInt(id)
        put(body)
    }

    fun text(value: String): Frame {
        val limited = value.codePoints().limit(MAX_TEXT_CHARS.toLong()).toArray().let { String(it, 0, it.size) }
        val bytes = limited.toByteArray(Charsets.UTF_8)
        return frame(TEXT, 2 + bytes.size) { putString(limited) }
    }

    fun pointer(action: PointerAction, button: MouseButton, x: Float, y: Float) =
        frame(POINTER, 10) {
            put(action.code.toByte())
            put(button.code.toByte())
            putFloat(x)
            putFloat(y)
        }

    fun scroll(dx: Int, dy: Int, x: Float, y: Float) = frame(SCROLL, 12) {
        putShort(dx.coerceIn(Short.MIN_VALUE.toInt(), Short.MAX_VALUE.toInt()).toShort())
        putShort(dy.coerceIn(Short.MIN_VALUE.toInt(), Short.MAX_VALUE.toInt()).toShort())
        putFloat(x)
        putFloat(y)
    }

    fun key(vk: Int, down: Boolean) = frame(KEY, 3) {
        putShort(vk.toShort())
        put(if (down) 1 else 0)
    }

    fun keyCombo(keys: List<Int>): Frame {
        val limited = keys.take(MAX_COMBO_KEYS)
        return frame(KEY_COMBO, 1 + 2 * limited.size) {
            put(limited.size.toByte())
            limited.forEach { putShort(it.toShort()) }
        }
    }

    fun requestKeyframe() = frame(REQUEST_KEYFRAME, 0)

    fun ping(clientTime: Long) = frame(PING, 8) { putLong(clientTime) }

    fun bye() = frame(BYE, 0)

    fun pairRequest(message: ByteArray) = frame(PAIR_REQUEST, 2 + message.size) { putBytes16(message) }

    fun pairConfirm(mac: ByteArray) = frame(PAIR_CONFIRM, 2 + mac.size) { putBytes16(mac) }
}

sealed interface ServerMessage {
    data class Welcome(val version: Int, val codec: Int, val serverName: String, val features: Int = 0) : ServerMessage
    data class Reject(val reason: RejectReason, val message: String) : ServerMessage
    class VideoFrame(val ptsUs: Long, val keyframe: Boolean, val data: ByteArray) : ServerMessage
    data class VideoFormat(val width: Int, val height: Int, val fps: Int) : ServerMessage
    data class Pong(val clientTime: Long, val serverTime: Long) : ServerMessage
    class AudioFrame(val ptsUs: Long, val data: ByteArray) : ServerMessage
    data class AudioFormat(val encoding: Int, val sampleRate: Int, val channels: Int) : ServerMessage
    data class Bye(val reason: String) : ServerMessage
    data class PairRequired(val digits: Int, val secondsLeft: Long) : ServerMessage
    class PairChallenge(val message: ByteArray) : ServerMessage
    class PairConfirm(val mac: ByteArray) : ServerMessage
    data class ProbeData(val size: Int) : ServerMessage
    data class ProbeDone(val bytesSent: Long, val engineMicros: Long) : ServerMessage
    class AppReply(val id: Int, val more: Boolean, val chunk: ByteArray) : ServerMessage
    class AppEvent(val body: ByteArray) : ServerMessage
    data class StreamActive(val active: Boolean) : ServerMessage
    data class Unknown(val type: Int) : ServerMessage

    companion object {
        private const val VIDEO_FLAG_KEYFRAME = 0x01

        private fun ByteBuffer.string(): String {
            val bytes = ByteArray(short.toInt() and 0xFFFF)
            get(bytes)
            return String(bytes, Charsets.UTF_8)
        }

        private fun ByteBuffer.bytes16(): ByteArray = ByteArray(short.toInt() and 0xFFFF).also { get(it) }

        private fun ByteBuffer.rest(): ByteArray = ByteArray(remaining()).also { get(it) }

        private fun ByteBuffer.u8() = get().toInt() and 0xFF

        private fun ByteBuffer.u16() = short.toInt() and 0xFFFF

        fun decode(type: Int, payload: ByteArray): ServerMessage {
            val input = ByteBuffer.wrap(payload)
            return try {
                when (type) {
                    0x81 -> {
                        val version = input.u16()
                        Welcome(version, input.u8(), input.string(), if (version >= 3) input.int else 0)
                    }
                    0x82 -> Reject(RejectReason.of(input.u8()), input.string())
                    0x83 -> VideoFrame(input.long, input.u8() and VIDEO_FLAG_KEYFRAME != 0, input.rest())
                    0x84 -> VideoFormat(input.u16(), input.u16(), input.u8())
                    0x85 -> Pong(input.long, input.long)
                    0x86 -> AudioFrame(input.long, input.rest())
                    0x87 -> AudioFormat(input.u8(), input.int, input.u8())
                    0x88 -> Bye(input.string())
                    0x89 -> PairRequired(input.u8(), input.int.toLong() and 0xFFFFFFFFL)
                    0x8A -> PairChallenge(input.bytes16())
                    0x8B -> PairConfirm(input.bytes16())
                    0x8C -> ProbeData(payload.size)
                    0x8D -> ProbeDone(input.int.toLong() and 0xFFFFFFFFL, input.long)
                    0x8E -> AppReply(input.int, input.u8() and 0x01 != 0, input.rest())
                    0x8F -> AppEvent(input.rest())
                    0x90 -> StreamActive(input.u8() != 0)
                    else -> Unknown(type)
                }
            } catch (error: RuntimeException) {
                throw IOException("malformed message 0x%02x".format(type), error)
            }
        }
    }
}

fun DataInputStream.readServerMessage(): ServerMessage {
    val length = readInt()
    if (length <= 0 || length > MAX_MESSAGE) throw IOException("bad message length $length")
    val type = readUnsignedByte()
    val payload = ByteArray(length - 1)
    readFully(payload)
    return ServerMessage.decode(type, payload)
}

fun OutputStream.writeFrame(frame: Frame) {
    val header = ByteBuffer.allocate(5).putInt(frame.payload.size + 1).put(frame.type.toByte())
    write(header.array())
    write(frame.payload)
    flush()
}
