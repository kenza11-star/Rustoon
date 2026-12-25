package dev.kynx.rustoon.data

import dev.kynx.rustoon.core.ChapterInfo
import dev.kynx.rustoon.core.ContentInfo
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.DiscoverFilter
import dev.kynx.rustoon.core.HomeFeed
import dev.kynx.rustoon.core.ReadingStatus
import dev.kynx.rustoon.core.ShelfItem
import dev.kynx.rustoon.core.DownloadStatus
import dev.kynx.rustoon.core.HistoryEntry
import dev.kynx.rustoon.core.Progress
import dev.kynx.rustoon.core.ReaderSettings
import dev.kynx.rustoon.core.RustoonCore
import dev.kynx.rustoon.core.prefetchPages
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Semaphore
import kotlinx.coroutines.sync.withPermit
import kotlinx.coroutines.withContext

/**
 * The app's only door to the Rust core. Every call leaves the caller's thread,
 * because the core does disk work. Free of Android imports so it runs on a JVM.
 */
class RustoonRepository(
    private val dataDir: String,
    private val cacheDir: String,
    private val io: CoroutineDispatcher = Dispatchers.IO,
    /** Why downloads may not use the network now, or null when they may. */
    private val downloadBlocker: () -> String? = { null },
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

    suspend fun checkProvider(providerId: String) = call { it.checkProvider(providerId) }

    suspend fun setProviderEnabled(providerId: String, enabled: Boolean) =
        call { it.setProviderEnabled(providerId, enabled) }

    /** Searches enabled providers. An empty [query] lists their catalogs. */
    suspend fun search(query: String, providerId: String? = null, language: String? = null) =
        call { it.search(providerId, query, language) }

    suspend fun library() = call { it.library() }

    suspend fun shelf(): List<ShelfItem> {
        awaitWrites()
        return call { it.shelf() }
    }

    /** The last home feed, shown while a newer one is fetched. */
    @Volatile
    var lastHome: HomeFeed? = null
        private set

    suspend fun home(language: String): HomeFeed {
        awaitWrites()
        return call { it.home(language) }.also { lastHome = it }
    }

    suspend fun discover(query: String, filter: DiscoverFilter) =
        call { it.discover(query, filter) }

    suspend fun updates() = call { it.updates(200u) }

    suspend fun refreshLibrary() = call { it.refreshLibrary() }

    suspend fun migrate(from: ContentRef, to: ContentRef) {
        awaitWrites()
        call { it.migrate(from, to) }
    }

    suspend fun setReadingStatus(content: ContentRef, status: ReadingStatus) {
        awaitWrites()
        call { it.setReadingStatus(content, status) }
    }

    suspend fun categories() = call { it.categories() }

    suspend fun deleteCategory(name: String) = call { it.deleteCategory(name) }

    suspend fun setTitleCategories(content: ContentRef, names: List<String>) =
        call { it.setTitleCategories(content, names) }

    suspend fun setChaptersRead(content: ContentRef, chapterIds: List<String>, read: Boolean) {
        awaitWrites()
        call { it.setChaptersRead(content, chapterIds, read) }
    }

    suspend fun downloadItems() = call { it.downloadItems() }

    suspend fun offlineSizeBytes() = call { it.offlineSizeBytes().toLong() }

    suspend fun history(limit: Int = 100): List<HistoryEntry> {
        awaitWrites()
        return call { it.history(limit.toUInt()) }
    }

    suspend fun clearHistory(content: ContentRef) {
        awaitWrites()
        call { it.clearHistory(content) }
    }

    suspend fun coverFile(content: ContentRef) = call { it.coverFile(content) }

    suspend fun readerSettings() = call { it.readerSettings() }

    suspend fun toggleBookmark(content: ContentRef, chapterId: String, page: Int) =
        call { it.toggleBookmark(content, chapterId, page.toUInt()) }

    suspend fun exportBackup(): String {
        awaitWrites()
        return call { it.exportBackup() }
    }

    suspend fun restoreBackup(backup: String) = call { it.restoreBackup(backup) }

    suspend fun cacheSizeBytes() = call { it.cacheSizeBytes().toLong() }

    suspend fun clearCache() = call { it.clearCache() }

    private val downloadJobs = mutableMapOf<DownloadId, Job>()
    private val downloadState = MutableStateFlow(DownloadState())

    /** Downloads in progress and the last failures. */
    val downloads: StateFlow<DownloadState> = downloadState.asStateFlow()

    suspend fun downloadStatuses(content: ContentRef) =
        call { it.downloadStatuses(content).associateBy { status -> status.chapterId } }

    /** Chapters download two at a time; the rest wait their turn. */
    private val slots = Semaphore(2)

    /** Keeps running when the screen closes. A second call for the same chapter is ignored. */
    @Synchronized
    fun startDownload(content: ContentRef, chapterId: String) {
        val id = DownloadId(content, chapterId)
        if (downloadJobs[id]?.isActive == true) return
        val blocked = downloadBlocker()
        if (blocked != null) {
            downloadState.update { it.copy(failed = it.failed + (id to blocked)) }
            return
        }
        downloadState.update { it.copy(active = it.active + id, failed = it.failed - id) }
        downloadJobs[id] = writes.launch {
            try {
                slots.withPermit { core.downloadChapter(content, chapterId) }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                val reason = error.userMessage()
                downloadState.update { it.copy(failed = it.failed + (id to reason)) }
            } finally {
                downloadState.update { it.copy(active = it.active - id) }
            }
        }
    }

    /** Stops a download and keeps the pages already saved, so it can resume. */
    suspend fun pauseDownload(content: ContentRef, chapterId: String) {
        val id = DownloadId(content, chapterId)
        synchronized(this) { downloadJobs.remove(id) }?.cancelAndJoin()
        downloadState.update { it.copy(active = it.active - id) }
    }

    /** Cancels a running download and deletes what was saved of the chapter. */
    suspend fun removeDownload(content: ContentRef, chapterId: String) {
        val id = DownloadId(content, chapterId)
        synchronized(this) { downloadJobs.remove(id) }?.cancelAndJoin()
        downloadState.update { it.copy(failed = it.failed - id) }
        call { it.removeDownload(content, chapterId) }
    }

    suspend fun details(content: ContentRef): TitleDetails {
        awaitWrites()
        return call {
            TitleDetails(
                info = it.details(content),
                chapters = it.chapters(content),
                saved = it.isInLibrary(content),
                latest = it.latestProgress(content),
                downloads = it.downloadStatuses(content).associateBy { status -> status.chapterId },
                status = it.readingStatus(content),
                categories = it.titleCategories(content),
                allCategories = it.categories(),
                read = it.readChapters(content).toSet(),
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
                bookmarks = it.bookmarkedPages(content, chapterId).map { page -> page.toInt() }.toSet(),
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
    val downloads: Map<String, DownloadStatus>,
    val status: ReadingStatus,
    val categories: List<String>,
    val allCategories: List<String>,
    val read: Set<String>,
)

data class DownloadId(val content: ContentRef, val chapterId: String)

data class DownloadState(
    val active: Set<DownloadId> = emptySet(),
    val failed: Map<DownloadId, String> = emptyMap(),
)

data class ChapterSession(
    val content: ContentRef,
    val chapterId: String,
    val pageCount: Int,
    val settings: ReaderSettings,
    val saved: Progress?,
    val previousChapter: String?,
    val nextChapter: String?,
    val bookmarks: Set<Int>,
)
