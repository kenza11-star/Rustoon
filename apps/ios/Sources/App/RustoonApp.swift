import SwiftUI

@main
struct RustoonApp: App {
    @State private var repository = Result { try Repository.standard() }

    var body: some Scene {
        WindowGroup {
            switch repository {
            case .success(let repository):
                RootView().environment(repository)
            case .failure(let error):
                ContentUnavailableView(
                    "Rustoon could not start",
                    systemImage: "exclamationmark.triangle",
                    description: Text(userMessage(error)))
            }
        }
    }
}
