package dev.kynx.rustoon.data

import dev.kynx.rustoon.core.ChapterInfo
import dev.kynx.rustoon.core.ContentInfo
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.Progress
import dev.kynx.rustoon.core.ReaderSettings
import dev.kynx.rustoon.core.RustoonCore
import dev.kynx.rustoon.core.prefetchPages
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * The app's only door to the Rust core. Every call leaves the caller's thread,
 * because the core does disk work. Free of Android imports so it runs on a JVM.
 */
class RustoonRepository(
    private val dataDir: String,
    private val cacheDir: String,
    private val io: CoroutineDispatcher = Dispatchers.IO,
) {
    private val core by lazy { RustoonCore.open(dataDir, cacheDir) }

    /** Outlives screens, so a position is not lost when the reader closes. */
    private val writes = CoroutineScope(SupervisorJob() + io)
    private var lastWrite: Job? = null

    private suspend fun <T> call(block: suspend (RustoonCore) -> T): T =
        withContext(io) { block(core) }

    private suspend fun awaitWrites() {
        synchronized(this) { lastWrite }?.join()
    }

    suspend fun providers() = call { it.providers() }

    suspend fun setProviderEnabled(providerId: String, enabled: Boolean) =
        call { it.setProviderEnabled(providerId, enabled) }

    /** Searches enabled providers. An empty [query] lists their catalogs. */
    suspend fun search(query: String, providerId: String? = null, language: String? = null) =
        call { it.search(providerId, query, language) }

    suspend fun library() = call { it.library() }

    suspend fun details(content: ContentRef): TitleDetails {
        awaitWrites()
        return call {
            TitleDetails(
                info = it.details(content),
                chapters = it.chapters(content),
                saved = it.isInLibrary(content),
                latest = it.latestProgress(content),
            )
        }
    }

    suspend fun setInLibrary(content: ContentRef, saved: Boolean) =
        call { it.setInLibrary(content, saved) }

    suspend fun openChapter(content: ContentRef, chapterId: String): ChapterSession {
        awaitWrites()
        return call {
            ChapterSession(
                content = content,
                chapterId = chapterId,
                pageCount = it.pageCount(content, chapterId).toInt(),
                settings = it.readerSettings(),
                saved = it.progress(content, chapterId),
                previousChapter = it.adjacentChapter(content, chapterId, -1),
                nextChapter = it.adjacentChapter(content, chapterId, 1),
            )
        }
    }

    suspend fun pageFile(content: ContentRef, chapterId: String, index: Int) =
        call { it.pageFile(content, chapterId, index.toUInt()) }

    suspend fun discardPageFile(content: ContentRef, chapterId: String, index: Int) =
        call { it.discardPageFile(content, chapterId, index.toUInt()) }

    /** Prepares the neighbouring pages. Stops between pages when cancelled. */
    suspend fun prefetch(content: ContentRef, chapterId: String, page: Int, pageCount: Int) =
        withContext(io) {
            for (index in prefetchPages(page.toUInt(), pageCount.toUInt())) {
                ensureActive()
                // A page that cannot be prepared now is retried when it is shown.
                runCatching { core.pageFile(content, chapterId, index) }
            }
        }

    suspend fun saveReaderSettings(settings: ReaderSettings) =
        call { it.saveReaderSettings(settings) }

    /** Queues a progress write. Writes run one at a time, in the order given. */
    @Synchronized
    fun saveProgress(
        content: ContentRef,
        chapterId: String,
        pageIndex: Int,
        pageCount: Int,
        pageOffset: Float = 0f,
    ) {
        val previous = lastWrite
        lastWrite = writes.launch {
            previous?.join()
            runCatching {
                core.saveProgress(
                    content,
                    chapterId,
                    pageIndex.toUInt(),
                    pageCount.toUInt(),
                    pageOffset,
                )
            }
        }
    }
}

data class TitleDetails(
    val info: ContentInfo,
    val chapters: List<ChapterInfo>,
    val saved: Boolean,
    val latest: Progress?,
)

data class ChapterSession(
    val content: ContentRef,
    val chapterId: String,
    val pageCount: Int,
    val settings: ReaderSettings,
    val saved: Progress?,
    val previousChapter: String?,
    val nextChapter: String?,
)
