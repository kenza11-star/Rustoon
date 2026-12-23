package dev.kynx.rustoon.ui.reader

import androidx.compose.foundation.gestures.rememberTransformableState
import androidx.compose.foundation.gestures.transformable
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.unit.IntSize
import kotlin.math.abs

/** Pinch to zoom and pan, shared by both reading modes. */
class ZoomState {
    var scale by mutableFloatStateOf(1f)
        private set
    var offset by mutableStateOf(Offset.Zero)
        private set
    var size = IntSize.Zero

    fun transform(zoom: Float, pan: Offset) {
        scale = (scale * zoom).coerceIn(1f, 4f)
        val maxX = (scale - 1f) * size.width / 2f
        val maxY = (scale - 1f) * size.height / 2f
        val moved = offset + pan
        offset = Offset(moved.x.coerceIn(-maxX, maxX), moved.y.coerceIn(-maxY, maxY))
    }

    fun toggle() {
        val target = if (scale > 1f) 1f else 2f
        transform(target / scale, Offset.Zero)
    }
}

/**
 * @param verticalScrolls the content below scrolls vertically, so only mostly
 *   horizontal drags may pan it.
 */
@Composable
fun Modifier.zoomable(state: ZoomState, verticalScrolls: Boolean): Modifier {
    val transform = rememberTransformableState { zoom, pan, _ -> state.transform(zoom, pan) }
    val canPan = remember(state, verticalScrolls) {
        { drag: Offset -> state.scale > 1f && (!verticalScrolls || abs(drag.x) > abs(drag.y)) }
    }
    return this
        .onSizeChanged { state.size = it }
        .transformable(transform, canPan = canPan)
        .graphicsLayer {
            scaleX = state.scale
            scaleY = state.scale
            translationX = state.offset.x
            translationY = state.offset.y
        }
}
