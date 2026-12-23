package dev.kynx.rustoon.ui.reader

import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateSetOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.CustomAccessibilityAction
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.customActions
import androidx.compose.ui.semantics.semantics
import dev.kynx.rustoon.core.ReaderSettings
import dev.kynx.rustoon.core.ReadingDirection
import dev.kynx.rustoon.core.ReadingMode
import dev.kynx.rustoon.core.TapSide
import dev.kynx.rustoon.core.TapStep
import dev.kynx.rustoon.core.tapStep
import dev.kynx.rustoon.data.ChapterSession
import dev.kynx.rustoon.data.Position
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.verticalPosition
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

/** Everything a page container needs from the reader. */
class PagesState(
    val repository: RustoonRepository,
    val session: ChapterSession,
    val settings: ReaderSettings,
    val startPage: Int,
    val startOffset: Float,
    val jumpTo: Int?,
    val onJumped: () -> Unit,
    val onPosition: (Position) -> Unit,
    val onToggleControls: () -> Unit,
    val onChangeChapter: (String) -> Unit,
)

/** The same moves as the invisible tap zones, for screen readers and switch access. */
private fun Modifier.readerActions(
    forwardSide: TapSide,
    onSide: (TapSide) -> Unit,
    onMiddle: () -> Unit,
) = semantics {
    val backwardSide = if (forwardSide == TapSide.LEFT) TapSide.RIGHT else TapSide.LEFT
    // Without a description the container cannot take accessibility focus.
    contentDescription = "Chapter pages"
    customActions = listOf(
        CustomAccessibilityAction("Next page") { onSide(forwardSide); true },
        CustomAccessibilityAction("Previous page") { onSide(backwardSide); true },
        CustomAccessibilityAction("Show or hide reader controls") { onMiddle(); true },
    )
}

/** Splits taps into thirds: the sides turn, the middle shows the controls. */
private fun Modifier.readerTaps(
    zoom: ZoomState,
    onSide: (TapSide) -> Unit,
    onMiddle: () -> Unit,
) = pointerInput(zoom, onSide, onMiddle) {
    detectTapGestures(
        onDoubleTap = { zoom.toggle() },
        onTap = { at ->
            when {
                at.x < size.width / 3f -> onSide(TapSide.LEFT)
                at.x > size.width * 2f / 3f -> onSide(TapSide.RIGHT)
                else -> onMiddle()
            }
        },
    )
}

@Composable
fun VerticalPages(state: PagesState) {
    val session = state.session
    val current by rememberUpdatedState(state)
    val scope = rememberCoroutineScope()
    val list = rememberLazyListState(initialFirstVisibleItemIndex = state.startPage)
    val zoom = remember { ZoomState() }
    val loaded = remember { mutableStateSetOf<Int>() }

    LaunchedEffect(list) {
        val start = current.startPage
        val offset = current.startOffset
        if (offset > 0f) {
            // The offset is a fraction, so wait for the page to have its real height.
            snapshotFlow { start in loaded || list.isScrollInProgress }.first { it }
            withFrameNanos {}
            val item = list.layoutInfo.visibleItemsInfo.firstOrNull { it.index == start }
            if (item != null && !list.isScrollInProgress) {
                list.scrollToItem(start, (offset * item.size).toInt())
            }
        }
        snapshotFlow {
            val size = list.layoutInfo.visibleItemsInfo
                .firstOrNull { it.index == list.firstVisibleItemIndex }?.size ?: 0
            verticalPosition(
                firstIndex = list.firstVisibleItemIndex,
                scrolledPx = list.firstVisibleItemScrollOffset,
                itemSizePx = size,
                atEnd = !list.canScrollForward && (session.pageCount - 1) in loaded,
                pageCount = session.pageCount,
            )
        }.collect { current.onPosition(it) }
    }

    LaunchedEffect(state.jumpTo) {
        state.jumpTo?.let {
            list.scrollToItem(it)
            state.onJumped()
        }
    }

    val onSide: (TapSide) -> Unit = remember(list) {
        { side ->
            val forward = side == TapSide.RIGHT
            val more = if (forward) list.canScrollForward else list.canScrollBackward
            if (more) {
                val distance = list.layoutInfo.viewportSize.height * 0.8f
                scope.launch { list.animateScrollBy(if (forward) distance else -distance) }
            } else {
                val target =
                    if (forward) current.session.nextChapter else current.session.previousChapter
                target?.let(current.onChangeChapter)
            }
        }
    }

    BoxWithConstraints(
        Modifier.fillMaxSize()
            .readerActions(TapSide.RIGHT, onSide) { current.onToggleControls() }
            .readerTaps(zoom, onSide) { current.onToggleControls() },
    ) {
        val viewportHeight = maxHeight
        LazyColumn(Modifier.fillMaxSize().zoomable(zoom, verticalScrolls = true), state = list) {
            items(session.pageCount) { index ->
                PageImage(
                    state.repository,
                    session.content,
                    session.chapterId,
                    index,
                    state.settings.fit,
                    viewportHeight,
                    paged = false,
                    onLoaded = { loaded.add(index) },
                )
            }
        }
    }
}

@Composable
fun PagedPages(state: PagesState) {
    val session = state.session
    val current by rememberUpdatedState(state)
    val scope = rememberCoroutineScope()
    val pager = rememberPagerState(initialPage = state.startPage) { session.pageCount }
    val zoom = remember { ZoomState() }

    LaunchedEffect(pager) {
        snapshotFlow { pager.settledPage }.collect {
            // Each page starts unzoomed.
            if (zoom.scale > 1f) zoom.toggle()
            current.onPosition(Position(it, 0f))
        }
    }

    LaunchedEffect(state.jumpTo) {
        state.jumpTo?.let {
            pager.scrollToPage(it)
            state.onJumped()
        }
    }

    val onSide: (TapSide) -> Unit = remember(pager) {
        { side ->
            val step = tapStep(
                pager.currentPage.toUInt(),
                current.session.pageCount.toUInt(),
                ReadingMode.HORIZONTAL,
                current.settings.direction,
                side,
            )
            when (step) {
                is TapStep.Page -> scope.launch { pager.animateScrollToPage(step.index.toInt()) }
                TapStep.NextChapter -> current.session.nextChapter?.let(current.onChangeChapter)
                TapStep.PreviousChapter ->
                    current.session.previousChapter?.let(current.onChangeChapter)
            }
            Unit
        }
    }

    BoxWithConstraints(
        Modifier.fillMaxSize()
            .readerActions(
                if (state.settings.direction == ReadingDirection.RIGHT_TO_LEFT) TapSide.LEFT
                else TapSide.RIGHT,
                onSide,
            ) { current.onToggleControls() }
            .readerTaps(zoom, onSide) { current.onToggleControls() },
    ) {
        val viewportHeight = maxHeight
        HorizontalPager(
            state = pager,
            modifier = Modifier.fillMaxSize(),
            reverseLayout = state.settings.direction == ReadingDirection.RIGHT_TO_LEFT,
            userScrollEnabled = zoom.scale == 1f,
            beyondViewportPageCount = 1,
        ) { index ->
            val zoomModifier =
                if (index == pager.currentPage) Modifier.zoomable(zoom, verticalScrolls = false)
                else Modifier
            androidx.compose.foundation.layout.Box(Modifier.fillMaxSize().then(zoomModifier)) {
                PageImage(
                    state.repository,
                    session.content,
                    session.chapterId,
                    index,
                    state.settings.fit,
                    viewportHeight,
                    paged = true,
                )
            }
        }
    }
}
