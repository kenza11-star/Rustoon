package dev.kynx.rustoon.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.kynx.rustoon.R
import dev.kynx.rustoon.data.DownloadId
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.userMessage
import dev.kynx.rustoon.ui.components.EmptyState
import dev.kynx.rustoon.ui.components.IconAction
import dev.kynx.rustoon.ui.components.SectionHeader
import dev.kynx.rustoon.ui.components.UpdateListItem
import dev.kynx.rustoon.ui.components.listKey
import dev.kynx.rustoon.ui.components.sourceName
import dev.kynx.rustoon.ui.theme.Space
import java.text.DateFormat
import java.util.Date
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

@Composable
fun UpdatesScreen(repository: RustoonRepository, back: () -> Unit, open: (Screen) -> Unit) {
    val scope = rememberCoroutineScope()
    var revision by remember { mutableIntStateOf(0) }
    var refreshing by remember { mutableStateOf(false) }
    var message by remember { mutableStateOf<String?>(null) }
    val downloads by repository.downloads.collectAsStateWithLifecycle()

    fun refresh() {
        if (refreshing) return
        refreshing = true
        scope.launch {
            message = try {
                val report = repository.refreshLibrary()
                buildString {
                    append("Checked ${report.checked} series, ${report.newChapters} new chapters.")
                    if (report.failed > 0u) {
                        append(" ${report.failed} could not be checked: ${report.message}")
                    }
                }
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                error.userMessage()
            }
            refreshing = false
            revision++
        }
    }

    BackScaffold("Updates", back, actions = {
        IconAction(R.drawable.ic_refresh, "Check for new chapters", ::refresh, !refreshing)
    }) {
        Column(Modifier.fillMaxSize()) {
            if (refreshing) LinearProgressIndicator(Modifier.fillMaxWidth())
            message?.let {
                Text(
                    it,
                    Modifier.padding(horizontal = Space.l, vertical = Space.s),
                    style = MaterialTheme.typography.bodySmall,
                )
            }
            Loaded(revision, downloads.active.size, load = { repository.updates() }) { updates ->
                if (updates.isEmpty()) {
                    EmptyState(
                        "No new chapters",
                        "Chapters published after you add a series are listed here.",
                        action = "Check now",
                        onAction = ::refresh,
                    )
                    return@Loaded
                }
                val date = DateFormat.getDateInstance(DateFormat.LONG)
                val days = updates.groupBy { date.format(Date(it.foundAtUnixMs)) }
                LazyColumn(Modifier.fillMaxSize()) {
                    days.forEach { (day, entries) ->
                        item(key = day) { SectionHeader("Found $day") }
                        items(
                            entries,
                            key = { it.content.reference.listKey() + "/" + it.chapter.id },
                        ) { update ->
                            val reference = update.content.reference
                            val id = DownloadId(reference, update.chapter.id)
                            val saved = update.download?.let { it.completed >= it.total } == true
                            UpdateListItem(
                                repository,
                                update.content,
                                update.content.title,
                                listOf(
                                    update.chapter.title,
                                    sourceName(reference.providerId),
                                    if (update.read) "Read" else "Unread",
                                ).joinToString(" · "),
                                onClick = {
                                    open(Screen.Details(reference))
                                    open(Screen.Chapter(reference, update.chapter.id))
                                },
                                read = update.read,
                            ) {
                                if (update.content.allowsOffline) {
                                    TextButton(
                                        onClick = {
                                            repository.startDownload(reference, update.chapter.id)
                                        },
                                        enabled = !saved && id !in downloads.active,
                                        modifier = Modifier.semantics {
                                            contentDescription = "Download ${update.chapter.title}"
                                        },
                                    ) {
                                        Text(
                                            when {
                                                saved -> "Saved"
                                                id in downloads.active -> "Saving…"
                                                else -> "Download"
                                            },
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
