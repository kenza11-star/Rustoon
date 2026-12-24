package dev.kynx.rustoon

import android.graphics.BitmapFactory
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isEnabled
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performScrollToNode
import androidx.test.platform.app.InstrumentationRegistry
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.SourceHealth
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import java.io.File
import java.io.FileInputStream

/**
 * The whole reading path against the real Pepper&Carrot site, with no fixtures:
 * catalog, details, chapter list and pages in the reader. It needs the network
 * and fails without it.
 */
@OptIn(ExperimentalTestApi::class)
class RealSourceFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun aRealComicCanBeBrowsedAndRead() {
        compose.onNodeWithText("Browse").performClick()
        await(hasText(SOURCE))
        compose.onNodeWithText(SOURCE).performScrollTo().performClick()
        await(hasText(TITLE))
        // Gives the covers, which load one by one, time to appear.
        Thread.sleep(8_000)
        screenshot("real-1-catalog")

        compose.onNodeWithText(TITLE).performClick()
        await(hasText("Add to library"))
        screenshot("real-2-details")

        val chapter = hasText(FIRST_CHAPTER, substring = true)
        compose.onNode(hasScrollToNodeAction()).performScrollToNode(chapter)
        compose.onNode(chapter).performClick()
        await(hasContentDescription("Page 1"))
        screenshot("real-3-reader-first-page")

        compose.onNode(hasScrollToIndexAction()).performScrollToIndex(1)
        await(hasContentDescription("Page 2"))
        screenshot("real-4-reader-comic-page")

        assertPageFilesAreRealImages()
    }

    @Test
    fun aPublicDomainStripCanBeRead() {
        compose.onNodeWithText("Browse").performClick()
        await(hasText("Wikimedia Commons"))
        compose.onNodeWithText("Wikimedia Commons").performScrollTo().performClick()
        await(hasText(STRIP))
        Thread.sleep(8_000)
        screenshot("commons-1-catalog")

        compose.onNodeWithText(STRIP).performClick()
        await(hasText("Add to library"))
        screenshot("commons-2-details")

        val chapter = hasText("October 1905")
        compose.onNode(hasScrollToNodeAction()).performScrollToNode(chapter)
        compose.onNode(chapter).performClick()
        await(hasContentDescription("Page 1"))
        screenshot("commons-3-reader")

        runBlocking {
            val app = InstrumentationRegistry.getInstrumentation().targetContext
                .applicationContext as RustoonApp
            val content = ContentRef("commons", "little-nemo-1905")
            val file = File(app.repository.pageFile(content, "1905-10", 0))
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeFile(file.path, bounds)
            assertTrue("page is ${bounds.outWidth} wide", bounds.outWidth >= 500)
        }
    }

    @Test
    fun theSourceManagerChecksAndSwitchesRealSources() {
        compose.onNodeWithText("Settings").performClick()
        await(hasText("Manage sources"))
        compose.onNodeWithText("Manage sources").performScrollTo().performClick()
        await(hasContentDescription("Use Rustoon samples"))

        val app = InstrumentationRegistry.getInstrumentation().targetContext
            .applicationContext as RustoonApp
        val sources = listOf("peppercarrot" to SOURCE, "commons" to "Wikimedia Commons")
        for ((id, name) in sources) {
            val check = hasContentDescription("Check $name")
            scrollTo(check)
            compose.onNode(check).performClick()
            // The button is enabled again once the live site has answered.
            compose.waitUntil(90_000) {
                compose.onAllNodes(check and isEnabled()).fetchSemanticsNodes().isNotEmpty()
            }
            await(hasContentDescription("$name status: On · Healthy"))
            val checked = runBlocking { app.repository.checkProvider(id) }
            assertEquals(SourceHealth.Healthy, checked.health)
            screenshot("manager-health-$id")
        }

        val use = hasContentDescription("Use Wikimedia Commons")
        val off = hasContentDescription("Wikimedia Commons status: Off", substring = true)
        scrollTo(use)
        compose.onNode(use).performClick()
        await(off)
        compose.onNode(use).performClick()
        compose.waitUntil(10_000) { compose.onAllNodes(off).fetchSemanticsNodes().isEmpty() }

        scrollTo(hasContentDescription("Open WEBTOON website"))
        screenshot("manager-linked")
    }

    private fun scrollTo(matcher: SemanticsMatcher) {
        compose.onNode(hasScrollToNodeAction()).performScrollToNode(matcher)
    }

    /** Every page of the chapter arrives as a decodable picture of real size. */
    private fun assertPageFilesAreRealImages() = runBlocking {
        val app = InstrumentationRegistry.getInstrumentation().targetContext
            .applicationContext as RustoonApp
        val content = ContentRef("peppercarrot", "en")
        val chapter = app.repository.details(content).chapters.first()
        var index = 0
        val count = 3
        while (index < count) {
            val file = File(app.repository.pageFile(content, chapter.id, index))
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeFile(file.path, bounds)
            assertTrue("page $index is ${bounds.outWidth} wide", bounds.outWidth >= 500)
            assertTrue("page $index is ${file.length()} bytes", file.length() > 10_000)
            index++
        }
    }

    private fun await(matcher: SemanticsMatcher) =
        compose.waitUntilAtLeastOneExists(matcher, 90_000)

    /** Saved where it survives the app being uninstalled after the tests. */
    private fun screenshot(name: String) {
        compose.waitForIdle()
        Thread.sleep(1_500)
        val output = InstrumentationRegistry.getInstrumentation().uiAutomation
            .executeShellCommand("screencap -p /data/local/tmp/rustoon-$name.png")
        // Reading to the end waits for the command to finish.
        FileInputStream(output.fileDescriptor).use { it.readBytes() }
        output.close()
    }

    private companion object {
        const val SOURCE = "Pepper&Carrot"
        const val TITLE = "Pepper&Carrot (en)"
        const val FIRST_CHAPTER = "Potion of Flight"
        const val STRIP = "Little Nemo in Slumberland (1905)"
    }
}
