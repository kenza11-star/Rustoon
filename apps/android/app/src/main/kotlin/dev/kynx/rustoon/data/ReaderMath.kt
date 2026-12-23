package dev.kynx.rustoon.data

/** Where the reader is: a page and how far down that page. */
data class Position(val page: Int, val offset: Float)

/** Turns the state of a vertical list into a reading position. */
fun verticalPosition(
    firstIndex: Int,
    scrolledPx: Int,
    itemSizePx: Int,
    atEnd: Boolean,
    pageCount: Int,
): Position {
    val last = (pageCount - 1).coerceAtLeast(0)
    // A short last page never becomes the first visible item.
    if (atEnd) return Position(last, 0f)
    val offset = if (itemSizePx > 0) scrolledPx.toFloat() / itemSizePx else 0f
    return Position(firstIndex.coerceIn(0, last), offset.coerceIn(0f, 1f))
}

/**
 * Power of two subsampling that keeps a decoded page close to the screen width
 * and under [maxPixels], so very tall strips cannot exhaust memory.
 */
fun sampleSize(width: Int, height: Int, targetWidth: Int, maxPixels: Long = 8_000_000): Int {
    var sample = 1
    while (
        width / (sample * 2) >= targetWidth.coerceAtLeast(1) ||
        (width / sample).toLong() * (height / sample) > maxPixels
    ) {
        sample *= 2
    }
    return sample
}
