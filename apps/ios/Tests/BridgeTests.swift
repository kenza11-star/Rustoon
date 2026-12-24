import XCTest

@testable import Rustoon

/// The bridge to the Rust core, exercised on a simulator.
final class BridgeTests: XCTestCase {
    func testHealth() {
        XCTAssertEqual(healthCheck().status, .ok)
    }

    func testReadingSurvivesReopening() async throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        let data = root.appendingPathComponent("data")
        let cache = root.appendingPathComponent("cache")

        let first = try Repository(dataDirectory: data, cacheDirectory: cache)
        try await first.setProviderEnabled("peppercarrot", false)  // no network in tests
        let found = try await first.search("")
        XCTAssertEqual(found.items.count, 3)
        let title = try XCTUnwrap(
            found.items.first { $0.reference.contentId == "paper-lighthouse" }
        ).reference
        try await first.setInLibrary(title, true)
        first.saveProgress(title, "ch1", page: 3, count: 8)
        _ = try await first.history()  // waits for the write

        let second = try Repository(dataDirectory: data, cacheDirectory: cache)
        let library = try await second.library()
        XCTAssertEqual(library.map(\.reference), [title])
        let session = try await second.openChapter(title, "ch1")
        XCTAssertEqual(session.page, 3)
        XCTAssertEqual(session.nextChapter, "ch2")
        let path = try await second.pageFile(title, "ch1", 0)
        XCTAssertTrue(FileManager.default.fileExists(atPath: path))
    }

    /// The table every platform runs.
    func testSharedReaderCases() throws {
        let url = try XCTUnwrap(
            Bundle(for: BridgeTests.self).url(forResource: "reader_steps", withExtension: "tsv"))
        let lines = try String(contentsOf: url, encoding: .utf8)
            .split(separator: "\n")
            .filter { !$0.hasPrefix("#") }
        XCTAssertGreaterThanOrEqual(lines.count, 12)
        for line in lines {
            let fields = line.split(separator: "\t").map(String.init)
            let expected: TapStep
            switch fields[5] {
            case "previous": expected = .previousChapter
            case "next": expected = .nextChapter
            default: expected = .page(index: try XCTUnwrap(UInt32(fields[5])))
            }
            let actual = tapStep(
                page: try XCTUnwrap(UInt32(fields[0])),
                pageCount: try XCTUnwrap(UInt32(fields[1])),
                mode: fields[2] == "vertical" ? .vertical : .horizontal,
                direction: fields[3] == "rtl" ? .rightToLeft : .leftToRight,
                side: fields[4] == "right" ? .right : .left)
            XCTAssertEqual(actual, expected, String(line))
        }
    }
}
