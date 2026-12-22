package dev.kynx.rustoon

import androidx.compose.ui.test.ExperimentalTestApi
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
    fun fixtureTitleCanBeAddedToTheLibrary() {
        compose.waitUntilAtLeastOneExists(hasText("The Paper Lighthouse"), 10_000)
        compose.onNodeWithText("The Paper Lighthouse").performClick()
        compose.waitUntilAtLeastOneExists(hasText("Add to library"), 10_000)
        compose.onNodeWithText("Add to library").performClick()
        compose.waitUntilAtLeastOneExists(hasText("Remove from library"), 10_000)
    }
}
