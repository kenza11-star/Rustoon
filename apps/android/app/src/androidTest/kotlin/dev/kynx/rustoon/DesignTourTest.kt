package dev.kynx.rustoon

import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.ReadingStatus
import dev.kynx.rustoon.data.ThemeMode
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test

/**
 * Walks every destination in the light and the dark theme with a real series in
 * My Series and a real download, and keeps a screenshot of each. Needs the
 * network. It uses the Indonesian edition so other tests keep a clean slate.
 */
class DesignTourTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private val series = ContentRef("peppercarrot", "id")
    private val title = "Pepper&Carrot (id)"

    @Test
    fun everyDestinationWorksInBothThemes() {
        prepare()
        val preferences = rustoonApp().preferences
        try {
            for (theme in listOf(ThemeMode.LIGHT, ThemeMode.DARK)) {
                preferences.change { it.copy(theme = theme, name = "Ayu", language = "id") }
                tour(theme.name.lowercase())
            }
        } finally {
            preferences.change { it.copy(theme = ThemeMode.SYSTEM, name = "", language = "en") }
        }
    }

    /** A saved series with a reading place, a category and one downloaded chapter. */
    private fun prepare() = runBlocking {
        val repository = rustoonApp().repository
        val details = repository.details(series)
        val chapter = details.chapters.first().id
        repository.setReadingStatus(series, ReadingStatus.READING)
        repository.setTitleCategories(series, listOf("Favorit"))
        val session = repository.openChapter(series, chapter)
        repository.saveProgress(series, chapter, 1, session.pageCount)
        repository.startDownload(series, chapter)
        withTimeout(120_000) {
            while (repository.downloadItems().none { it.status.completed >= it.status.total }) {
                assertTrue(repository.downloads.value.failed.toString(),
                    repository.downloads.value.failed.isEmpty())
                delay(500)
            }
        }
        assertTrue(repository.offlineSizeBytes() > 0)
        assertEquals(1, repository.shelf().count { it.content.reference == series })
    }

    private fun tour(theme: String) {
        fun shot(name: String) = compose.screenshot("ui-$theme-$name")

        compose.tab("Home")
        compose.await(hasText("Featured"))
        Thread.sleep(8_000)
        shot("1-home")

        compose.tab("Discover")
        compose.await(hasText("titles.", substring = true))
        Thread.sleep(6_000)
        shot("2-discover")
        compose.onNodeWithContentDescription("Filters").performClick()
        compose.await(hasText("Content type"))
        shot("2-discover-filters")
        compose.onNodeWithText("Done").performScrollTo().performClick()

        compose.tab("My Series")
        compose.await(hasText(title))
        Thread.sleep(2_000)
        shot("3-my-series")

        compose.onNodeWithText(title).performClick()
        compose.await(hasText("In My Series"))
        Thread.sleep(2_000)
        shot("4-details")
        compose.onNodeWithText("Continue").performClick()
        compose.await(hasContentDescription("Page", substring = true))
        compose.onRoot().performTouchInput { click(center) }
        compose.await(hasText("Bookmark", substring = true))
        shot("5-reader-controls")
        back()
        back()

        compose.tab("Downloads")
        compose.await(hasText("Downloaded,", substring = true))
        shot("6-downloads")

        compose.tab("Profile")
        compose.await(hasText("Appearance"))
        shot("7-profile")
        compose.onNodeWithText("Manage sources").performScrollTo().performClick()
        compose.await(hasContentDescription("Use Rustoon samples"))
        shot("8-sources")
        compose.onNodeWithText("Migration").performClick()
        compose.await(hasText(title))
        shot("8-migration")
        back()

        compose.tab("Home")
        compose.onNodeWithContentDescription("Updates").performClick()
        compose.await(hasText("No new chapters"))
        shot("9-updates")
        back()
    }

    private fun back() {
        compose.activityRule.scenario.onActivity { it.onBackPressedDispatcher.onBackPressed() }
        compose.waitForIdle()
    }
}
