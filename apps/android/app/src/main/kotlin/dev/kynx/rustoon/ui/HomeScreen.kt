package dev.kynx.rustoon.ui

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.components.SectionTitle
import dev.kynx.rustoon.ui.components.TitleRow
import dev.kynx.rustoon.ui.components.listKey

@Composable
fun HomeScreen(repository: RustoonRepository, open: (Screen) -> Unit, browse: () -> Unit) {
    Loaded(load = { repository.history(10) }) { history ->
        if (history.isEmpty()) {
            Centered {
                Text("Nothing to continue yet")
                Button(onClick = browse) { Text("Browse titles") }
            }
        } else {
            LazyColumn(Modifier.fillMaxSize()) {
                item { SectionTitle("Continue reading") }
                items(history, key = { it.content.reference.listKey() }) { entry ->
                    val progress = entry.progress
                    TitleRow(
                        repository,
                        entry.content,
                        "${entry.chapterTitle}, page ${progress.pageIndex + 1u} of ${progress.pageCount}",
                    ) {
                        // Details sits underneath, so Back leads to the chapter list.
                        open(Screen.Details(entry.content.reference))
                        open(Screen.Chapter(entry.content.reference, progress.chapterId))
                    }
                }
            }
        }
    }
}
