package dev.kynx.rustoon.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.data.RustoonRepository
import kotlinx.coroutines.launch

@Composable
fun DetailsScreen(
    repository: RustoonRepository,
    content: ContentRef,
    onRead: (chapterId: String) -> Unit,
) {
    val scope = rememberCoroutineScope()
    var revision by remember { mutableIntStateOf(0) }
    Loaded(content, revision, load = { repository.details(content) }) { details ->
        LazyColumn(Modifier.fillMaxSize().statusBarsPadding()) {
            item {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(details.info.title, style = MaterialTheme.typography.headlineSmall)
                    details.info.description?.let { Text(it) }
                    Text(
                        "License: ${details.info.licenseName}",
                        style = MaterialTheme.typography.labelMedium,
                    )
                    Button(onClick = {
                        scope.launch {
                            repository.setInLibrary(content, !details.saved)
                            revision++
                        }
                    }) { Text(if (details.saved) "Remove from library" else "Add to library") }
                }
            }
            items(details.chapters, key = { it.id }) { chapter ->
                val resume = details.latest?.takeIf { it.chapterId == chapter.id }
                ListItem(
                    headlineContent = { Text(chapter.title) },
                    supportingContent = resume?.let {
                        { Text("Page ${it.pageIndex + 1u} of ${it.pageCount}") }
                    },
                    modifier = Modifier.clickable { onRead(chapter.id) },
                )
            }
        }
    }
}
