package dev.kynx.rustoon.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.PrimaryTabRow
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.core.BrowseResult
import dev.kynx.rustoon.core.ContentInfo
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.data.RustoonRepository
import kotlinx.coroutines.delay

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HomeScreen(repository: RustoonRepository, onOpen: (ContentRef) -> Unit) {
    var tab by rememberSaveable { mutableIntStateOf(0) }
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        PrimaryTabRow(selectedTabIndex = tab) {
            Tab(selected = tab == 0, onClick = { tab = 0 }, text = { Text("Browse") })
            Tab(selected = tab == 1, onClick = { tab = 1 }, text = { Text("Library") })
        }
        var query by rememberSaveable { mutableStateOf("") }
        if (tab == 0) {
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                label = { Text("Search") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
            )
        }
        Loaded(tab, query, load = {
            if (tab == 0) {
                delay(300)
                repository.search(query)
            } else {
                BrowseResult(repository.library(), emptyList())
            }
        }) { result ->
            Column {
                result.failures.forEach {
                    Text(
                        "${it.providerName}: ${it.message}",
                        color = MaterialTheme.colorScheme.error,
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp),
                    )
                }
                if (result.items.isEmpty()) {
                    Centered { Text(if (tab == 0) "No titles found" else "Your library is empty") }
                } else {
                    TitleList(result.items, onOpen)
                }
            }
        }
    }
}

@Composable
private fun TitleList(titles: List<ContentInfo>, onOpen: (ContentRef) -> Unit) {
    LazyColumn(Modifier.fillMaxSize()) {
        items(titles, key = { "${it.reference.providerId}/${it.reference.contentId}" }) { title ->
            ListItem(
                headlineContent = { Text(title.title) },
                supportingContent = { Text(title.authors.joinToString()) },
                modifier = Modifier.clickable { onOpen(title.reference) },
            )
        }
    }
}
