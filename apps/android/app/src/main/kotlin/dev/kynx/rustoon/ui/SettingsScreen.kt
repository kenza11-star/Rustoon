package dev.kynx.rustoon.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.core.healthCheck
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.components.SectionTitle
import dev.kynx.rustoon.ui.reader.ReaderSettingsChoices
import kotlinx.coroutines.launch

@Composable
fun SettingsScreen(repository: RustoonRepository, open: (Screen) -> Unit) {
    val scope = rememberCoroutineScope()
    Loaded(load = { repository.readerSettings() to repository.cacheSizeBytes() }) {
            (savedSettings, savedSize) ->
        var settings by remember { mutableStateOf(savedSettings) }
        var cacheBytes by remember { mutableLongStateOf(savedSize) }
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
            SectionTitle("Reader")
            Column(Modifier.padding(horizontal = 16.dp)) {
                ReaderSettingsChoices(settings) {
                    settings = it
                    scope.launch { repository.saveReaderSettings(it) }
                }
            }
            SectionTitle("Sources")
            OutlinedButton(
                onClick = { open(Screen.Providers) },
                modifier = Modifier.padding(horizontal = 16.dp),
            ) { Text("Manage sources") }
            SectionTitle("Storage")
            Column(
                Modifier.padding(horizontal = 16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text("Page cache: ${cacheBytes / (1024 * 1024)} MB of 256 MB")
                Text("Downloaded chapters are not part of the cache.")
                OutlinedButton(onClick = {
                    scope.launch {
                        repository.clearCache()
                        cacheBytes = repository.cacheSizeBytes()
                    }
                }) { Text("Clear cache") }
            }
            SectionTitle("About")
            Text(
                "Rustoon ${healthCheck().coreVersion}. A reader and library manager. " +
                    "It hosts no content and only uses sources that permit it.",
                Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
            )
        }
    }
}
