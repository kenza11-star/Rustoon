import SwiftUI

struct RootView: View {
    var body: some View {
        TabView {
            tab { BrowseView() }
                .tabItem { Label("Browse", systemImage: "magnifyingglass") }
            tab { LibraryView() }
                .tabItem { Label("Library", systemImage: "books.vertical") }
            tab { HistoryView() }
                .tabItem { Label("History", systemImage: "clock") }
            tab { SettingsView() }
                .tabItem { Label("Settings", systemImage: "gearshape") }
        }
    }

    private func tab(@ViewBuilder content: () -> some View) -> some View {
        NavigationStack {
            content()
                .navigationDestination(for: ContentRef.self) { DetailsView(content: $0) }
        }
    }
}

struct TitleRow: View {
    let item: ContentInfo

    var body: some View {
        NavigationLink(value: item.reference) {
            VStack(alignment: .leading) {
                Text(item.title)
                Text(item.authors.joined(separator: ", "))
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }
        }
    }
}

struct ErrorText: View {
    let message: String?

    var body: some View {
        if let message {
            Text(message).foregroundStyle(.red)
        }
    }
}
