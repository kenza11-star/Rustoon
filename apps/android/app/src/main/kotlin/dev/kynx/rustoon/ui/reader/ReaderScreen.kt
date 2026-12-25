package dev.kynx.rustoon.ui.reader

import android.content.pm.ActivityInfo
import androidx.activity.compose.LocalActivity
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.kynx.rustoon.core.Background
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.ReadingMode
import dev.kynx.rustoon.data.AppPreferences
import dev.kynx.rustoon.data.ChapterSession
import dev.kynx.rustoon.data.ReaderOrientation
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.Loaded
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

@Composable
fun ReaderScreen(
    repository: RustoonRepository,
    preferences: AppPreferences,
    content: ContentRef,
    chapterId: String,
    back: () -> Unit,
    onChangeChapter: (String) -> Unit,
) {
    Loaded(content, chapterId, load = { repository.openChapter(content, chapterId) }) { session ->
        Reader(repository, preferences, session, back, onChangeChapter)
    }
}

@Composable
private fun Reader(
    repository: RustoonRepository,
    preferences: AppPreferences,
    session: ChapterSession,
    back: () -> Unit,
    onChangeChapter: (String) -> Unit,
) {
    val device by preferences.values.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    val last = (session.pageCount - 1).coerceAtLeast(0)
    var settings by remember { mutableStateOf(session.settings) }
    var page by rememberSaveable {
        mutableIntStateOf((session.saved?.pageIndex?.toInt() ?: 0).coerceIn(0, last))
    }
    var offset by rememberSaveable { mutableFloatStateOf(session.saved?.pageOffset ?: 0f) }
    var controls by rememberSaveable { mutableStateOf(false) }
    var jumpTo by remember { mutableStateOf<Int?>(null) }
    var bookmarks by remember { mutableStateOf(session.bookmarks) }

    fun save() {
        repository.saveProgress(session.content, session.chapterId, page, session.pageCount, offset)
    }

    // Debounced while reading; immediately when leaving the reader or the app.
    LaunchedEffect(page, offset) {
        delay(400)
        save()
    }
    LifecycleEventEffect(Lifecycle.Event.ON_STOP) { save() }
    DisposableEffect(Unit) { onDispose { save() } }

    LaunchedEffect(page) {
        repository.prefetch(session.content, session.chapterId, page, session.pageCount)
    }

    val view = LocalView.current
    DisposableEffect(view, settings.keepScreenOn) {
        view.keepScreenOn = settings.keepScreenOn
        onDispose { view.keepScreenOn = false }
    }

    // Brightness and orientation apply to the reader only.
    val activity = LocalActivity.current
    DisposableEffect(activity, device.readerBrightness) {
        fun brightness(level: Float) {
            activity?.window?.let {
                it.attributes = it.attributes.apply { screenBrightness = level }
            }
        }
        // Below zero hands brightness back to the system.
        brightness(device.readerBrightness.takeIf { it >= 0f } ?: -1f)
        onDispose { brightness(-1f) }
    }
    DisposableEffect(activity, device.readerOrientation) {
        activity?.requestedOrientation = when (device.readerOrientation) {
            ReaderOrientation.AUTO -> ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
            ReaderOrientation.PORTRAIT -> ActivityInfo.SCREEN_ORIENTATION_SENSOR_PORTRAIT
            ReaderOrientation.LANDSCAPE -> ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
        }
        onDispose {
            // Rotating recreates the activity; only leaving the reader resets it.
            if (activity?.isChangingConfigurations == false) {
                activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
            }
        }
    }

    // Full screen while reading; the bars return with the controls and on exit.
    val window = LocalActivity.current?.window
    DisposableEffect(window, controls) {
        val bars = window?.let { WindowCompat.getInsetsController(it, view) }
        bars?.systemBarsBehavior =
            WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        if (controls) {
            bars?.show(WindowInsetsCompat.Type.systemBars())
        } else {
            bars?.hide(WindowInsetsCompat.Type.systemBars())
        }
        onDispose { bars?.show(WindowInsetsCompat.Type.systemBars()) }
    }

    val background = when (settings.background) {
        Background.BLACK -> Color.Black
        Background.GRAY -> Color(0xFF303030)
        Background.WHITE -> Color.White
    }

    Box(Modifier.fillMaxSize().background(background)) {
        val pages = PagesState(
            repository = repository,
            session = session,
            settings = settings,
            startPage = page,
            startOffset = offset,
            jumpTo = jumpTo,
            onJumped = { jumpTo = null },
            onPosition = { position ->
                page = position.page
                offset = position.offset
            },
            onToggleControls = { controls = !controls },
            onChangeChapter = onChangeChapter,
        )
        when (settings.mode) {
            ReadingMode.VERTICAL -> VerticalPages(pages)
            ReadingMode.HORIZONTAL -> PagedPages(pages)
        }
        if (controls) {
            ReaderTopBar(back)
            ReaderControls(
                device = device,
                onDevice = preferences::change,
                session = session,
                settings = settings,
                page = page,
                bookmarked = page in bookmarks,
                onToggleBookmark = {
                    val target = page
                    scope.launch {
                        val now = repository.toggleBookmark(session.content, session.chapterId, target)
                        bookmarks = if (now) bookmarks + target else bookmarks - target
                    }
                },
                onSettings = {
                    settings = it
                    scope.launch { repository.saveReaderSettings(it) }
                },
                onJump = { jumpTo = it },
                onChangeChapter = onChangeChapter,
            )
        }
    }
}
