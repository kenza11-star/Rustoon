package dev.kynx.rustoon.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.ListItem
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.components.SectionTitle
import dev.kynx.rustoon.ui.components.listKey
import java.text.DateFormat
import java.util.Date
import kotlinx.coroutines.launch

@Composable
fun HistoryScreen(repository: RustoonRepository, open: (Screen) -> Unit) {
    val scope = rememberCoroutineScope()
    var revision by remember { mutableIntStateOf(0) }
    Loaded(revision, load = { repository.history() }) { history ->
        if (history.isEmpty()) {
            Centered { Text("No reading history") }
        } else {
            LazyColumn(Modifier.fillMaxSize()) {
                item { SectionTitle("History") }
                items(history, key = { it.content.reference.listKey() }) { entry ->
                    val reference = entry.content.reference
                    val date = DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT)
                        .format(Date(entry.progress.updatedAtUnixMs))
                    ListItem(
                        headlineContent = { Text(entry.content.title) },
                        supportingContent = { Text("${entry.chapterTitle}, $date") },
                        trailingContent = {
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
                        },
                        modifier = Modifier.clickable(role = Role.Button) {
                            open(Screen.Details(reference))
                        },
                    )
                }
            }
        }
    }
}
