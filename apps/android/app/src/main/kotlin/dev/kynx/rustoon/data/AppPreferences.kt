package dev.kynx.rustoon.data

import android.content.Context
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update

enum class ThemeMode { SYSTEM, LIGHT, DARK }

enum class ReaderOrientation { AUTO, PORTRAIT, LANDSCAPE }

/** Choices about this device's screens. Reading data lives in the Rust core. */
data class Preferences(
    val theme: ThemeMode = ThemeMode.SYSTEM,
    val name: String = "",
    /** Preferred edition when a source offers several languages. */
    val language: String = "en",
    val wifiOnlyDownloads: Boolean = false,
    /** Below zero follows the system brightness. */
    val readerBrightness: Float = -1f,
    val readerOrientation: ReaderOrientation = ReaderOrientation.AUTO,
    val libraryAsGrid: Boolean = true,
)

class AppPreferences(context: Context) {
    private val store = context.getSharedPreferences("app", Context.MODE_PRIVATE)
    private val state = MutableStateFlow(read())
    val values: StateFlow<Preferences> = state.asStateFlow()

    fun change(edit: (Preferences) -> Preferences) {
        state.update(edit)
        val value = state.value
        store.edit()
            .putString("theme", value.theme.name)
            .putString("name", value.name)
            .putString("language", value.language)
            .putBoolean("wifiOnly", value.wifiOnlyDownloads)
            .putFloat("brightness", value.readerBrightness)
            .putString("orientation", value.readerOrientation.name)
            .putBoolean("grid", value.libraryAsGrid)
            .apply()
    }

    private fun read(): Preferences {
        val default = Preferences()
        return Preferences(
            theme = ThemeMode.entries.find { it.name == store.getString("theme", null) }
                ?: default.theme,
            name = store.getString("name", null) ?: default.name,
            language = store.getString("language", null) ?: default.language,
            wifiOnlyDownloads = store.getBoolean("wifiOnly", default.wifiOnlyDownloads),
            readerBrightness = store.getFloat("brightness", default.readerBrightness),
            readerOrientation = ReaderOrientation.entries
                .find { it.name == store.getString("orientation", null) }
                ?: default.readerOrientation,
            libraryAsGrid = store.getBoolean("grid", default.libraryAsGrid),
        )
    }
}
