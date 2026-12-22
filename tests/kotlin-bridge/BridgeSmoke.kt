// Runs the generated Kotlin bindings and the app's repository on a desktop JVM
// against the real Rust library. See tools/test-kotlin-bridge.sh.
import dev.kynx.rustoon.core.ApiException
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.healthCheck
import dev.kynx.rustoon.data.RustoonRepository
import java.nio.file.Files
import kotlinx.coroutines.runBlocking

fun main() = runBlocking {
    val dir = Files.createTempDirectory("rustoon-bridge").toFile()
    try {
        println("health: ${healthCheck()}")
        val first = RustoonRepository(dir.absolutePath)
        val title = first.catalog().first().reference
        first.setInLibrary(title, true)
        first.saveProgress(title, "ch1", 3, 8, 0.5f)

        // A second instance stands in for an app restart.
        val second = RustoonRepository(dir.absolutePath)
        check(second.library().single().reference == title) { "library entry lost" }
        val details = second.details(title)
        check(details.saved && details.latest?.pageIndex == 3u) { "progress lost: $details" }

        val missing = runCatching { second.details(ContentRef("demo", "missing")) }
        check(missing.exceptionOrNull() is ApiException.NotFound) { "typed error expected" }
        println("kotlin bridge: OK")
    } finally {
        dir.deleteRecursively()
    }
}
