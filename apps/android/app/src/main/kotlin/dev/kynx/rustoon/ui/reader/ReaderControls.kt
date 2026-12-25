package dev.kynx.rustoon.ui.reader

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.core.Background
import dev.kynx.rustoon.core.FitMode
import dev.kynx.rustoon.core.ReaderSettings
import dev.kynx.rustoon.core.ReadingDirection
import dev.kynx.rustoon.core.ReadingMode
import dev.kynx.rustoon.R
import dev.kynx.rustoon.data.ChapterSession
import dev.kynx.rustoon.data.Preferences
import dev.kynx.rustoon.data.ReaderOrientation
import dev.kynx.rustoon.ui.components.IconAction
import dev.kynx.rustoon.ui.components.ReadingProgressIndicator
import kotlin.math.roundToInt

@Composable
fun BoxScope.ReaderTopBar(back: () -> Unit) {
    Surface(Modifier.align(Alignment.TopCenter).fillMaxWidth(), tonalElevation = 4.dp) {
        Row(Modifier.statusBarsPadding(), verticalAlignment = Alignment.CenterVertically) {
            IconAction(R.drawable.ic_back, "Back", back)
            Text("Reader", style = MaterialTheme.typography.titleMedium)
        }
    }
}

@Composable
fun BoxScope.ReaderControls(
    device: Preferences,
    onDevice: ((Preferences) -> Preferences) -> Unit,
    session: ChapterSession,
    settings: ReaderSettings,
    page: Int,
    bookmarked: Boolean,
    onToggleBookmark: () -> Unit,
    onSettings: (ReaderSettings) -> Unit,
    onJump: (Int) -> Unit,
    onChangeChapter: (String) -> Unit,
) {
    Surface(Modifier.align(Alignment.BottomCenter).fillMaxWidth(), tonalElevation = 4.dp) {
        Column(
            Modifier.navigationBarsPadding()
                .heightIn(max = 360.dp)
                .verticalScroll(rememberScrollState())
                .padding(12.dp),
        ) {
            Text("Page ${page + 1} of ${session.pageCount}")
            ReadingProgressIndicator((page + 1f) / session.pageCount.coerceAtLeast(1))
            if (session.pageCount > 1) {
                var slider by remember(page) { mutableFloatStateOf(page.toFloat()) }
                Slider(
                    value = slider,
                    onValueChange = { slider = it },
                    onValueChangeFinished = { onJump(slider.roundToInt()) },
                    valueRange = 0f..(session.pageCount - 1).toFloat(),
                    modifier = Modifier.semantics { contentDescription = "Go to page" },
                )
            }
            FilterChip(
                selected = bookmarked,
                onClick = onToggleBookmark,
                label = { Text(if (bookmarked) "Page bookmarked" else "Bookmark page") },
            )
            ReaderSettingsChoices(settings, onSettings)
            Text("Screen rotation")
            Choices(ReaderOrientation.entries, device.readerOrientation, { it.label() }) { picked ->
                onDevice { it.copy(readerOrientation = picked) }
            }
            val own = device.readerBrightness >= 0f
            FilterChip(
                selected = !own,
                onClick = {
                    onDevice { it.copy(readerBrightness = if (own) -1f else 0.5f) }
                },
                label = { Text("System brightness") },
            )
            if (own) {
                Slider(
                    value = device.readerBrightness,
                    onValueChange = { level -> onDevice { it.copy(readerBrightness = level) } },
                    valueRange = 0.05f..1f,
                    modifier = Modifier.semantics { contentDescription = "Brightness" },
                )
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                TextButton(
                    enabled = session.previousChapter != null,
                    onClick = { session.previousChapter?.let(onChangeChapter) },
                ) { Text("Previous chapter") }
                TextButton(
                    enabled = session.nextChapter != null,
                    onClick = { session.nextChapter?.let(onChangeChapter) },
                ) { Text("Next chapter") }
            }
        }
    }
}

/** Shared by the in-reader controls and the settings screen. */
@Composable
fun ReaderSettingsChoices(settings: ReaderSettings, onSettings: (ReaderSettings) -> Unit) {
    Choices(ReadingMode.entries, settings.mode, { it.label() }) {
        onSettings(settings.copy(mode = it))
    }
    if (settings.mode == ReadingMode.HORIZONTAL) {
        Choices(ReadingDirection.entries, settings.direction, { it.label() }) {
            onSettings(settings.copy(direction = it))
        }
    }
    Choices(FitMode.entries, settings.fit, { it.label() }) { onSettings(settings.copy(fit = it)) }
    Choices(Background.entries, settings.background, { it.label() }) {
        onSettings(settings.copy(background = it))
    }
    FilterChip(
        selected = settings.keepScreenOn,
        onClick = { onSettings(settings.copy(keepScreenOn = !settings.keepScreenOn)) },
        label = { Text("Keep screen on") },
    )
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun <T> Choices(options: List<T>, selected: T, label: (T) -> String, onPick: (T) -> Unit) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        options.forEach { option ->
            FilterChip(
                selected = option == selected,
                onClick = { onPick(option) },
                label = { Text(label(option)) },
            )
        }
    }
}

private fun ReaderOrientation.label() = when (this) {
    ReaderOrientation.AUTO -> "Auto"
    ReaderOrientation.PORTRAIT -> "Portrait"
    ReaderOrientation.LANDSCAPE -> "Landscape"
}

private fun ReadingMode.label() = when (this) {
    ReadingMode.VERTICAL -> "Vertical"
    ReadingMode.HORIZONTAL -> "Paged"
}

private fun ReadingDirection.label() = when (this) {
    ReadingDirection.LEFT_TO_RIGHT -> "Left to right"
    ReadingDirection.RIGHT_TO_LEFT -> "Right to left"
}

private fun FitMode.label() = when (this) {
    FitMode.WIDTH -> "Fit width"
    FitMode.HEIGHT -> "Fit height"
    FitMode.SCREEN -> "Fit screen"
}

private fun Background.label() = when (this) {
    Background.BLACK -> "Black"
    Background.GRAY -> "Gray"
    Background.WHITE -> "White"
}
