package dev.kynx.rustoon

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasContentDescription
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
        compose.onNodeWithText("Browse").performClick()
        compose.waitUntilAtLeastOneExists(hasText("Hujan di Atap"), 60_000)
        compose.onNodeWithText("Hujan di Atap").performClick()
        compose.waitUntilAtLeastOneExists(hasText("Chapter 1"), 10_000)
        compose.onNodeWithText("Chapter 1").performClick()
        compose.waitUntilAtLeastOneExists(hasContentDescription("Page 1"), 10_000)
    }

    @Test
    fun fixtureTitleCanBeAddedToTheLibrary() {
        compose.onNodeWithText("Browse").performClick()
        compose.waitUntilAtLeastOneExists(hasText("The Paper Lighthouse"), 60_000)
        compose.onNodeWithText("The Paper Lighthouse").performClick()
        compose.waitUntilAtLeastOneExists(hasText("Add to library"), 10_000)
        compose.onNodeWithText("Add to library").performClick()
        compose.waitUntilAtLeastOneExists(hasText("Remove from library"), 10_000)
    }
}
