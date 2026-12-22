package dev.kynx.rustoon

import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import org.junit.Rule
import org.junit.Test

class HealthCheckTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun screenShowsHealthReportFromRust() {
        compose.onNodeWithText("Rust core 0.1.0: OK").assertExists()
    }
}
