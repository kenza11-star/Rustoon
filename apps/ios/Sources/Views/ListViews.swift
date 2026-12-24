import SwiftUI

struct BrowseView: View {
    @Environment(Repository.self) private var repository
    @State private var query = ""
    @State private var result: BrowseResult?
    @State private var message: String?

    var body: some View {
        List {
            ErrorText(message: message)
            if let result {
                ForEach(result.failures, id: \.providerId) { failure in
                    ErrorText(message: "\(failure.providerName): \(failure.message)")
                }
                ForEach(result.items, id: \.reference) { TitleRow(item: $0) }
                if result.items.isEmpty {
                    Text("No titles found")
                }
            } else if message == nil {
                ProgressView()
            }
        }
        .navigationTitle("Browse")
        .searchable(text: $query, prompt: "Search titles")
        // Restarting the task cancels the previous search.
        .task(id: query) {
            do {
                if !query.isEmpty { try await Task.sleep(for: .milliseconds(350)) }
                let found = try await repository.search(query)
                try Task.checkCancellation()
                result = found
                message = nil
            } catch is CancellationError {
            } catch {
                message = userMessage(error)
            }
        }
    }
}

struct LibraryView: View {
    @Environment(Repository.self) private var repository
    @State private var items: [ContentInfo] = []
    @State private var message: String?

    var body: some View {
        List {
            ErrorText(message: message)
            ForEach(items, id: \.reference) { TitleRow(item: $0) }
            if items.isEmpty && message == nil {
                Text("Your library is empty")
            }
        }
        .navigationTitle("Library")
        .onAppear { Task { await load() } }
    }

    private func load() async {
        do {
            items = try await repository.library()
            message = nil
        } catch {
            message = userMessage(error)
        }
    }
}

struct HistoryView: View {
    @Environment(Repository.self) private var repository
    @State private var entries: [HistoryEntry] = []
    @State private var message: String?

    var body: some View {
        List {
            ErrorText(message: message)
            ForEach(entries, id: \.content.reference) { entry in
                NavigationLink(value: entry.content.reference) {
                    VStack(alignment: .leading) {
                        Text(entry.content.title)
                        Text("\(entry.chapterTitle), page \(entry.progress.pageIndex + 1) of \(entry.progress.pageCount)")
                            .font(.caption)
                            .foregroundStyle(.secondary)
                    }
                }
                .swipeActions {
                    Button("Remove", role: .destructive) {
                        Task {
                            try? await repository.clearHistory(entry.content.reference)
                            await load()
                        }
                    }
                }
            }
            if entries.isEmpty && message == nil {
                Text("No reading history")
            }
        }
        .navigationTitle("History")
        .onAppear { Task { await load() } }
    }

    private func load() async {
        do {
            entries = try await repository.history()
            message = nil
        } catch {
            message = userMessage(error)
        }
    }
}

struct SettingsView: View {
    @Environment(Repository.self) private var repository
    @State private var settings: ReaderSettings?
    @State private var providers: [ProviderInfo] = []
    @State private var cacheBytes: UInt64 = 0
    @State private var message: String?

    var body: some View {
        Form {
            ErrorText(message: message)
            if settings != nil {
                Section("Reader") {
                    Picker("Reading mode", selection: binding(\.mode, .vertical)) {
                        Text("Vertical").tag(ReadingMode.vertical)
                        Text("Paged").tag(ReadingMode.horizontal)
                    }
                    Picker("Direction", selection: binding(\.direction, .leftToRight)) {
                        Text("Left to right").tag(ReadingDirection.leftToRight)
                        Text("Right to left").tag(ReadingDirection.rightToLeft)
                    }
                    Picker("Background", selection: binding(\.background, .black)) {
                        Text("Black").tag(Background.black)
                        Text("Gray").tag(Background.gray)
                        Text("White").tag(Background.white)
                    }
                    Toggle("Keep screen on", isOn: binding(\.keepScreenOn, true))
                }
            }
            Section("Sources") {
                ForEach(providers, id: \.id) { provider in
                    Toggle(isOn: Binding(
                        get: { provider.enabled },
                        set: { enabled in
                            Task { await perform { try await repository.setProviderEnabled(provider.id, enabled) } }
                        })
                    ) {
                        VStack(alignment: .leading) {
                            Text(provider.name)
                            Text(provider.attribution).font(.caption).foregroundStyle(.secondary)
                        }
                    }
                }
            }
            Section("Storage") {
                LabeledContent("Page cache", value: ByteCountFormatter.string(
                    fromByteCount: Int64(cacheBytes), countStyle: .file))
                Button("Clear cache") {
                    Task { await perform { try await repository.clearCache() } }
                }
            }
        }
        .navigationTitle("Settings")
        .onAppear { Task { await perform {} } }
    }

    private func binding<Value>(
        _ path: WritableKeyPath<ReaderSettings, Value>, _ fallback: Value
    ) -> Binding<Value> {
        Binding(
            get: { settings?[keyPath: path] ?? fallback },
            set: { value in
                guard var changed = settings else { return }
                changed[keyPath: path] = value
                settings = changed
                Task { await perform { try await repository.saveReaderSettings(changed) } }
            })
    }

    /// Runs `action`, then reloads what the screen shows.
    private func perform(_ action: () async throws -> Void) async {
        do {
            try await action()
            settings = try await repository.readerSettings()
            providers = try await repository.providers()
            cacheBytes = try await repository.cacheSizeBytes()
            message = nil
        } catch {
            message = userMessage(error)
        }
    }
}
