package dev.kynx.rustoon.ui

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.components.SectionTitle
import dev.kynx.rustoon.ui.components.TitleRow
import dev.kynx.rustoon.ui.components.listKey

@Composable
fun LibraryScreen(repository: RustoonRepository, open: (Screen) -> Unit) {
    Loaded(load = { repository.library() }) { titles ->
        if (titles.isEmpty()) {
            Centered { Text("Your library is empty. Add titles from Browse.") }
        } else {
            LazyColumn(Modifier.fillMaxSize()) {
                item { SectionTitle("Library") }
                items(titles, key = { it.reference.listKey() }) { title ->
                    TitleRow(repository, title) { open(Screen.Details(title.reference)) }
                }
            }
        }
    }
}
