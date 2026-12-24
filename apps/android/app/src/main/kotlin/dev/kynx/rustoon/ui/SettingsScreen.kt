package dev.kynx.rustoon.ui

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.core.healthCheck
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.userMessage
import dev.kynx.rustoon.ui.components.SectionTitle
import dev.kynx.rustoon.ui.reader.ReaderSettingsChoices
import java.io.ByteArrayOutputStream
import java.io.InputStream
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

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
            SectionTitle("Backup")
            BackupControls(repository) {
                scope.launch { settings = repository.readerSettings() }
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

/** Saves and reads backup files through the system file picker. */
@Composable
private fun BackupControls(repository: RustoonRepository, onRestored: () -> Unit) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var message by remember { mutableStateOf("") }

    fun attempt(action: suspend () -> String) {
        scope.launch {
            message = try {
                action()
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                error.userMessage()
            }
        }
    }

    val save = rememberLauncherForActivityResult(
        ActivityResultContracts.CreateDocument("application/json"),
    ) { uri ->
        if (uri != null) {
            attempt {
                val backup = repository.exportBackup()
                withContext(Dispatchers.IO) {
                    val output = context.contentResolver.openOutputStream(uri, "wt")
                        ?: error("Cannot write that file")
                    output.use { it.write(backup.toByteArray()) }
                }
                "Backup saved"
            }
        }
    }
    val load = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) {
            attempt {
                val backup = withContext(Dispatchers.IO) {
                    val input = context.contentResolver.openInputStream(uri)
                        ?: error("Cannot read that file")
                    input.use { readLimited(it) }
                }
                val summary = repository.restoreBackup(backup)
                onRestored()
                "Restored ${summary.titles} titles"
            }
        }
    }

    Column(
        Modifier.padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Text("The file is not encrypted and shows what you have read.")
        OutlinedButton(onClick = { save.launch("rustoon-backup.json") }) { Text("Save backup") }
        OutlinedButton(onClick = { load.launch(arrayOf("*/*")) }) { Text("Restore backup") }
        if (message.isNotEmpty()) Text(message)
    }
}

/** Stops early on a file far larger than any backup. */
private fun readLimited(input: InputStream, limit: Int = 16 * 1024 * 1024): String {
    val bytes = ByteArrayOutputStream()
    val buffer = ByteArray(64 * 1024)
    while (true) {
        val count = input.read(buffer)
        if (count < 0) return bytes.toString("UTF-8")
        require(bytes.size() + count <= limit) { "That file is too large to be a backup" }
        bytes.write(buffer, 0, count)
    }
}
