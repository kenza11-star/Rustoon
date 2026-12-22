package dev.kynx.rustoon.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.data.RustoonRepository
import kotlinx.coroutines.launch

private const val PLACEHOLDER_PAGES = 8

/** Phase 1 stand-in for the reader: steps through page numbers and saves them. */
@Composable
fun ChapterScreen(repository: RustoonRepository, content: ContentRef, chapterId: String) {
    val scope = rememberCoroutineScope()
    Loaded(content, chapterId, load = { repository.progress(content, chapterId) }) { saved ->
        var page by remember { mutableIntStateOf(saved?.pageIndex?.toInt() ?: 0) }
        fun moveTo(target: Int) {
            page = target.coerceIn(0, PLACEHOLDER_PAGES - 1)
            scope.launch {
                repository.saveProgress(content, chapterId, page, PLACEHOLDER_PAGES)
            }
        }
        Centered {
            Text("Page ${page + 1} of $PLACEHOLDER_PAGES")
            Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                Button(onClick = { moveTo(page - 1) }) { Text("Previous") }
                Button(onClick = { moveTo(page + 1) }) { Text("Next") }
            }
        }
    }
}
