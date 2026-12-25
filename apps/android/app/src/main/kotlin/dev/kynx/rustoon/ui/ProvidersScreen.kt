package dev.kynx.rustoon.ui

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.PrimaryTabRow
import androidx.compose.material3.Tab
import androidx.compose.material3.Switch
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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.core.ContentCategory
import dev.kynx.rustoon.core.LinkedSource
import dev.kynx.rustoon.core.ProviderInfo
import dev.kynx.rustoon.core.SourceFeature
import dev.kynx.rustoon.core.SourceHealth
import dev.kynx.rustoon.core.SourceKind
import dev.kynx.rustoon.core.linkedSources
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.userMessage
import dev.kynx.rustoon.ui.components.SectionHeader
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

/** The source manager: what can be read, on what ground, and whether it works. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ProvidersScreen(repository: RustoonRepository, back: () -> Unit, open: (Screen) -> Unit) {
    val scope = rememberCoroutineScope()
    var revision by remember { mutableIntStateOf(0) }
    var language by rememberSaveable { mutableStateOf<String?>(null) }
    var category by rememberSaveable { mutableStateOf<ContentCategory?>(null) }
    var checking by remember { mutableStateOf(emptySet<String>()) }
    var problem by remember { mutableStateOf<String?>(null) }
    // Kept across reloads, so the list does not jump back to the top.
    var providers by remember { mutableStateOf<List<ProviderInfo>>(emptyList()) }
    val linked = remember { linkedSources() }
    var page by rememberSaveable { mutableStateOf(SourcePage.SOURCES) }

    BackScaffold("Source Manager", back) {
        LaunchedEffect(revision) {
            try {
                providers = repository.providers()
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                problem = error.userMessage()
            }
        }
        val languages = (providers.flatMap { it.languages } + linked.flatMap { it.languages })
            .distinct().sorted()
        val categories = (providers.flatMap { it.categories } + linked.flatMap { it.categories })
            .distinct().sortedBy { it.ordinal }
        fun shown(languagesOf: List<String>, categoriesOf: List<ContentCategory>) =
            (language == null || language in languagesOf) &&
                (category == null || category in categoriesOf)

        fun attempt(action: suspend () -> Unit) {
            scope.launch {
                problem = null
                try {
                    action()
                } catch (cancelled: CancellationException) {
                    throw cancelled
                } catch (error: Exception) {
                    problem = error.userMessage()
                }
                revision++
            }
        }

        Column(Modifier.fillMaxSize()) {
        PrimaryTabRow(page.ordinal) {
            SourcePage.entries.forEach {
                Tab(page == it, { page = it }, text = { Text(it.title) })
            }
        }
        when (page) {
        SourcePage.EXTENSIONS -> Extensions(providers)
        SourcePage.MIGRATION -> Migration(repository, open)
        SourcePage.SOURCES -> LazyColumn(Modifier.fillMaxSize()) {
            item {
                Column(Modifier.padding(horizontal = 16.dp)) {
                    Choices("All languages", languages, language, { it }) { language = it }
                    Choices("All kinds", categories, category, ::categoryName) { category = it }
                    problem?.let { Text(it, color = MaterialTheme.colorScheme.error) }
                }
            }
            item { SectionHeader("Readable in the app") }
            items(providers.filter { shown(it.languages, it.categories) }, key = { it.id }) {
                ProviderCard(
                    it,
                    checking = it.id in checking,
                    onEnabled = { on -> attempt { repository.setProviderEnabled(it.id, on) } },
                    onCheck = {
                        checking = checking + it.id
                        attempt {
                            try {
                                repository.checkProvider(it.id)
                            } finally {
                                checking = checking - it.id
                            }
                        }
                    },
                )
                HorizontalDivider()
            }
            item { SectionHeader("Official websites only") }
            item {
                Text(
                    "Rustoon has no permission to show these, so it only opens their " +
                        "official sites. It is not affiliated with them.",
                    Modifier.padding(horizontal = 16.dp),
                )
            }
            items(
                linked.filter { shown(it.languages, it.categories) },
                key = { "link/" + it.id },
            ) { LinkedCard(it) }
            item {
                Text(
                    "Turning a source off keeps your library and downloads.",
                    Modifier.padding(16.dp),
                )
            }
        }
        }
        }
    }
}

private enum class SourcePage(val title: String) {
    SOURCES("Sources"),
    EXTENSIONS("Extensions"),
    MIGRATION("Migration"),
}

@Composable
private fun <T : Any> Choices(
    all: String,
    values: List<T>,
    selected: T?,
    name: (T) -> String,
    onSelect: (T?) -> Unit,
) {
    Row(
        Modifier.horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        FilterChip(selected == null, { onSelect(null) }, { Text(all) })
        values.forEach { FilterChip(selected == it, { onSelect(it) }, { Text(name(it)) }) }
    }
}

@Composable
private fun ProviderCard(
    provider: ProviderInfo,
    checking: Boolean,
    onEnabled: (Boolean) -> Unit,
    onCheck: () -> Unit,
) {
    val links = LocalUriHandler.current
    val health = when (val current = provider.health) {
        SourceHealth.Unknown -> "Not checked"
        SourceHealth.Healthy -> "Healthy"
        is SourceHealth.Failing -> "Failing: ${current.message}"
    }
    val state = when {
        !provider.compatible -> "Not compatible"
        provider.enabled -> "On"
        else -> "Off"
    }
    Column(Modifier.fillMaxWidth().padding(16.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                provider.name,
                style = MaterialTheme.typography.titleMedium,
                modifier = Modifier.weight(1f),
            )
            Switch(
                provider.enabled,
                onCheckedChange = onEnabled,
                enabled = provider.compatible,
                modifier = Modifier.semantics { contentDescription = "Use ${provider.name}" },
            )
        }
        // Names the source, so screen readers can tell the status lines apart.
        Text(
            "Status: $state · $health",
            modifier = Modifier.semantics {
                contentDescription = "${provider.name} status: $state · $health"
            },
        )
        Text(
            "${kindName(provider.kind)} · " +
                provider.categories.joinToString { categoryName(it) },
        )
        Text("Languages: ${provider.languages.joinToString()}")
        Text("Can: ${provider.features.joinToString { featureName(it) }}")
        Text("Version ${provider.version} · provider API ${provider.apiVersion}")
        Text("Permission: ${provider.permission}")
        Text(provider.attribution, style = MaterialTheme.typography.labelMedium)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OutlinedButton(
                onClick = onCheck,
                enabled = provider.enabled && !checking,
                modifier = Modifier.semantics { contentDescription = "Check ${provider.name}" },
            ) { Text(if (checking) "Checking…" else "Check") }
            // A device without a browser must not crash the app.
            TextButton(onClick = { runCatching { links.openUri(provider.permissionUrl) } }) {
                Text("Permission")
            }
            TextButton(onClick = { runCatching { links.openUri(provider.provenanceUrl) } }) {
                Text("Where it comes from")
            }
        }
    }
}

@Composable
private fun LinkedCard(source: LinkedSource) {
    val links = LocalUriHandler.current
    Column(Modifier.fillMaxWidth().padding(16.dp)) {
        Text(source.name, style = MaterialTheme.typography.titleMedium)
        Text(source.categories.joinToString { categoryName(it) })
        OutlinedButton(
            onClick = { runCatching { links.openUri(source.url) } },
            modifier = Modifier.semantics { contentDescription = "Open ${source.name} website" },
        ) { Text("Open official website") }
    }
}

private fun categoryName(category: ContentCategory) = when (category) {
    ContentCategory.MANGA -> "Manga"
    ContentCategory.WEBTOON -> "Webtoon"
    ContentCategory.WEBCOMIC -> "Webcomic"
    ContentCategory.COMIC_STRIP -> "Comic strip"
    ContentCategory.SAMPLE -> "Samples"
}

private fun kindName(kind: SourceKind) = when (kind) {
    SourceKind.OFFICIAL_API -> "Official API"
    SourceKind.LICENSED -> "Licensed"
    SourceKind.PUBLIC_DOMAIN -> "Public domain"
    SourceKind.AUTHORIZED -> "Authorized"
    SourceKind.BUNDLED -> "Built in"
}

private fun featureName(feature: SourceFeature) = when (feature) {
    SourceFeature.SEARCH -> "search"
    SourceFeature.DETAILS -> "details"
    SourceFeature.CHAPTERS -> "chapters"
    SourceFeature.PAGES -> "read pages"
}
