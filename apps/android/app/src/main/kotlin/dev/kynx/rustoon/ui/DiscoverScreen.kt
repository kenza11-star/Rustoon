package dev.kynx.rustoon.ui

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.R
import dev.kynx.rustoon.core.ContentType
import dev.kynx.rustoon.core.DiscoverFilter
import dev.kynx.rustoon.core.Discovery
import dev.kynx.rustoon.core.ProviderInfo
import dev.kynx.rustoon.core.SortOrder
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.components.BrandButton
import dev.kynx.rustoon.ui.components.ComicCard
import dev.kynx.rustoon.ui.components.EmptyState
import dev.kynx.rustoon.ui.components.GenreChip
import dev.kynx.rustoon.ui.components.IconAction
import dev.kynx.rustoon.ui.components.Notice
import dev.kynx.rustoon.ui.components.SearchField
import dev.kynx.rustoon.ui.components.SectionHeader
import dev.kynx.rustoon.ui.components.listKey
import dev.kynx.rustoon.ui.theme.Space
import kotlinx.coroutines.delay

@Composable
fun DiscoverScreen(repository: RustoonRepository, open: (Screen) -> Unit) {
    var query by rememberSaveable { mutableStateOf("") }
    var source by rememberSaveable { mutableStateOf<String?>(null) }
    var language by rememberSaveable { mutableStateOf<String?>(null) }
    var genre by rememberSaveable { mutableStateOf<String?>(null) }
    var type by rememberSaveable { mutableStateOf<ContentType?>(null) }
    var sort by rememberSaveable { mutableStateOf(SortOrder.SOURCE) }
    var filtering by rememberSaveable { mutableStateOf(false) }
    val providers by produceState(emptyList<ProviderInfo>()) {
        value = runCatching { repository.providers() }.getOrDefault(emptyList())
    }
    val filter = DiscoverFilter(source, language, genre, type, sort)
    // Kept while filters are open, so the choices do not vanish between answers.
    var last by remember { mutableStateOf<Discovery?>(null) }

    Column(Modifier.fillMaxSize()) {
        SectionHeader("Discover", action = "Sources") { open(Screen.Providers) }
        Row(
            Modifier.padding(start = Space.l, end = Space.s),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            SearchField(query, { query = it }, Modifier.weight(1f))
            IconAction(R.drawable.ic_filter, "Filters", { filtering = true })
        }
        Row(
            Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = Space.l),
            horizontalArrangement = Arrangement.spacedBy(Space.s),
        ) {
            GenreChip("All sources", source == null, { source = null })
            providers.filter { it.enabled }.forEach {
                GenreChip(
                    it.name,
                    source == it.id,
                    { source = it.id },
                    Modifier.semantics { contentDescription = "Source ${it.name}" },
                )
            }
        }
        Loaded(query, filter, load = {
            // Waits for typing to pause; a newer query cancels this one.
            delay(300)
            repository.discover(query, filter).also { last = it }
        }) { result ->
            LazyVerticalGrid(
                GridCells.Adaptive(104.dp),
                Modifier.fillMaxSize(),
                contentPadding = PaddingValues(Space.l),
                horizontalArrangement = Arrangement.spacedBy(Space.m),
                verticalArrangement = Arrangement.spacedBy(Space.m),
            ) {
                items(
                    result.failures,
                    key = { "failed/" + it.providerId },
                    span = { GridItemSpan(maxLineSpan) },
                ) { Notice("${it.providerName} is unavailable: ${it.message}") }
                item(span = { GridItemSpan(maxLineSpan) }) {
                    Text(
                        "${result.items.size} titles. Your sources publish no trending or " +
                            "popularity rankings, so none are shown.",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                if (result.items.isEmpty()) {
                    item(span = { GridItemSpan(maxLineSpan) }) {
                        EmptyState(
                            "No titles found",
                            "Try another word or fewer filters.",
                            Modifier.fillMaxWidth(),
                        )
                    }
                }
                items(result.items, key = { it.reference.listKey() }) { title ->
                    ComicCard(
                        repository,
                        title,
                        { open(Screen.Details(title.reference)) },
                        supporting = listOfNotNull(
                            title.language?.uppercase(),
                            title.authors.firstOrNull(),
                        ).joinToString(" · "),
                    )
                }
            }
        }
    }

    if (filtering) {
        FilterSheet(
            choices = last,
            language = language,
            onLanguage = { language = it },
            genre = genre,
            onGenre = { genre = it },
            type = type,
            onType = { type = it },
            sort = sort,
            onSort = { sort = it },
            onReset = {
                language = null
                genre = null
                type = null
                sort = SortOrder.SOURCE
            },
            onDismiss = { filtering = false },
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
private fun FilterSheet(
    choices: Discovery?,
    language: String?,
    onLanguage: (String?) -> Unit,
    genre: String?,
    onGenre: (String?) -> Unit,
    type: ContentType?,
    onType: (ContentType?) -> Unit,
    sort: SortOrder,
    onSort: (SortOrder) -> Unit,
    onReset: () -> Unit,
    onDismiss: () -> Unit,
) {
    @Composable
    fun <T> group(title: String, options: List<Pair<T, String>>, selected: T, pick: (T) -> Unit) {
        Text(title, style = MaterialTheme.typography.titleMedium)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(Space.s)) {
            options.forEach { (value, label) ->
                GenreChip(label, value == selected, { pick(value) })
            }
        }
    }

    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            Modifier.verticalScroll(rememberScrollState())
                .padding(horizontal = Space.l)
                .navigationBarsPadding(),
            verticalArrangement = Arrangement.spacedBy(Space.s),
        ) {
            group<String?>(
                "Language",
                listOf<Pair<String?, String>>(null to "Any") +
                    choices?.languages.orEmpty().map { it to it.uppercase() },
                language,
                onLanguage,
            )
            group<ContentType?>(
                "Content type",
                listOf<Pair<ContentType?, String>>(null to "Any") +
                    choices?.contentTypes.orEmpty().map { it to it.label() },
                type,
                onType,
            )
            group<String?>(
                "Genre",
                listOf<Pair<String?, String>>(null to "Any") +
                    choices?.genres.orEmpty().map { it to it },
                genre,
                onGenre,
            )
            group(
                "Sort",
                listOf(
                    SortOrder.SOURCE to "Source order",
                    SortOrder.TITLE_ASCENDING to "Title A–Z",
                    SortOrder.TITLE_DESCENDING to "Title Z–A",
                ),
                sort,
                onSort,
            )
            Row(
                Modifier.fillMaxWidth().padding(vertical = Space.m),
                horizontalArrangement = Arrangement.spacedBy(Space.m),
            ) {
                OutlinedButton(onClick = onReset) { Text("Reset") }
                BrandButton("Done", onDismiss, Modifier.weight(1f))
            }
        }
    }
}
