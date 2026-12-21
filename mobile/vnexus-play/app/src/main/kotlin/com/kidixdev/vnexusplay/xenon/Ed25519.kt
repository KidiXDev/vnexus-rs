package com.kidixdev.vnexusplay.xenon

import java.math.BigInteger

private val TWO: BigInteger = BigInteger.valueOf(2)

internal object Ed25519 {
    val P: BigInteger = TWO.pow(255) - BigInteger.valueOf(19)
    val L: BigInteger = TWO.pow(252) + BigInteger("27742317777372353535851937790883648493")
    private val D: BigInteger = BigInteger.valueOf(-121665).multiply(BigInteger.valueOf(121666).modInverse(P)).mod(P)
    private val D2: BigInteger = D.shiftLeft(1).mod(P)
    private val SQRT_M1: BigInteger = TWO.modPow(P.subtract(BigInteger.ONE).shiftRight(2), P)

    class Point(val x: BigInteger, val y: BigInteger, val z: BigInteger, val t: BigInteger)

    private val IDENTITY = Point(BigInteger.ZERO, BigInteger.ONE, BigInteger.ONE, BigInteger.ZERO)

    val BASE: Point = requireNotNull(decompress("5866666666666666666666666666666666666666666666666666666666666666".hexToBytes()))

    fun add(a: Point, b: Point): Point {
        val ea = a.y.subtract(a.x).multiply(b.y.subtract(b.x)).mod(P)
        val eb = a.y.add(a.x).multiply(b.y.add(b.x)).mod(P)
        val c = a.t.multiply(D2).multiply(b.t).mod(P)
        val d = a.z.shiftLeft(1).multiply(b.z).mod(P)
        val e = eb.subtract(ea)
        val f = d.subtract(c)
        val g = d.add(c)
        val h = eb.add(ea)
        return Point(e.multiply(f).mod(P), g.multiply(h).mod(P), f.multiply(g).mod(P), e.multiply(h).mod(P))
    }

    fun multiply(point: Point, scalar: BigInteger): Point {
        var result = IDENTITY
        for (bit in scalar.bitLength() - 1 downTo 0) {
            result = add(result, result)
            if (scalar.testBit(bit)) result = add(result, point)
        }
        return result
    }

    fun compress(point: Point): ByteArray {
        val inverse = point.z.modInverse(P)
        val x = point.x.multiply(inverse).mod(P)
        val y = point.y.multiply(inverse).mod(P)
        val bytes = littleEndian(y)
        if (x.testBit(0)) bytes[31] = (bytes[31].toInt() or 0x80).toByte()
        return bytes
    }

    fun decompress(bytes: ByteArray): Point? {
        if (bytes.size != 32) return null
        val sign = bytes[31].toInt() and 0x80 != 0
        val yBytes = bytes.copyOf().also { it[31] = (it[31].toInt() and 0x7F).toByte() }
        val y = BigInteger(1, yBytes.reversedArray()).mod(P)
        val y2 = y.multiply(y).mod(P)
        val u = y2.subtract(BigInteger.ONE).mod(P)
        val v = D.multiply(y2).add(BigInteger.ONE).mod(P)
        val v3 = v.pow(3).mod(P)
        val v7 = v3.multiply(v3).multiply(v).mod(P)
        var x = u.multiply(v3).multiply(u.multiply(v7).modPow(P.subtract(BigInteger.valueOf(5)).shiftRight(3), P)).mod(P)
        val check = v.multiply(x).multiply(x).mod(P)
        x = when (check) {
            u -> x
            u.negate().mod(P) -> x.multiply(SQRT_M1).mod(P)
            else -> return null
        }
        if (x.testBit(0) != sign) x = x.negate().mod(P)
        return Point(x, y, BigInteger.ONE, x.multiply(y).mod(P))
    }

    fun littleEndian(value: BigInteger): ByteArray {
        val big = value.toByteArray().let { if (it.size > 32) it.copyOfRange(it.size - 32, it.size) else it }
        return ByteArray(32).also { big.reversedArray().copyInto(it) }
    }
}
