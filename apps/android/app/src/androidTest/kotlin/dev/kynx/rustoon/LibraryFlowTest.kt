package dev.kynx.rustoon

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToNodeAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dev.kynx.rustoon.core.HealthStatus
import dev.kynx.rustoon.core.healthCheck
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test

@OptIn(ExperimentalTestApi::class)
class LibraryFlowTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun rustCoreAnswers() {
        assertEquals(HealthStatus.OK, healthCheck().status)
    }

    @Test
    fun aSampleChapterOpensOnItsFirstPage() {
        openSample("Hujan di Atap")
        val chapter = hasText("Chapter 1")
        compose.await(hasText("Add to My Series") or hasText("In My Series"))
        compose.scrollTo(chapter)
        compose.onNode(chapter).performClick()
        compose.await(hasContentDescription("Page 1"))
    }

    @Test
    fun fixtureTitleCanBeAddedToTheLibrary() {
        openSample("The Paper Lighthouse")
        compose.await(hasText("Add to My Series"))
        compose.onNodeWithText("Add to My Series").performClick()
        compose.await(hasText("In My Series"))
    }

    private fun openSample(title: String) {
        compose.discoverSource("Rustoon samples")
        compose.await(hasScrollToNodeAction())
        compose.await(hasText("titles.", substring = true))
        compose.scrollTo(hasText(title))
        compose.onNodeWithText(title).performClick()
    }
}
