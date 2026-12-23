package dev.kynx.rustoon.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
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
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.kynx.rustoon.core.ChapterInfo
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.DownloadStatus
import dev.kynx.rustoon.data.DownloadId
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.TitleDetails
import dev.kynx.rustoon.ui.components.Cover
import dev.kynx.rustoon.ui.components.SectionTitle
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

@Composable
fun DetailsScreen(
    repository: RustoonRepository,
    content: ContentRef,
    back: () -> Unit,
    onRead: (chapterId: String) -> Unit,
) {
    var revision by remember { mutableIntStateOf(0) }
    BackScaffold("Details", back) {
        Loaded(content, load = { repository.details(content) }) { details ->
            Details(repository, content, details, revision, { revision++ }, onRead)
        }
    }
}

@Composable
private fun Details(
    repository: RustoonRepository,
    content: ContentRef,
    details: TitleDetails,
    revision: Int,
    refresh: () -> Unit,
    onRead: (String) -> Unit,
) {
    val scope = rememberCoroutineScope()
    var saved by remember { mutableStateOf(details.saved) }
    var statuses by remember { mutableStateOf(details.downloads) }
    val downloads by repository.downloads.collectAsStateWithLifecycle()

    // Follows progress while something is downloading, then reads once more.
    val downloading = downloads.active.any { it.content == content }
    LaunchedEffect(downloading, revision) {
        do {
            statuses = repository.downloadStatuses(content)
            delay(500)
        } while (downloading)
    }

    LazyColumn(Modifier.fillMaxSize()) {
        item {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                    Cover(repository, content, width = 96)
                    Column {
                        Text(details.info.title, style = MaterialTheme.typography.headlineSmall)
                        Text(details.info.authors.joinToString())
                    }
                }
                details.info.description?.let { Text(it) }
                Text(
                    details.info.attribution ?: "License: ${details.info.licenseName}",
                    style = MaterialTheme.typography.labelMedium,
                )
                Button(onClick = {
                    scope.launch {
                        repository.setInLibrary(content, !saved)
                        saved = !saved
                    }
                }) { Text(if (saved) "Remove from library" else "Add to library") }
            }
        }
        item { SectionTitle("Chapters") }
        if (details.chapters.isEmpty()) {
            item { Text("No chapters available", Modifier.padding(16.dp)) }
        }
        items(details.chapters, key = { it.id }) { chapter ->
            val id = DownloadId(content, chapter.id)
            ChapterRow(
                chapter = chapter,
                resume = details.latest?.takeIf { it.chapterId == chapter.id }
                    ?.let { "Page ${it.pageIndex + 1u} of ${it.pageCount}" },
                status = statuses[chapter.id],
                active = id in downloads.active,
                failure = downloads.failed[id],
                allowsOffline = details.info.allowsOffline,
                onRead = { onRead(chapter.id) },
                onDownload = { repository.startDownload(content, chapter.id) },
                onRemove = {
                    scope.launch {
                        repository.removeDownload(content, chapter.id)
                        refresh()
                    }
                },
            )
        }
    }
}

@Composable
private fun ChapterRow(
    chapter: ChapterInfo,
    resume: String?,
    status: DownloadStatus?,
    active: Boolean,
    failure: String?,
    allowsOffline: Boolean,
    onRead: () -> Unit,
    onDownload: () -> Unit,
    onRemove: () -> Unit,
) {
    val complete = status != null && status.completed >= status.total
    val saved = when {
        active -> "Downloading ${status?.completed ?: 0u} of ${status?.total ?: "?"}"
        failure != null -> "Download failed: $failure"
        complete -> "Downloaded"
        status != null -> "Partly downloaded"
        else -> null
    }
    val action = when {
        active -> "Cancel"
        complete -> "Delete"
        status != null -> "Resume"
        else -> "Download"
    }
    ListItem(
        headlineContent = { Text(chapter.title) },
        supportingContent = listOfNotNull(resume, saved).takeIf { it.isNotEmpty() }?.let {
            { Text(it.joinToString("\n")) }
        },
        trailingContent = if (allowsOffline) {
            {
                TextButton(
                    onClick = if (active || complete) onRemove else onDownload,
                    modifier = Modifier.semantics {
                        contentDescription = "$action ${chapter.title}"
                    },
                ) { Text(action) }
            }
        } else {
            null
        },
        modifier = Modifier.clickable(role = Role.Button, onClick = onRead),
    )
}
