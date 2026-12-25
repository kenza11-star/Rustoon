package dev.kynx.rustoon.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.kynx.rustoon.R
import dev.kynx.rustoon.core.ContentInfo
import dev.kynx.rustoon.core.ContentType
import dev.kynx.rustoon.core.HomeFeed
import dev.kynx.rustoon.data.AppPreferences
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.userMessage
import dev.kynx.rustoon.ui.components.ComicCard
import dev.kynx.rustoon.ui.components.ErrorState
import dev.kynx.rustoon.ui.components.FeaturedBanner
import dev.kynx.rustoon.ui.components.IconAction
import dev.kynx.rustoon.ui.components.LoadingSkeleton
import dev.kynx.rustoon.ui.components.Mascot
import dev.kynx.rustoon.ui.components.Notice
import dev.kynx.rustoon.ui.components.SectionHeader
import dev.kynx.rustoon.ui.components.listKey
import dev.kynx.rustoon.ui.theme.Space
import java.util.Calendar
import kotlinx.coroutines.CancellationException

private fun greeting(name: String): String {
    val part = when (Calendar.getInstance().get(Calendar.HOUR_OF_DAY)) {
        in 4..11 -> "Good morning"
        in 12..17 -> "Good afternoon"
        else -> "Good evening"
    }
    return if (name.isBlank()) part else "$part, ${name.trim()}"
}

@Composable
fun HomeScreen(
    repository: RustoonRepository,
    preferences: AppPreferences,
    open: (Screen) -> Unit,
    discover: () -> Unit,
) {
    val values by preferences.values.collectAsStateWithLifecycle()
    var attempt by remember { mutableIntStateOf(0) }
    var problem by remember { mutableStateOf<String?>(null) }
    val feed by produceState(repository.lastHome, values.language, attempt) {
        problem = null
        try {
            value = repository.home(values.language)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            problem = error.userMessage()
        }
    }

    Column(Modifier.fillMaxSize()) {
        Row(
            Modifier.fillMaxWidth().padding(start = Space.l, end = Space.s, top = Space.s),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Space.m),
        ) {
            Mascot(40.dp)
            Column(Modifier.weight(1f)) {
                Text("RUSTOON", style = MaterialTheme.typography.titleLarge)
                Text(
                    greeting(values.name),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            IconAction(R.drawable.ic_updates, "Updates", { open(Screen.Updates) })
        }
        // A doorway to Discover, which has the real search field.
        Surface(
            Modifier.fillMaxWidth().padding(horizontal = Space.l, vertical = Space.s),
            shape = CircleShape,
            color = MaterialTheme.colorScheme.surfaceContainerHigh,
        ) {
            Row(
                Modifier.clickable(role = Role.Button, onClick = discover)
                    .heightIn(min = 48.dp).padding(horizontal = Space.l),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(Space.m),
            ) {
                Icon(painterResource(R.drawable.ic_search), contentDescription = null)
                Text(
                    "Search titles and authors",
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        val current = feed
        val failed = problem
        when {
            current != null -> Feed(repository, current, open, discover)
            failed != null -> ErrorState(failed, { attempt++ })
            else -> {
                LinearProgressIndicator(Modifier.fillMaxWidth())
                LoadingSkeleton()
            }
        }
    }
}

@Composable
private fun Feed(
    repository: RustoonRepository,
    feed: HomeFeed,
    open: (Screen) -> Unit,
    discover: () -> Unit,
) {
    fun details(title: ContentInfo) = open(Screen.Details(title.reference))
    LazyColumn(Modifier.fillMaxSize(), contentPadding = PaddingValues(bottom = Space.xl)) {
        items(feed.failures, key = { "failed/" + it.providerId }) {
            Notice("${it.providerName} is unavailable: ${it.message}")
        }
        feed.featured?.let { featured ->
            item { FeaturedBanner(repository, featured) { details(featured) } }
        }
        if (feed.continueReading.isNotEmpty()) {
            item { SectionHeader("Continue reading", action = "History") { open(Screen.History) } }
            item {
                Cards(feed.continueReading, { it.content.reference.listKey() }) { entry ->
                    val progress = entry.progress
                    ComicCard(
                        repository,
                        entry.content,
                        onClick = {
                            // Details sits underneath, so Back leads to the chapter list.
                            details(entry.content)
                            open(Screen.Chapter(entry.content.reference, progress.chapterId))
                        },
                        modifier = Modifier.width(CARD),
                        supporting = "Page ${progress.pageIndex + 1u} of ${progress.pageCount}",
                        progress = (progress.pageIndex + 1u).toFloat() / progress.pageCount.toFloat(),
                    )
                }
            }
        }
        titles(repository, "Trending", emptyList(), "No connected source publishes rankings.", ::details)
        POPULAR.forEach { (type, name) ->
            titles(
                repository,
                name,
                feed.catalog.filter { it.contentType == type },
                "Your sources have no ${name.removePrefix("Popular ")} yet.",
                ::details,
            )
        }
        titles(
            repository,
            "Recently updated",
            feed.recentlyUpdated,
            "New chapters of your series appear here.",
            ::details,
        )
        titles(
            repository,
            "Recommended",
            feed.recommended,
            "Everything your sources offer is in My Series.",
            ::details,
        )
        item { SectionHeader("Find more", action = "Open Discover", onAction = discover) }
    }
}

private val CARD = 120.dp

private val POPULAR = listOf(
    ContentType.MANGA to "Popular manga",
    ContentType.MANHWA to "Popular manhwa",
    ContentType.MANHUA to "Popular manhua",
)

@Composable
private fun <T> Cards(items: List<T>, key: (T) -> String, card: @Composable (T) -> Unit) {
    LazyRow(
        contentPadding = PaddingValues(horizontal = Space.l),
        horizontalArrangement = Arrangement.spacedBy(Space.m),
    ) {
        items(items, key = key) { card(it) }
    }
}

/** One row of covers, or a single honest line when there is nothing to put in it. */
private fun androidx.compose.foundation.lazy.LazyListScope.titles(
    repository: RustoonRepository,
    name: String,
    values: List<ContentInfo>,
    empty: String,
    open: (ContentInfo) -> Unit,
) {
    item { SectionHeader(name) }
    item {
        if (values.isEmpty()) {
            Text(
                empty,
                Modifier.padding(horizontal = Space.l),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        } else {
            Cards(values, { it.reference.listKey() }) {
                ComicCard(repository, it, { open(it) }, Modifier.width(CARD))
            }
        }
    }
}
