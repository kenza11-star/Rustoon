package dev.kynx.rustoon

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.kynx.rustoon.data.ThemeMode
import dev.kynx.rustoon.ui.RustoonRoot
import dev.kynx.rustoon.ui.theme.RustoonTheme

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val app = application as RustoonApp
        setContent {
            val preferences by app.preferences.values.collectAsStateWithLifecycle()
            val dark = when (preferences.theme) {
                ThemeMode.SYSTEM -> isSystemInDarkTheme()
                ThemeMode.LIGHT -> false
                ThemeMode.DARK -> true
            }
            RustoonTheme(dark) {
                Surface(Modifier.fillMaxSize()) { RustoonRoot(app.repository, app.preferences) }
            }
        }
    }
}
