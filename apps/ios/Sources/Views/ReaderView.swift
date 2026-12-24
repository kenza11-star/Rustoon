import ImageIO
import SwiftUI
import UIKit

struct ReaderView: View {
    @Environment(Repository.self) private var repository
    @Environment(\.dismiss) private var dismiss
    let content: ContentRef
    @State private var chapterId: String
    @State private var session: ChapterSession?
    @State private var page = 0
    @State private var visible: Int?
    @State private var message: String?

    init(content: ContentRef, firstChapterId: String) {
        self.content = content
        _chapterId = State(initialValue: firstChapterId)
    }

    var body: some View {
        NavigationStack {
            Group {
                if let session {
                    pages(session)
                } else if let message {
                    ErrorText(message: message).padding()
                } else {
                    ProgressView()
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(backgroundColor)
            .navigationTitle(session.map { "\(page + 1) of \($0.pageCount)" } ?? "")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { readerToolbar }
        }
        .task(id: chapterId) { await open() }
        .onDisappear { UIApplication.shared.isIdleTimerDisabled = false }
    }

    private var backgroundColor: Color {
        switch session?.settings.background {
        case .white?: return .white
        case .gray?: return .gray
        default: return .black
        }
    }

    @ViewBuilder
    private func pages(_ session: ChapterSession) -> some View {
        if session.settings.mode == .vertical {
            ScrollView {
                LazyVStack(spacing: 0) {
                    ForEach(0..<session.pageCount, id: \.self) { index in
                        PageView(content: content, chapterId: chapterId, index: index)
                            .id(index)
                    }
                    // A short last page never reaches the top of the screen.
                    Color.clear.frame(height: 1)
                        .onAppear { if visible != nil { show(session.pageCount - 1) } }
                }
                .scrollTargetLayout()
            }
            .scrollPosition(id: $visible, anchor: .top)
            .onChange(of: visible) { _, index in
                if let index { show(index) }
            }
            .id(chapterId)
        } else {
            GeometryReader { space in
                PageView(content: content, chapterId: chapterId, index: page)
                    .id("\(chapterId)/\(page)")
                    .frame(width: space.size.width, height: space.size.height)
                    .contentShape(Rectangle())
                    .onTapGesture(coordinateSpace: .local) { point in
                        if point.x < space.size.width / 3 {
                            turn(.left)
                        } else if point.x > space.size.width * 2 / 3 {
                            turn(.right)
                        }
                    }
                    .gesture(DragGesture(minimumDistance: 40).onEnded { drag in
                        turn(drag.translation.width < 0 ? .right : .left)
                    })
                    .accessibilityAction(named: "Page left") { turn(.left) }
                    .accessibilityAction(named: "Page right") { turn(.right) }
            }
        }
    }

    @ToolbarContentBuilder
    private var readerToolbar: some ToolbarContent {
        ToolbarItem(placement: .topBarLeading) {
            Button("Close") { dismiss() }
        }
        ToolbarItem(placement: .topBarTrailing) {
            Button(
                "Bookmark",
                systemImage: session?.bookmarks.contains(page) == true ? "bookmark.fill" : "bookmark"
            ) {
                Task { await toggleBookmark() }
            }
        }
        ToolbarItemGroup(placement: .bottomBar) {
            Button("Previous chapter") { move(to: session?.previousChapter) }
                .disabled(session?.previousChapter == nil)
            Spacer()
            Button("Next chapter") { move(to: session?.nextChapter) }
                .disabled(session?.nextChapter == nil)
        }
    }

    private func open() async {
        session = nil
        visible = nil
        message = nil
        do {
            let opened = try await repository.openChapter(content, chapterId)
            try Task.checkCancellation()
            UIApplication.shared.isIdleTimerDisabled = opened.settings.keepScreenOn
            page = opened.page
            session = opened
            repository.saveProgress(content, chapterId, page: page, count: opened.pageCount)
            visible = opened.page
        } catch is CancellationError {
        } catch {
            message = userMessage(error)
        }
    }

    private func show(_ index: Int) {
        guard let session, index >= 0, index < session.pageCount, index != page else { return }
        page = index
        repository.saveProgress(content, chapterId, page: index, count: session.pageCount)
    }

    private func turn(_ side: TapSide) {
        guard let session else { return }
        let step = tapStep(
            page: UInt32(page), pageCount: UInt32(session.pageCount),
            mode: session.settings.mode, direction: session.settings.direction, side: side)
        switch step {
        case .page(let index): show(Int(index))
        case .previousChapter: move(to: session.previousChapter)
        case .nextChapter: move(to: session.nextChapter)
        }
    }

    private func move(to chapter: String?) {
        if let chapter { chapterId = chapter }
    }

    private func toggleBookmark() async {
        let index = page
        guard let on = try? await repository.toggleBookmark(content, chapterId, index) else { return }
        if on {
            session?.bookmarks.insert(index)
        } else {
            session?.bookmarks.remove(index)
        }
    }
}

/// One page. It holds its bitmap only while SwiftUI keeps the view alive.
private struct PageView: View {
    @Environment(Repository.self) private var repository
    let content: ContentRef
    let chapterId: String
    let index: Int
    @State private var image: UIImage?
    @State private var message: String?
    @State private var attempt = 0

    var body: some View {
        Group {
            if let image {
                Image(uiImage: image)
                    .resizable()
                    .scaledToFit()
                    .accessibilityLabel("Page \(index + 1)")
            } else if let message {
                VStack {
                    ErrorText(message: message)
                    Button("Retry") { Task { await retry() } }
                }
                .frame(maxWidth: .infinity, minHeight: 300)
            } else {
                ProgressView().frame(maxWidth: .infinity, minHeight: 300)
            }
        }
        .task(id: attempt) { await load() }
        .onDisappear { image = nil }
        .onAppear { if image == nil && message == nil { attempt += 1 } }
    }

    private func load() async {
        do {
            let path = try await repository.pageFile(content, chapterId, index)
            guard let decoded = await Task.detached(operation: { decodePage(path) }).value else {
                message = "The page is not a readable image"
                return
            }
            image = decoded
            message = nil
        } catch {
            if !Task.isCancelled { message = userMessage(error) }
        }
    }

    private func retry() async {
        try? await repository.discardPageFile(content, chapterId, index)
        message = nil
        attempt += 1
    }
}

/// Decodes at most 4096 pixels on the long side, so a tall strip cannot
/// exhaust memory.
private func decodePage(_ path: String) -> UIImage? {
    let url = URL(fileURLWithPath: path) as CFURL
    let options: [CFString: Any] = [
        kCGImageSourceCreateThumbnailFromImageAlways: true,
        kCGImageSourceThumbnailMaxPixelSize: 4096,
        kCGImageSourceCreateThumbnailWithTransform: true,
    ]
    guard let source = CGImageSourceCreateWithURL(url, nil),
        let image = CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary)
    else { return nil }
    return UIImage(cgImage: image)
}
