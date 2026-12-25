package dev.kynx.rustoon.ui

import android.content.Intent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SuggestionChip
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.kynx.rustoon.R
import dev.kynx.rustoon.core.ContentInfo
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.core.DownloadStatus
import dev.kynx.rustoon.core.ReadingStatus
import dev.kynx.rustoon.data.DownloadId
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.TitleDetails
import dev.kynx.rustoon.data.userMessage
import dev.kynx.rustoon.ui.components.BrandButton
import dev.kynx.rustoon.ui.components.ChapterListItem
import dev.kynx.rustoon.ui.components.ComicPoster
import dev.kynx.rustoon.ui.components.GenreChip
import dev.kynx.rustoon.ui.components.IconAction
import dev.kynx.rustoon.ui.components.Notice
import dev.kynx.rustoon.ui.components.ProviderBadge
import dev.kynx.rustoon.ui.components.SectionHeader
import dev.kynx.rustoon.ui.components.sourceName
import dev.kynx.rustoon.ui.reader.ReaderSettingsChoices
import dev.kynx.rustoon.ui.theme.Space
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** The text shared for a title: its name and the source's own page, if it has one. */
private fun share(info: ContentInfo) = listOfNotNull(
    info.title,
    info.authors.joinToString().ifEmpty { null },
    info.sourceUrl,
).joinToString("\n")

@Composable
fun DetailsScreen(
    repository: RustoonRepository,
    content: ContentRef,
    back: () -> Unit,
    onRead: (chapterId: String) -> Unit,
) {
    var revision by remember { mutableIntStateOf(0) }
    val context = LocalContext.current
    var info by remember { mutableStateOf<ContentInfo?>(null) }
    var preferences by rememberSaveable { mutableStateOf(false) }

    BackScaffold("Details", back, actions = {
        IconAction(R.drawable.ic_filter, "Reading preferences", { preferences = true })
        IconAction(R.drawable.ic_share, "Share", {
            info?.let {
                val send = Intent(Intent.ACTION_SEND)
                    .setType("text/plain")
                    .putExtra(Intent.EXTRA_TEXT, share(it))
                context.startActivity(Intent.createChooser(send, "Share title"))
            }
        }, info != null)
    }) {
        Loaded(content, revision, load = { repository.details(content) }) { details ->
            LaunchedEffect(details) { info = details.info }
            Details(repository, content, details, { revision++ }, onRead)
        }
    }

    if (preferences) ReadingPreferences(repository) { preferences = false }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ReadingPreferences(repository: RustoonRepository, dismiss: () -> Unit) {
    val scope = rememberCoroutineScope()
    ModalBottomSheet(onDismissRequest = dismiss) {
        Column(
            Modifier.verticalScroll(rememberScrollState())
                .padding(horizontal = Space.l)
                .navigationBarsPadding(),
        ) {
            Text("Reading preferences", style = MaterialTheme.typography.titleLarge)
            Loaded(load = { repository.readerSettings() }) { saved ->
                var settings by remember { mutableStateOf(saved) }
                Column {
                    ReaderSettingsChoices(settings) {
                        settings = it
                        scope.launch { repository.saveReaderSettings(it) }
                    }
                }
            }
        }
    }
}

@Composable
private fun Details(
    repository: RustoonRepository,
    content: ContentRef,
    details: TitleDetails,
    refresh: () -> Unit,
    onRead: (String) -> Unit,
) {
    val scope = rememberCoroutineScope()
    var statuses by remember { mutableStateOf(details.downloads) }
    var problem by remember { mutableStateOf<String?>(null) }
    var newestFirst by rememberSaveable { mutableStateOf(false) }
    val downloads by repository.downloads.collectAsStateWithLifecycle()

    // Follows progress while something is downloading, then reads once more.
    val downloading = downloads.active.any { it.content == content }
    LaunchedEffect(downloading, details) {
        do {
            statuses = repository.downloadStatuses(content)
            delay(500)
        } while (downloading)
    }

    fun change(action: suspend () -> Unit) {
        scope.launch {
            try {
                action()
                refresh()
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                problem = error.userMessage()
            }
        }
    }

    val chapters = if (newestFirst) details.chapters.asReversed() else details.chapters
    val next = details.latest?.chapterId
        ?: details.chapters.firstOrNull { it.id !in details.read }?.id
        ?: details.chapters.firstOrNull()?.id

    LazyColumn(Modifier.fillMaxSize()) {
        item { Header(repository, content, details.info) }
        problem?.let { item { Notice(it) } }
        item {
            Column(
                Modifier.padding(horizontal = Space.l),
                verticalArrangement = Arrangement.spacedBy(Space.s),
            ) {
                if (next != null) {
                    BrandButton(
                        if (details.latest == null) "Read" else "Continue",
                        { onRead(next) },
                        Modifier.fillMaxWidth(),
                    )
                }
                Row(horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                    OutlinedButton(onClick = {
                        change { repository.setInLibrary(content, !details.saved) }
                    }) { Text(if (details.saved) "In My Series" else "Add to My Series") }
                    StatusMenu(details) { status ->
                        change { repository.setReadingStatus(content, status) }
                    }
                }
                Categories(details) { names ->
                    change { repository.setTitleCategories(content, names) }
                }
            }
        }
        item { About(details.info) }
        item {
            SectionHeader(
                "Chapters (${details.chapters.size})",
                action = if (newestFirst) "Newest first" else "Oldest first",
            ) { newestFirst = !newestFirst }
        }
        if (details.chapters.isEmpty()) {
            item { Text("No chapters available", Modifier.padding(Space.l)) }
        }
        if (details.info.allowsOffline && details.chapters.size > 1) {
            item {
                TextButton(
                    onClick = {
                        details.chapters.forEach {
                            val saved = statuses[it.id]
                            if (saved == null || saved.completed < saved.total) {
                                repository.startDownload(content, it.id)
                            }
                        }
                    },
                    modifier = Modifier.padding(horizontal = Space.s),
                ) { Text("Download all") }
            }
        }
        items(chapters, key = { it.id }) { chapter ->
            val id = DownloadId(content, chapter.id)
            val read = chapter.id in details.read
            ChapterRow(
                title = chapter.title,
                read = read,
                resume = details.latest?.takeIf { it.chapterId == chapter.id }
                    ?.let { "Page ${it.pageIndex + 1u} of ${it.pageCount}" },
                status = statuses[chapter.id],
                active = id in downloads.active,
                failure = downloads.failed[id],
                allowsOffline = details.info.allowsOffline,
                onRead = { onRead(chapter.id) },
                onMark = {
                    change { repository.setChaptersRead(content, listOf(chapter.id), !read) }
                },
                onDownload = { repository.startDownload(content, chapter.id) },
                onRemove = { change { repository.removeDownload(content, chapter.id) } },
            )
        }
    }
}

@Composable
private fun Header(repository: RustoonRepository, content: ContentRef, info: ContentInfo) {
    Row(
        Modifier.fillMaxWidth().padding(Space.l),
        horizontalArrangement = Arrangement.spacedBy(Space.l),
    ) {
        ComicPoster(repository, content, Modifier.width(120.dp).aspectRatio(2f / 3f))
        Column(verticalArrangement = Arrangement.spacedBy(Space.xs)) {
            Text(info.title, style = MaterialTheme.typography.headlineSmall)
            if (info.alternativeTitles.isNotEmpty()) {
                Text(info.alternativeTitles.joinToString(), style = MaterialTheme.typography.bodySmall)
            }
            // Only what the source reports; missing facts are left out, not guessed.
            listOfNotNull(
                info.authors.takeIf { it.isNotEmpty() }?.let { "Story: ${it.joinToString()}" },
                info.artists.takeIf { it.isNotEmpty() }?.let { "Art: ${it.joinToString()}" },
                info.contentType?.let { "Type: ${it.label()}" },
                "Status: ${info.publicationStatus?.label() ?: "Not reported"}",
                info.availableLanguages.takeIf { it.isNotEmpty() }
                    ?.let { "Languages: ${it.joinToString { code -> code.uppercase() }}" },
            ).forEach { Text(it, style = MaterialTheme.typography.bodySmall) }
            ProviderBadge(sourceName(info.reference.providerId))
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun About(info: ContentInfo) {
    val links = LocalUriHandler.current
    var expanded by rememberSaveable { mutableStateOf(false) }
    Column(Modifier.padding(horizontal = Space.l, vertical = Space.s)) {
        info.description?.let {
            Text(
                it,
                maxLines = if (expanded) Int.MAX_VALUE else 4,
                overflow = TextOverflow.Ellipsis,
            )
            if (it.length > 180) {
                TextButton(onClick = { expanded = !expanded }) {
                    Text(if (expanded) "Show less" else "Show more")
                }
            }
        }
        if (info.genres.isNotEmpty()) {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.s)) {
                info.genres.forEach { SuggestionChip({}, { Text(it) }, enabled = false) }
            }
        }
        Text(
            info.attribution ?: "License: ${info.licenseName}",
            style = MaterialTheme.typography.labelMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
        info.sourceUrl?.let { url ->
            // A device without a browser must not crash the app.
            TextButton(onClick = { runCatching { links.openUri(url) } }) {
                Text("Original source")
            }
        }
    }
}

@Composable
private fun StatusMenu(details: TitleDetails, pick: (ReadingStatus) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box {
        OutlinedButton(onClick = { open = true }) {
            Text(if (details.saved) details.status.label() else "Set status")
        }
        DropdownMenu(open, { open = false }) {
            ReadingStatus.entries.forEach {
                val label = if (it == ReadingStatus.COMPLETED) "Mark as completed" else it.label()
                DropdownMenuItem({ Text(label) }, {
                    open = false
                    pick(it)
                })
            }
        }
    }
}

@Composable
private fun Categories(details: TitleDetails, set: (List<String>) -> Unit) {
    var open by remember { mutableStateOf(false) }
    TextButton(onClick = { open = true }) {
        Text(
            if (details.categories.isEmpty()) {
                "Add to a category"
            } else {
                "Categories: ${details.categories.joinToString()}"
            },
        )
    }
    if (!open) return
    var chosen by remember { mutableStateOf(details.categories.toSet()) }
    var new by remember { mutableStateOf("") }
    AlertDialog(
        onDismissRequest = { open = false },
        title = { Text("Categories") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState())) {
                (details.allCategories + chosen).distinct().forEach { name ->
                    GenreChip(name, name in chosen, {
                        chosen = if (name in chosen) chosen - name else chosen + name
                    })
                }
                OutlinedTextField(
                    new,
                    { new = it.take(40) },
                    label = { Text("New category") },
                    singleLine = true,
                )
            }
        },
        confirmButton = {
            TextButton(onClick = {
                open = false
                set((chosen + listOfNotNull(new.trim().ifEmpty { null })).toList())
            }) { Text("Save") }
        },
        dismissButton = { TextButton(onClick = { open = false }) { Text("Cancel") } },
    )
}

@Composable
private fun ChapterRow(
    title: String,
    read: Boolean,
    resume: String?,
    status: DownloadStatus?,
    active: Boolean,
    failure: String?,
    allowsOffline: Boolean,
    onRead: () -> Unit,
    onMark: () -> Unit,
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
    var menu by remember { mutableStateOf(false) }
    ChapterListItem(
        title,
        listOfNotNull(resume, saved).joinToString("\n").ifEmpty { null },
        read,
        onRead,
    ) {
        Row {
            if (allowsOffline) {
                TextButton(
                    onClick = if (active || complete) onRemove else onDownload,
                    modifier = Modifier.semantics { contentDescription = "$action $title" },
                ) { Text(action) }
            }
            Box {
                IconAction(R.drawable.ic_more, "More for $title", { menu = true })
                DropdownMenu(menu, { menu = false }) {
                    DropdownMenuItem({ Text(if (read) "Mark as unread" else "Mark as read") }, {
                        menu = false
                        onMark()
                    })
                }
            }
        }
    }
}
