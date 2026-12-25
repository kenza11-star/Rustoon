package dev.kynx.rustoon.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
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
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.core.ContentInfo
import dev.kynx.rustoon.core.DiscoverFilter
import dev.kynx.rustoon.core.ProviderInfo
import dev.kynx.rustoon.core.SortOrder
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.userMessage
import dev.kynx.rustoon.ui.components.EmptyState
import dev.kynx.rustoon.ui.components.Notice
import dev.kynx.rustoon.ui.components.SearchField
import dev.kynx.rustoon.ui.components.UpdateListItem
import dev.kynx.rustoon.ui.components.listKey
import dev.kynx.rustoon.ui.components.sourceName
import dev.kynx.rustoon.ui.theme.Space
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** What is installed. Sources are compiled in, so there is nothing to download. */
@Composable
fun Extensions(providers: List<ProviderInfo>) {
    LazyColumn(Modifier.fillMaxSize()) {
        item {
            Text(
                "Sources are built into Rustoon and reviewed with each release. Installing " +
                    "extensions from elsewhere is not supported, so there is no catalogue here.",
                Modifier.padding(Space.l),
            )
        }
        items(providers, key = { it.id }) {
            Column(Modifier.padding(horizontal = Space.l, vertical = Space.s)) {
                Text(it.name, style = MaterialTheme.typography.titleMedium)
                Text(
                    "Built in · version ${it.version} · " +
                        if (it.compatible) "compatible" else "not compatible",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

/** Moves a series to a title on another source or in another language. */
@Composable
fun Migration(repository: RustoonRepository, open: (Screen) -> Unit) {
    var revision by remember { mutableIntStateOf(0) }
    var from by remember { mutableStateOf<ContentInfo?>(null) }
    val source = from
    if (source != null) {
        Target(repository, source, cancel = { from = null }) {
            from = null
            revision++
            open(Screen.Details(it.reference))
        }
        return
    }
    Loaded(revision, load = { repository.shelf() }) { shelf ->
        if (shelf.isEmpty()) {
            EmptyState(
                "Nothing to move",
                "Series in My Series can be moved to another source or language from here.",
            )
            return@Loaded
        }
        LazyColumn(Modifier.fillMaxSize()) {
            item {
                Text(
                    "Choose a series. Its status, categories, read chapters and place move " +
                        "with it, matched by chapter order.",
                    Modifier.padding(Space.l),
                )
            }
            items(shelf, key = { it.content.reference.listKey() }) {
                UpdateListItem(
                    repository,
                    it.content,
                    it.content.title,
                    sourceName(it.content.reference.providerId),
                    onClick = { from = it.content },
                )
            }
        }
    }
}

@Composable
private fun Target(
    repository: RustoonRepository,
    from: ContentInfo,
    cancel: () -> Unit,
    moved: (ContentInfo) -> Unit,
) {
    val scope = rememberCoroutineScope()
    var query by remember { mutableStateOf("") }
    var chosen by remember { mutableStateOf<ContentInfo?>(null) }
    var problem by remember { mutableStateOf<String?>(null) }
    var moving by remember { mutableStateOf(false) }

    Column(Modifier.fillMaxSize()) {
        TextButton(onClick = cancel, modifier = Modifier.padding(horizontal = Space.s)) {
            Text("Cancel")
        }
        Text("Move \"${from.title}\" to:", Modifier.padding(horizontal = Space.l))
        SearchField(query, { query = it }, Modifier.padding(Space.l))
        problem?.let { Notice(it) }
        Loaded(query, load = {
            delay(300)
            repository.discover(query, DiscoverFilter(null, null, null, null, SortOrder.SOURCE))
        }) { result ->
            LazyColumn(Modifier.fillMaxSize()) {
                items(
                    result.items.filter { it.reference != from.reference },
                    key = { it.reference.listKey() },
                ) {
                    UpdateListItem(
                        repository,
                        it,
                        it.title,
                        sourceName(it.reference.providerId),
                        onClick = { chosen = it },
                    )
                }
            }
        }
    }

    val target = chosen ?: return
    AlertDialog(
        onDismissRequest = { chosen = null },
        title = { Text("Move series?") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(Space.s)) {
                Text("\"${from.title}\" leaves My Series and \"${target.title}\" takes its place.")
                Text("Check that both are the same work: chapters are matched by their order.")
            }
        },
        confirmButton = {
            TextButton(
                enabled = !moving,
                onClick = {
                    moving = true
                    scope.launch {
                        try {
                            repository.migrate(from.reference, target.reference)
                            moved(target)
                        } catch (cancelled: CancellationException) {
                            throw cancelled
                        } catch (error: Exception) {
                            problem = error.userMessage()
                            chosen = null
                        }
                        moving = false
                    }
                },
            ) { Text("Move") }
        },
        dismissButton = { TextButton(onClick = { chosen = null }) { Text("Cancel") } },
    )
}
