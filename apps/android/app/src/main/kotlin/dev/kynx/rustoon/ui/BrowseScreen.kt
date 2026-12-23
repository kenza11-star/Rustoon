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
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.core.ProviderInfo
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.components.TitleRow
import dev.kynx.rustoon.ui.components.listKey
import kotlinx.coroutines.delay

@Composable
fun BrowseScreen(repository: RustoonRepository, open: (Screen) -> Unit) {
    var query by rememberSaveable { mutableStateOf("") }
    var source by rememberSaveable { mutableStateOf<String?>(null) }
    val providers by produceState(emptyList<ProviderInfo>()) {
        value = runCatching { repository.providers() }.getOrDefault(emptyList())
    }

    Column(Modifier.fillMaxSize()) {
        OutlinedTextField(
            value = query,
            onValueChange = { query = it },
            label = { Text("Search") },
            singleLine = true,
            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
        )
        Row(
            Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            FilterChip(source == null, { source = null }, { Text("All sources") })
            providers.filter { it.enabled }.forEach {
                FilterChip(source == it.id, { source = it.id }, { Text(it.name) })
            }
        }
        Loaded(query, source, load = {
            // Waits for typing to pause; a newer query cancels this one.
            delay(300)
            repository.search(query, source)
        }) { result ->
            LazyColumn(Modifier.fillMaxSize()) {
                items(result.failures, key = { "failed/" + it.providerId }) {
                    Text(
                        "${it.providerName} is unavailable: ${it.message}",
                        color = MaterialTheme.colorScheme.error,
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                    )
                }
                if (result.items.isEmpty()) {
                    item { Text("No titles found", Modifier.padding(16.dp)) }
                }
                items(result.items, key = { it.reference.listKey() }) { title ->
                    TitleRow(repository, title) { open(Screen.Details(title.reference)) }
                }
            }
        }
    }
}
