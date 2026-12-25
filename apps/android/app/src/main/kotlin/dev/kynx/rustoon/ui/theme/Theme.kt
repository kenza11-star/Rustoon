package dev.kynx.rustoon.ui.theme

import androidx.activity.compose.LocalActivity
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowCompat

/** The brand palette. Screens use the color scheme, not these, except [Brand.Orange]. */
object Brand {
    val Orange = Color(0xFFFF7135)
    val OrangeSoft = Color(0xFFFF8A50)
    val Peach = Color(0xFFFFAA73)

    /** Text on orange. White on this orange is too faint to read. */
    val Ink = Color(0xFF211D19)
}

/** One spacing scale for every screen. */
object Space {
    val xs = 4.dp
    val s = 8.dp
    val m = 12.dp
    val l = 16.dp
    val xl = 24.dp
}

private val Dark = darkColorScheme(
    primary = Brand.OrangeSoft,
    onPrimary = Brand.Ink,
    primaryContainer = Brand.Orange,
    onPrimaryContainer = Brand.Ink,
    secondary = Brand.Peach,
    onSecondary = Brand.Ink,
    secondaryContainer = Color(0xFF3D2A20),
    onSecondaryContainer = Color(0xFFFFD9C4),
    background = Color(0xFF121212),
    onBackground = Color.White,
    surface = Color(0xFF121212),
    onSurface = Color.White,
    onSurfaceVariant = Color(0xFFA6A6A6),
    surfaceVariant = Color(0xFF242424),
    surfaceContainerLowest = Color(0xFF121212),
    surfaceContainerLow = Color(0xFF171717),
    surfaceContainer = Color(0xFF171717),
    surfaceContainerHigh = Color(0xFF242424),
    surfaceContainerHighest = Color(0xFF2C2C2C),
    outline = Color(0xFF6E6A67),
    outlineVariant = Color(0xFF333333),
)

private val Light = lightColorScheme(
    // Darker than the brand orange, so orange words stay readable on cream.
    primary = Color(0xFFA8430F),
    onPrimary = Color.White,
    primaryContainer = Brand.Orange,
    onPrimaryContainer = Brand.Ink,
    secondary = Color(0xFF8A4A26),
    onSecondary = Color.White,
    secondaryContainer = Color(0xFFFFDFCB),
    onSecondaryContainer = Color(0xFF3A1C0B),
    background = Color(0xFFFFF4E8),
    onBackground = Brand.Ink,
    surface = Color(0xFFFFF4E8),
    onSurface = Brand.Ink,
    onSurfaceVariant = Color(0xFF66594F),
    surfaceVariant = Color(0xFFF6E6D6),
    surfaceContainerLowest = Color.White,
    surfaceContainerLow = Color.White,
    surfaceContainer = Color.White,
    surfaceContainerHigh = Color.White,
    surfaceContainerHighest = Color(0xFFF6E6D6),
    outline = Color(0xFF8C7B6E),
    outlineVariant = Color(0xFFE8D8C8),
)

private val Base = Typography()

/** A serif for names and headings, the system face for everything read at length. */
private val Type = Typography(
    headlineMedium = Base.headlineMedium.copy(fontFamily = FontFamily.Serif, fontWeight = FontWeight.Bold),
    headlineSmall = Base.headlineSmall.copy(fontFamily = FontFamily.Serif, fontWeight = FontWeight.Bold),
    titleLarge = Base.titleLarge.copy(fontFamily = FontFamily.Serif, fontWeight = FontWeight.Bold),
    titleMedium = Base.titleMedium.copy(fontWeight = FontWeight.SemiBold),
    labelSmall = Base.labelSmall.copy(letterSpacing = 0.2.sp),
)

private val Radii = Shapes(
    extraSmall = RoundedCornerShape(6.dp),
    small = RoundedCornerShape(8.dp),
    medium = RoundedCornerShape(12.dp),
    large = RoundedCornerShape(16.dp),
    extraLarge = RoundedCornerShape(24.dp),
)

@Composable
fun RustoonTheme(dark: Boolean, content: @Composable () -> Unit) {
    val view = LocalView.current
    val window = LocalActivity.current?.window
    // The system bar icons follow the app's theme, which may differ from the device's.
    SideEffect {
        window?.let {
            val bars = WindowCompat.getInsetsController(it, view)
            bars.isAppearanceLightStatusBars = !dark
            bars.isAppearanceLightNavigationBars = !dark
        }
    }
    MaterialTheme(
        colorScheme = if (dark) Dark else Light,
        typography = Type,
        shapes = Radii,
        content = content,
    )
}
