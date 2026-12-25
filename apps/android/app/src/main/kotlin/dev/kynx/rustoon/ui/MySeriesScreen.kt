package dev.kynx.rustoon.ui

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.kynx.rustoon.R
import dev.kynx.rustoon.core.ReadingStatus
import dev.kynx.rustoon.core.ShelfItem
import dev.kynx.rustoon.data.AppPreferences
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.components.ComicCard
import dev.kynx.rustoon.ui.components.EmptyState
import dev.kynx.rustoon.ui.components.GenreChip
import dev.kynx.rustoon.ui.components.IconAction
import dev.kynx.rustoon.ui.components.SearchField
import dev.kynx.rustoon.ui.components.SectionHeader
import dev.kynx.rustoon.ui.components.UpdateListItem
import dev.kynx.rustoon.ui.components.listKey
import dev.kynx.rustoon.ui.theme.Space

private enum class SeriesSort(val label: String) {
    ADDED("Recently added"),
    LAST_READ("Last read"),
    TITLE("Title"),
    UNREAD("Unread"),
}

private fun ShelfItem.unread() = "$unreadCount unread of $chapterCount"

private fun ShelfItem.readFraction() =
    if (chapterCount == 0u) 0f else 1f - unreadCount.toFloat() / chapterCount.toFloat()

@Composable
fun MySeriesScreen(
    repository: RustoonRepository,
    preferences: AppPreferences,
    open: (Screen) -> Unit,
    discover: () -> Unit,
) {
    val values by preferences.values.collectAsStateWithLifecycle()
    var query by rememberSaveable { mutableStateOf("") }
    var status by rememberSaveable { mutableStateOf<ReadingStatus?>(null) }
    var category by rememberSaveable { mutableStateOf<String?>(null) }
    var sort by rememberSaveable { mutableStateOf(SeriesSort.ADDED) }
    var sorting by remember { mutableStateOf(false) }

    Column(Modifier.fillMaxSize()) {
        SectionHeader("My Series", action = "Updates") { open(Screen.Updates) }
        Loaded(load = { repository.shelf() to repository.categories() }) { (shelf, categories) ->
            if (shelf.isEmpty()) {
                EmptyState(
                    "No series yet",
                    "Add a title and it stays here with your place in it.",
                    action = "Discover titles",
                    onAction = discover,
                )
                return@Loaded
            }
            val shown = shelf
                .filter { status == null || it.status == status }
                .filter { category == null || category in it.categories }
                .filter { it.content.title.contains(query.trim(), ignoreCase = true) }
                .let { items ->
                    when (sort) {
                        SeriesSort.ADDED -> items.sortedByDescending { it.addedAtUnixMs }
                        SeriesSort.LAST_READ -> items.sortedByDescending { it.lastReadUnixMs ?: 0 }
                        SeriesSort.TITLE -> items.sortedBy { it.content.title.lowercase() }
                        SeriesSort.UNREAD -> items.sortedByDescending { it.unreadCount }
                    }
                }
            Column {
                SearchField(
                    query,
                    { query = it },
                    Modifier.padding(horizontal = Space.l),
                    hint = "Search your series",
                )
                Row(
                    Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = Space.l),
                    horizontalArrangement = Arrangement.spacedBy(Space.s),
                ) {
                    GenreChip("All", status == null && category == null, {
                        status = null
                        category = null
                    })
                    ReadingStatus.entries.forEach {
                        GenreChip(it.label(), status == it, {
                            status = if (status == it) null else it
                        })
                    }
                    categories.forEach {
                        GenreChip(it, category == it, {
                            category = if (category == it) null else it
                        })
                    }
                }
                Row(Modifier.padding(horizontal = Space.s)) {
                    Box {
                        TextButton(onClick = { sorting = true }) { Text("Sort: ${sort.label}") }
                        DropdownMenu(sorting, { sorting = false }) {
                            SeriesSort.entries.forEach {
                                DropdownMenuItem({ Text(it.label) }, {
                                    sort = it
                                    sorting = false
                                })
                            }
                        }
                    }
                    Box(Modifier.weight(1f))
                    IconAction(
                        if (values.libraryAsGrid) R.drawable.ic_list else R.drawable.ic_grid,
                        if (values.libraryAsGrid) "Show as list" else "Show as grid",
                        { preferences.change { it.copy(libraryAsGrid = !it.libraryAsGrid) } },
                    )
                }
                if (shown.isEmpty()) {
                    EmptyState("Nothing matches", "Change the search or the filter.")
                } else if (values.libraryAsGrid) {
                    LazyVerticalGrid(
                        GridCells.Adaptive(104.dp),
                        Modifier.fillMaxSize(),
                        contentPadding = PaddingValues(Space.l),
                        horizontalArrangement = Arrangement.spacedBy(Space.m),
                        verticalArrangement = Arrangement.spacedBy(Space.m),
                    ) {
                        items(shown, key = { it.content.reference.listKey() }) { item ->
                            ComicCard(
                                repository,
                                item.content,
                                { open(Screen.Details(item.content.reference)) },
                                supporting = item.unread(),
                                badge = if (item.hasNew) "NEW" else null,
                                progress = item.readFraction(),
                            )
                        }
                    }
                } else {
                    LazyColumn(Modifier.fillMaxSize()) {
                        items(shown, key = { it.content.reference.listKey() }) { item ->
                            UpdateListItem(
                                repository,
                                item.content,
                                item.content.title,
                                listOfNotNull(
                                    "New chapter".takeIf { item.hasNew },
                                    item.status.label(),
                                    item.unread(),
                                ).joinToString(" · "),
                                onClick = { open(Screen.Details(item.content.reference)) },
                                progress = item.readFraction(),
                            )
                        }
                    }
                }
            }
        }
    }
}
