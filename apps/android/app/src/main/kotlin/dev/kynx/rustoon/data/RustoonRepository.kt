package dev.kynx.rustoon.data

import dev.kynx.rustoon.core.ContentInfo
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.RustoonCore
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * The app's only door to the Rust core. Every call leaves the caller's thread,
 * because the core does disk work. Free of Android imports so it runs on a JVM.
 */
class RustoonRepository(
    private val dataDir: String,
    private val io: CoroutineDispatcher = Dispatchers.IO,
) {
    private val core by lazy { RustoonCore.open(dataDir) }

    private suspend fun <T> call(block: (RustoonCore) -> T): T = withContext(io) { block(core) }

    suspend fun catalog() = call { it.catalog() }

    suspend fun library() = call { it.library() }

    suspend fun details(content: ContentRef): TitleDetails = call {
        TitleDetails(
            info = it.details(content),
            chapters = it.chapters(content),
            saved = it.isInLibrary(content),
            latest = it.latestProgress(content),
        )
    }

    suspend fun setInLibrary(content: ContentRef, saved: Boolean) =
        call { it.setInLibrary(content, saved) }

    suspend fun progress(content: ContentRef, chapterId: String) =
        call { it.progress(content, chapterId) }

    suspend fun saveProgress(
        content: ContentRef,
        chapterId: String,
        pageIndex: Int,
        pageCount: Int,
        pageOffset: Float = 0f,
    ) = call {
        it.saveProgress(content, chapterId, pageIndex.toUInt(), pageCount.toUInt(), pageOffset)
    }
}

data class TitleDetails(
    val info: ContentInfo,
    val chapters: List<dev.kynx.rustoon.core.ChapterInfo>,
    val saved: Boolean,
    val latest: dev.kynx.rustoon.core.Progress?,
)
