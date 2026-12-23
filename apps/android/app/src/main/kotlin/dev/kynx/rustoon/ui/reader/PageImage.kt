package dev.kynx.rustoon.ui.reader

import android.graphics.BitmapFactory
import android.util.LruCache
import androidx.compose.foundation.Image
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.unit.Dp
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.FitMode
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.sampleSize
import dev.kynx.rustoon.data.userMessage
import dev.kynx.rustoon.ui.Load
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Decoded pages, capped at an eighth of the heap. */
private object Bitmaps : LruCache<String, ImageBitmap>(
    (Runtime.getRuntime().maxMemory() / 8 / 1024).toInt(),
) {
    override fun sizeOf(key: String, value: ImageBitmap) = value.width * value.height * 4 / 1024
}

fun trimDecodedImages() = Bitmaps.evictAll()

suspend fun decodeImage(path: String, targetWidth: Int): ImageBitmap? =
    withContext(Dispatchers.Default) {
        val key = "$path@$targetWidth"
        Bitmaps.get(key) ?: run {
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeFile(path, bounds)
            if (bounds.outWidth <= 0 || bounds.outHeight <= 0) return@run null
            val options = BitmapFactory.Options().apply {
                inSampleSize = sampleSize(bounds.outWidth, bounds.outHeight, targetWidth)
            }
            BitmapFactory.decodeFile(path, options)?.asImageBitmap()?.also { Bitmaps.put(key, it) }
        }
    }

/**
 * One page, loaded only while it is composed. [viewportHeight] sizes the
 * placeholder, which keeps a lazy list from composing the whole chapter.
 */
@Composable
fun PageImage(
    repository: RustoonRepository,
    content: ContentRef,
    chapterId: String,
    index: Int,
    fit: FitMode,
    viewportHeight: Dp,
    paged: Boolean,
    onLoaded: () -> Unit = {},
) {
    val width = LocalWindowInfo.current.containerSize.width
    var attempt by remember { mutableIntStateOf(0) }
    val state by produceState<Load<ImageBitmap>>(Load.Loading, content, chapterId, index, attempt) {
        value = try {
            var image = decodeImage(repository.pageFile(content, chapterId, index), width)
            if (image == null) {
                // The cached file is damaged: drop it and produce it once more.
                repository.discardPageFile(content, chapterId, index)
                image = decodeImage(repository.pageFile(content, chapterId, index), width)
            }
            image?.let { Load.Ready(it) } ?: Load.Failed("This page is not a readable image")
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            Load.Failed(error.userMessage())
        }
        if (value is Load.Ready) onLoaded()
    }

    val frame = if (paged) Modifier.fillMaxSize() else Modifier.fillMaxWidth()
    when (val current = state) {
        Load.Loading -> Box(frame.height(viewportHeight), Alignment.Center) {
            CircularProgressIndicator()
        }
        is Load.Failed -> Box(frame.height(viewportHeight), Alignment.Center) {
            Button(onClick = { attempt++ }) { Text("${current.message}. Retry") }
        }
        is Load.Ready -> {
            val image = current.value
            val description = "Page ${index + 1}"
            val aspect = image.width.toFloat() / image.height
            when (fit) {
                FitMode.WIDTH -> Box(
                    if (paged) frame.verticalScroll(rememberScrollState()) else frame,
                    Alignment.Center,
                ) {
                    Image(
                        image,
                        description,
                        Modifier.fillMaxWidth().aspectRatio(aspect),
                        contentScale = ContentScale.FillWidth,
                    )
                }
                FitMode.HEIGHT -> Box(
                    frame.height(viewportHeight).horizontalScroll(rememberScrollState()),
                    Alignment.Center,
                ) {
                    Image(
                        image,
                        description,
                        Modifier.height(viewportHeight).aspectRatio(aspect, true),
                        contentScale = ContentScale.FillHeight,
                    )
                }
                FitMode.SCREEN -> Box(frame.height(viewportHeight), Alignment.Center) {
                    Image(image, description, Modifier.fillMaxSize(), contentScale = ContentScale.Fit)
                }
            }
        }
    }
}
