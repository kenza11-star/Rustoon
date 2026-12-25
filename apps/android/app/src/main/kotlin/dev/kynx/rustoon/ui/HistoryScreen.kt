package dev.kynx.rustoon.ui

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.components.EmptyState
import dev.kynx.rustoon.ui.components.UpdateListItem
import dev.kynx.rustoon.ui.components.listKey
import java.text.DateFormat
import java.util.Date
import kotlinx.coroutines.launch

@Composable
fun HistoryScreen(repository: RustoonRepository, back: () -> Unit, open: (Screen) -> Unit) {
    val scope = rememberCoroutineScope()
    var revision by remember { mutableIntStateOf(0) }
    BackScaffold("History", back) {
        Loaded(revision, load = { repository.history() }) { history ->
            if (history.isEmpty()) {
                EmptyState("No reading history", "Chapters you open are remembered here.")
                return@Loaded
            }
            LazyColumn(Modifier.fillMaxSize()) {
                items(history, key = { it.content.reference.listKey() }) { entry ->
                    val reference = entry.content.reference
                    val date = DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT)
                        .format(Date(entry.progress.updatedAtUnixMs))
                    UpdateListItem(
                        repository,
                        entry.content,
                        entry.content.title,
                        "${entry.chapterTitle}\n$date",
                        onClick = { open(Screen.Details(reference)) },
                    ) {
                        TextButton(
                            onClick = {
                                scope.launch {
                                    repository.clearHistory(reference)
                                    revision++
                                }
                            },
                            modifier = Modifier.semantics {
                                contentDescription = "Remove ${entry.content.title} from history"
                            },
                        ) { Text("Remove") }
                    }
                }
            }
        }
    }
}
