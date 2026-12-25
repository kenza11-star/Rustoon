package dev.kynx.rustoon.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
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
import dev.kynx.rustoon.core.DownloadEntry
import dev.kynx.rustoon.data.DownloadId
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.userMessage
import dev.kynx.rustoon.ui.components.EmptyState
import dev.kynx.rustoon.ui.components.Notice
import dev.kynx.rustoon.ui.components.SectionHeader
import dev.kynx.rustoon.ui.components.UpdateListItem
import dev.kynx.rustoon.ui.components.listKey
import dev.kynx.rustoon.ui.theme.Space
import java.util.Locale
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

fun megabytes(bytes: Long): String =
    String.format(Locale.getDefault(), "%.1f MB", bytes / (1024.0 * 1024.0))

@Composable
fun DownloadsScreen(repository: RustoonRepository, open: (Screen) -> Unit) {
    val scope = rememberCoroutineScope()
    val downloads by repository.downloads.collectAsStateWithLifecycle()
    var revision by remember { mutableIntStateOf(0) }
    var entries by remember { mutableStateOf<List<DownloadEntry>?>(null) }
    var bytes by remember { mutableStateOf(0L) }
    var problem by remember { mutableStateOf<String?>(null) }

    // Follows progress while something is downloading, then reads once more.
    val busy = downloads.active.isNotEmpty()
    LaunchedEffect(busy, revision) {
        do {
            try {
                entries = repository.downloadItems()
                bytes = repository.offlineSizeBytes()
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                problem = error.userMessage()
            }
            delay(500)
        } while (busy)
    }

    Column(Modifier.fillMaxSize()) {
        SectionHeader("Downloads")
        Surface(
            Modifier.fillMaxWidth().padding(horizontal = Space.l),
            shape = MaterialTheme.shapes.medium,
            color = MaterialTheme.colorScheme.surfaceContainerHigh,
        ) {
            Column(Modifier.padding(Space.m)) {
                Text("${megabytes(bytes)} saved for offline reading")
                Text(
                    "Only titles whose license allows offline copies can be downloaded.",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        problem?.let { Notice(it) }
        // Failures that stopped a chapter before anything was saved have no row below.
        val listed = entries.orEmpty().map { DownloadId(it.content.reference, it.status.chapterId) }
        downloads.failed.filterKeys { it !in listed }.values.distinct().forEach { Notice(it) }

        val current = entries ?: return@Column
        if (current.isEmpty()) {
            EmptyState(
                if (busy) "Preparing download" else "No downloads",
                "Use Download beside a chapter to keep it on this device.",
            )
            return@Column
        }
        LazyColumn(Modifier.fillMaxSize()) {
            items(current, key = { it.content.reference.listKey() + "/" + it.status.chapterId }) {
                val reference = it.content.reference
                val chapterId = it.status.chapterId
                val id = DownloadId(reference, chapterId)
                val done = it.status.completed
                val total = it.status.total
                val complete = total > 0u && done >= total
                val active = id in downloads.active
                val state = when {
                    complete -> "Downloaded, $total pages"
                    active -> "Downloading $done of $total"
                    downloads.failed[id] != null -> "Failed: ${downloads.failed[id]}"
                    else -> "Paused at $done of $total"
                }
                UpdateListItem(
                    repository,
                    it.content,
                    it.content.title,
                    "${it.chapterTitle}\n$state",
                    onClick = {
                        open(Screen.Details(reference))
                        open(Screen.Chapter(reference, chapterId))
                    },
                    progress = if (complete || total == 0u) null else done.toFloat() / total.toFloat(),
                ) {
                    Column {
                        if (!complete) {
                            val action = if (active) "Pause" else "Resume"
                            TextButton(
                                onClick = {
                                    if (active) {
                                        scope.launch {
                                            repository.pauseDownload(reference, chapterId)
                                            revision++
                                        }
                                    } else {
                                        repository.startDownload(reference, chapterId)
                                    }
                                },
                                modifier = Modifier.semantics {
                                    contentDescription = "$action ${it.chapterTitle}"
                                },
                            ) { Text(action) }
                        }
                        TextButton(
                            onClick = {
                                scope.launch {
                                    try {
                                        repository.removeDownload(reference, chapterId)
                                    } catch (cancelled: CancellationException) {
                                        throw cancelled
                                    } catch (error: Exception) {
                                        problem = error.userMessage()
                                    }
                                    revision++
                                }
                            },
                            modifier = Modifier.semantics {
                                contentDescription = "Delete ${it.chapterTitle}"
                            },
                        ) { Text("Delete") }
                    }
                }
            }
        }
    }
}
