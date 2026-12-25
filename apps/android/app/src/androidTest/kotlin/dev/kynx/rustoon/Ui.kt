package dev.kynx.rustoon

import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performScrollToNode
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.test.platform.app.InstrumentationRegistry
import java.io.FileInputStream

internal fun rustoonApp() =
    InstrumentationRegistry.getInstrumentation().targetContext.applicationContext as RustoonApp

/** A destination in the bottom bar. Screen headings may carry the same words. */
internal fun ComposeTestRule.tab(label: String) {
    onNode(hasText(label) and isSelectable()).performClick()
}

internal fun ComposeTestRule.await(matcher: SemanticsMatcher, timeout: Long = 90_000) {
    waitUntil(timeout) { onAllNodes(matcher).fetchSemanticsNodes().isNotEmpty() }
}

/** Picks one source on Discover, so its titles are the only ones listed. */
internal fun ComposeTestRule.discoverSource(name: String) {
    tab("Discover")
    val chip = hasContentDescription("Source $name")
    await(chip)
    onNode(chip).performScrollTo().performClick()
}

internal fun ComposeTestRule.scrollTo(matcher: SemanticsMatcher) {
    onNode(hasScrollToNodeAction()).performScrollToNode(matcher)
}

/** Saved where it survives the app being uninstalled after the tests. */
internal fun ComposeTestRule.screenshot(name: String) {
    waitForIdle()
    Thread.sleep(1_500)
    val output = InstrumentationRegistry.getInstrumentation().uiAutomation
        .executeShellCommand("screencap -p /data/local/tmp/rustoon-$name.png")
    // Reading to the end waits for the command to finish.
    FileInputStream(output.fileDescriptor).use { it.readBytes() }
    output.close()
}
