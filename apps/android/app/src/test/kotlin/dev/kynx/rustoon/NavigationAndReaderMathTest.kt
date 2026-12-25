package dev.kynx.rustoon

import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.data.Position
import dev.kynx.rustoon.data.sampleSize
import dev.kynx.rustoon.data.verticalPosition
import dev.kynx.rustoon.ui.Screen
import org.junit.Assert.assertEquals
import org.junit.Test

class NavigationAndReaderMathTest {
    private val content = ContentRef("demo", "a/b?c=1")

    @Test
    fun everyScreenSurvivesSaveAndRestore() {
        listOf(
            Screen.Main,
            Screen.Providers,
            Screen.Updates,
            Screen.History,
            Screen.Details(content),
            Screen.Chapter(content, "ch 1"),
        ).forEach { assertEquals(it, Screen.decode(it.encode())) }
    }

    @Test
    fun damagedStateFallsBackToTheMainScreen() {
        assertEquals(Screen.Main, Screen.decode("chapter\u0001demo"))
        assertEquals(Screen.Main, Screen.decode(""))
    }

    @Test
    fun positionFollowsTheFirstVisiblePage() {
        assertEquals(Position(2, 0.25f), verticalPosition(2, 50, 200, false, 8))
        assertEquals(Position(7, 0f), verticalPosition(6, 50, 200, true, 8))
        assertEquals(Position(0, 0f), verticalPosition(0, 0, 0, false, 0))
    }

    @Test
    fun largePagesAreSubsampled() {
        assertEquals(1, sampleSize(800, 1200, 1080))
        assertEquals(2, sampleSize(2400, 3600, 1080))
        assertEquals(2, sampleSize(800, 40_000, 1080))
    }
}
