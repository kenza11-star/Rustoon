import SwiftUI

struct DetailsView: View {
    @Environment(Repository.self) private var repository
    let content: ContentRef
    @State private var details: TitleDetails?
    @State private var downloading: Set<String> = []
    @State private var reading: ReadingTarget?
    @State private var message: String?

    var body: some View {
        List {
            ErrorText(message: message)
            if let details {
                Section {
                    if let description = details.info.description {
                        Text(description)
                    }
                    Text(details.info.attribution ?? details.info.licenseName)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Button(details.saved ? "Remove from library" : "Add to library") {
                        Task { await perform { try await repository.setInLibrary(content, !details.saved) } }
                    }
                    if let latest = details.latestChapterId {
                        Button("Continue reading") { reading = ReadingTarget(chapterId: latest) }
                    }
                }
                Section("Chapters") {
                    ForEach(details.chapters, id: \.id) { chapter in
                        HStack {
                            Button(chapter.title) { reading = ReadingTarget(chapterId: chapter.id) }
                            Spacer()
                            downloadButton(chapter.id, details)
                        }
                        .buttonStyle(.borderless)
                    }
                }
            } else if message == nil {
                ProgressView()
            }
        }
        .navigationTitle(details?.info.title ?? "")
        .task { await perform {} }
        .fullScreenCover(item: $reading, onDismiss: { Task { await perform {} } }) { target in
            ReaderView(content: content, firstChapterId: target.chapterId)
        }
    }

    @ViewBuilder
    private func downloadButton(_ chapterId: String, _ details: TitleDetails) -> some View {
        if downloading.contains(chapterId) {
            ProgressView()
        } else if details.downloaded.contains(chapterId) {
            Button("Remove download", systemImage: "checkmark.circle.fill") {
                Task { await perform { try await repository.removeDownload(content, chapterId) } }
            }
            .labelStyle(.iconOnly)
        } else if details.info.allowsOffline {
            Button("Download", systemImage: "arrow.down.circle") {
                downloading.insert(chapterId)
                Task {
                    await perform { try await repository.download(content, chapterId) }
                    downloading.remove(chapterId)
                }
            }
            .labelStyle(.iconOnly)
        }
    }

    private func perform(_ action: () async throws -> Void) async {
        do {
            try await action()
            details = try await repository.details(content)
            message = nil
        } catch {
            message = userMessage(error)
        }
    }
}

private struct ReadingTarget: Identifiable {
    let chapterId: String
    var id: String { chapterId }
}
