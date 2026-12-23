package dev.kynx.rustoon.ui

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.selection.toggleable
import androidx.compose.material3.ListItem
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.data.RustoonRepository
import kotlinx.coroutines.launch

@Composable
fun ProvidersScreen(repository: RustoonRepository, back: () -> Unit) {
    val scope = rememberCoroutineScope()
    var revision by remember { mutableIntStateOf(0) }
    BackScaffold("Sources", back) {
        Loaded(revision, load = { repository.providers() }) { providers ->
            LazyColumn(Modifier.fillMaxSize()) {
                items(providers, key = { it.id }) { provider ->
                    ListItem(
                        headlineContent = { Text(provider.name) },
                        supportingContent = {
                            Text("${provider.attribution}\nPermission: ${provider.permission}")
                        },
                        trailingContent = { Switch(provider.enabled, onCheckedChange = null) },
                        modifier = Modifier.toggleable(provider.enabled, role = Role.Switch) {
                            scope.launch {
                                repository.setProviderEnabled(provider.id, it)
                                revision++
                            }
                        },
                    )
                }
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
