package dev.kynx.rustoon.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

// Ink and paper with a rust accent.
private val Dark = darkColorScheme(
    primary = Color(0xFFFFB693),
    onPrimary = Color(0xFF55200A),
    primaryContainer = Color(0xFF75361A),
    onPrimaryContainer = Color(0xFFFFDBCC),
    secondaryContainer = Color(0xFF4F3B33),
    onSecondaryContainer = Color(0xFFFFDBCC),
    background = Color(0xFF15120F),
    onBackground = Color(0xFFEDE0D9),
    surface = Color(0xFF15120F),
    onSurface = Color(0xFFEDE0D9),
    surfaceContainer = Color(0xFF221D1A),
)

private val Light = lightColorScheme(
    primary = Color(0xFF94461F),
    onPrimary = Color.White,
    primaryContainer = Color(0xFFFFDBCC),
    onPrimaryContainer = Color(0xFF351000),
    secondaryContainer = Color(0xFFF6DDD2),
    onSecondaryContainer = Color(0xFF2B160D),
    background = Color(0xFFFFF8F5),
    onBackground = Color(0xFF221A16),
    surface = Color(0xFFFFF8F5),
    onSurface = Color(0xFF221A16),
    surfaceContainer = Color(0xFFF8EAE4),
)

@Composable
fun RustoonTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (isSystemInDarkTheme()) Dark else Light, content = content)
}
