package krusty

import java.nio.ByteBuffer

/**
 * Hand-written Kotlin wrapper over the generated
 * bindings. What apps use — the generated code stays
 * boring underneath.
 */
class Krusty private constructor() {

/** Run the Rust image filter, returns new bytes. */
    fun filter(pixels: ByteArray, width: Int, height: Int,
               filter: Int): ByteArray {
        val inPtr = Native.allocBytes(pixels)
        try {
            val outPtr = Native.native_filter(
                inPtr, pixels.size.toLong(),
                width.toLong(), height.toLong(),
                filter.toLong())
            return Native.readBytes(outPtr)
        } finally {
            Native.freeBytes(inPtr)
        }
    }

/** UTF-8 string round-trip (used in tests). */
    fun roundTrip(s: String): String =
        Native.native_str_round_trip(
            s.toByteArray(Charsets.UTF_8))
            .let { String(it, Charsets.UTF_8) }
}

internal object Native {
    init {
        System.loadLibrary("krusty")
    }

    external fun native_filter(inPtr: Long, inLen: Long,
                                w: Long, h: Long,
                                f: Long): Long
    external fun native_str_round_trip(b: ByteArray):
        ByteArray
    external fun allocBytes(b: ByteArray): Long
    external fun readBytes(ptr: Long): ByteArray
    external fun freeBytes(ptr: Long)
}
