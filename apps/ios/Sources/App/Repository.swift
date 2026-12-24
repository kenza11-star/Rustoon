import Foundation
import Observation

/// The app's only door to the Rust core. Synchronous core calls do disk work,
/// so they run off the main thread.
@Observable
final class Repository: @unchecked Sendable {
    @ObservationIgnored private let core: RustoonCore
    /// Progress writes run one at a time, in the order given.
    @ObservationIgnored private let writes = DispatchQueue(label: "dev.kynx.rustoon.progress")

    init(dataDirectory: URL, cacheDirectory: URL) throws {
        core = try RustoonCore.open(dataDir: dataDirectory.path, cacheDir: cacheDirectory.path)
    }

    static func standard() throws -> Repository {
        let files = FileManager.default
        let data = try files.url(
            for: .applicationSupportDirectory, in: .userDomainMask,
            appropriateFor: nil, create: true)
        let cache = try files.url(
            for: .cachesDirectory, in: .userDomainMask, appropriateFor: nil, create: true)
        return try Repository(dataDirectory: data, cacheDirectory: cache)
    }

    private func run<T: Sendable>(
        _ work: @escaping @Sendable (RustoonCore) throws -> T
    ) async throws -> T {
        let core = core
        return try await Task.detached { try work(core) }.value
    }

    private func awaitWrites() async {
        await withCheckedContinuation { done in
            writes.async { done.resume() }
        }
    }

    func search(_ query: String) async throws -> BrowseResult {
        try await core.search(providerId: nil, query: query, language: nil)
    }

    func details(_ content: ContentRef) async throws -> TitleDetails {
        await awaitWrites()
        let info = try await core.details(content: content)
        let chapters = try await core.chapters(content: content)
        return try await run {
            TitleDetails(
                info: info,
                chapters: chapters,
                saved: try $0.isInLibrary(content: content),
                latestChapterId: try $0.latestProgress(content: content)?.chapterId,
                downloaded: Set(
                    try $0.downloadStatuses(content: content)
                        .filter { $0.completed == $0.total }
                        .map(\.chapterId)))
        }
    }

    func library() async throws -> [ContentInfo] {
        try await run { try $0.library() }
    }

    func setInLibrary(_ content: ContentRef, _ saved: Bool) async throws {
        try await run { try $0.setInLibrary(content: content, saved: saved) }
    }

    func history() async throws -> [HistoryEntry] {
        await awaitWrites()
        return try await run { try $0.history(limit: 100) }
    }

    func clearHistory(_ content: ContentRef) async throws {
        await awaitWrites()
        try await run { try $0.clearHistory(content: content) }
    }

    func openChapter(_ content: ContentRef, _ chapterId: String) async throws -> ChapterSession {
        await awaitWrites()
        let pageCount = try await core.pageCount(content: content, chapterId: chapterId)
        return try await run {
            let saved = try $0.progress(content: content, chapterId: chapterId)
            return ChapterSession(
                pageCount: Int(pageCount),
                page: Int(min(saved?.pageIndex ?? 0, pageCount > 0 ? pageCount - 1 : 0)),
                settings: try $0.readerSettings(),
                previousChapter: try $0.adjacentChapter(
                    content: content, chapterId: chapterId, delta: -1),
                nextChapter: try $0.adjacentChapter(
                    content: content, chapterId: chapterId, delta: 1),
                bookmarks: Set(
                    try $0.bookmarkedPages(content: content, chapterId: chapterId).map { Int($0) }))
        }
    }

    func pageFile(_ content: ContentRef, _ chapterId: String, _ index: Int) async throws -> String {
        try await core.pageFile(content: content, chapterId: chapterId, index: UInt32(index))
    }

    func discardPageFile(_ content: ContentRef, _ chapterId: String, _ index: Int) async throws {
        try await core.discardPageFile(content: content, chapterId: chapterId, index: UInt32(index))
    }

    func saveProgress(_ content: ContentRef, _ chapterId: String, page: Int, count: Int) {
        let core = core
        writes.async {
            // A lost position write is not worth interrupting reading for.
            try? core.saveProgress(
                content: content, chapterId: chapterId,
                pageIndex: UInt32(page), pageCount: UInt32(count), pageOffset: 0)
        }
    }

    func toggleBookmark(_ content: ContentRef, _ chapterId: String, _ page: Int) async throws -> Bool {
        try await run {
            try $0.toggleBookmark(content: content, chapterId: chapterId, pageIndex: UInt32(page))
        }
    }

    func download(_ content: ContentRef, _ chapterId: String) async throws {
        _ = try await core.downloadChapter(content: content, chapterId: chapterId)
    }

    func removeDownload(_ content: ContentRef, _ chapterId: String) async throws {
        try await core.removeDownload(content: content, chapterId: chapterId)
    }

    func readerSettings() async throws -> ReaderSettings {
        try await run { try $0.readerSettings() }
    }

    func saveReaderSettings(_ settings: ReaderSettings) async throws {
        try await run { try $0.saveReaderSettings(settings: settings) }
    }

    func providers() async throws -> [ProviderInfo] {
        try await run { try $0.providers() }
    }

    func setProviderEnabled(_ id: String, _ enabled: Bool) async throws {
        try await run { try $0.setProviderEnabled(providerId: id, enabled: enabled) }
    }

    func cacheSizeBytes() async throws -> UInt64 {
        try await run { try $0.cacheSizeBytes() }
    }

    func clearCache() async throws {
        try await run { try $0.clearCache() }
    }
}

struct TitleDetails: Sendable {
    var info: ContentInfo
    var chapters: [ChapterInfo]
    var saved: Bool
    var latestChapterId: String?
    var downloaded: Set<String>
}

struct ChapterSession: Sendable {
    var pageCount: Int
    var page: Int
    var settings: ReaderSettings
    var previousChapter: String?
    var nextChapter: String?
    var bookmarks: Set<Int>
}

/// A sentence for the user. The generated error descriptions are meant for logs.
func userMessage(_ error: Error) -> String {
    switch error {
    case ApiError.NotFound: return "Not found"
    case ApiError.Network(let reason): return "Network problem: \(reason)"
    case ApiError.ProviderUnavailable(let reason): return "Source unavailable: \(reason)"
    case ApiError.NotPermitted(let reason): return "Not allowed: \(reason)"
    case ApiError.Storage(let reason): return "Storage problem: \(reason)"
    case ApiError.InvalidInput(let reason): return "Invalid request: \(reason)"
    default: return error.localizedDescription
    }
}
