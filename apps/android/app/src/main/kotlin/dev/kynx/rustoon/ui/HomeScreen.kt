package dev.kynx.rustoon.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ListItem
import androidx.compose.material3.PrimaryTabRow
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import dev.kynx.rustoon.core.ContentInfo
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.data.RustoonRepository

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HomeScreen(repository: RustoonRepository, onOpen: (ContentRef) -> Unit) {
    var tab by rememberSaveable { mutableIntStateOf(0) }
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        PrimaryTabRow(selectedTabIndex = tab) {
            Tab(selected = tab == 0, onClick = { tab = 0 }, text = { Text("Browse") })
            Tab(selected = tab == 1, onClick = { tab = 1 }, text = { Text("Library") })
        }
        Loaded(tab, load = { if (tab == 0) repository.catalog() else repository.library() }) {
            if (it.isEmpty()) {
                Centered { Text("Your library is empty") }
            } else {
                TitleList(it, onOpen)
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
