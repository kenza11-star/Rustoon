// Runs the generated Kotlin bindings and the app's repository on a desktop JVM
// against the real Rust library. See tools/test-kotlin-bridge.sh.
import dev.kynx.rustoon.core.ApiException
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.ReadingDirection
import dev.kynx.rustoon.core.ReadingMode
import dev.kynx.rustoon.core.TapSide
import dev.kynx.rustoon.core.TapStep
import dev.kynx.rustoon.core.tapStep
import dev.kynx.rustoon.core.healthCheck
import dev.kynx.rustoon.data.Position
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.sampleSize
import dev.kynx.rustoon.data.verticalPosition
import java.nio.file.Files
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val dir = Files.createTempDirectory("rustoon-bridge").toFile()
    try {
        println("health: ${healthCheck()}")
        val first = RustoonRepository(dir.absolutePath, dir.resolve("cache").absolutePath)
        check(first.providers().map { it.id } == listOf("demo", "peppercarrot"))
        first.setProviderEnabled("peppercarrot", false) // no network in this test
        val found = first.search("")
        check(found.items.size == 3 && found.failures.isEmpty()) { "browse: $found" }
        val title = found.items.first { it.reference.contentId == "paper-lighthouse" }.reference
        first.setInLibrary(title, true)
        first.saveProgress(title, "ch1", 3, 8, 0.5f)

        // A second instance stands in for an app restart.
        val second = RustoonRepository(dir.absolutePath, dir.resolve("cache").absolutePath)
        check(second.library().single().reference == title) { "library entry lost" }
        val details = second.details(title)
        check(details.saved && details.latest?.pageIndex == 3u) { "progress lost: $details" }

        val session = second.openChapter(title, "ch1")
        check(session.pageCount == 8 && session.saved?.pageOffset == 0.5f) { "session: $session" }
        check(session.previousChapter == null && session.nextChapter == "ch2")
        val page = java.io.File(second.pageFile(title, "ch1", 0))
        check(page.readBytes().copyOfRange(1, 4).decodeToString() == "PNG") { "not an image" }
        second.prefetch(title, "ch1", 0, session.pageCount)
        check(dir.resolve("cache/pages").listFiles()!!.size == 3) { "bounded prefetch" }

        second.saveReaderSettings(
            session.settings.copy(
                mode = ReadingMode.HORIZONTAL,
                direction = ReadingDirection.RIGHT_TO_LEFT,
            ),
        )
        check(second.openChapter(title, "ch1").settings.mode == ReadingMode.HORIZONTAL)
        val step = tapStep(
            0u,
            8u,
            ReadingMode.HORIZONTAL,
            ReadingDirection.RIGHT_TO_LEFT,
            TapSide.LEFT,
        )
        check(step == TapStep.Page(1u)) { "right to left: $step" }

        check(verticalPosition(2, 50, 200, false, 8) == Position(2, 0.25f))
        check(verticalPosition(6, 50, 200, true, 8) == Position(7, 0f))
        check(sampleSize(800, 1200, 1080) == 1 && sampleSize(2400, 3600, 1080) == 2)
        check(sampleSize(800, 40_000, 1080) == 2) { "tall strips are bounded" }

        val missing = runCatching { second.details(ContentRef("demo", "missing")) }
        check(missing.exceptionOrNull() is ApiException.NotFound) { "typed error expected" }
        println("kotlin bridge: OK")
    } finally {
        dir.deleteRecursively()
    }
}
