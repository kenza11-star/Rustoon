package dev.kynx.rustoon.ui

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.kynx.rustoon.core.healthCheck
import dev.kynx.rustoon.data.AppPreferences
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.data.ThemeMode
import dev.kynx.rustoon.data.userMessage
import dev.kynx.rustoon.ui.components.GenreChip
import dev.kynx.rustoon.ui.components.Mascot
import dev.kynx.rustoon.ui.components.SectionHeader
import dev.kynx.rustoon.ui.reader.ReaderSettingsChoices
import dev.kynx.rustoon.ui.theme.Space
import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.util.Locale
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** The languages the connected sources publish in. */
private val LANGUAGES = listOf("en", "id", "fr", "es", "de", "ja", "pt")

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ProfileScreen(
    repository: RustoonRepository,
    preferences: AppPreferences,
    open: (Screen) -> Unit,
) {
    val scope = rememberCoroutineScope()
    val values by preferences.values.collectAsStateWithLifecycle()
    Loaded(load = { repository.readerSettings() to repository.cacheSizeBytes() }) {
            (savedSettings, savedSize) ->
        var settings by remember { mutableStateOf(savedSettings) }
        var cacheBytes by remember { mutableLongStateOf(savedSize) }
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
            SectionHeader("Profile")
            OutlinedTextField(
                values.name,
                { name -> preferences.change { it.copy(name = name.take(30)) } },
                label = { Text("Your name (for the greeting)") },
                singleLine = true,
                modifier = Modifier.fillMaxWidth().padding(horizontal = Space.l),
            )
            FlowRow(
                Modifier.padding(horizontal = Space.l, vertical = Space.m),
                horizontalArrangement = Arrangement.spacedBy(Space.s),
            ) {
                OutlinedButton(onClick = { open(Screen.History) }) { Text("History") }
                OutlinedButton(onClick = { open(Screen.Updates) }) { Text("Updates") }
                OutlinedButton(onClick = { open(Screen.Providers) }) { Text("Manage sources") }
            }

            SectionHeader("Appearance")
            FlowRow(
                Modifier.padding(horizontal = Space.l),
                horizontalArrangement = Arrangement.spacedBy(Space.s),
            ) {
                ThemeMode.entries.forEach { mode ->
                    val label = when (mode) {
                        ThemeMode.SYSTEM -> "Follow system"
                        ThemeMode.LIGHT -> "Light"
                        ThemeMode.DARK -> "Dark"
                    }
                    GenreChip(label, values.theme == mode, {
                        preferences.change { it.copy(theme = mode) }
                    })
                }
            }

            SectionHeader("Language")
            Text(
                "Preferred edition when a source has several. The app itself is in English.",
                Modifier.padding(horizontal = Space.l),
                style = MaterialTheme.typography.bodySmall,
            )
            FlowRow(
                Modifier.padding(horizontal = Space.l),
                horizontalArrangement = Arrangement.spacedBy(Space.s),
            ) {
                LANGUAGES.forEach { code ->
                    val name = Locale.forLanguageTag(code).getDisplayLanguage(Locale.ENGLISH)
                    GenreChip(name, values.language == code, {
                        preferences.change { it.copy(language = code) }
                    })
                }
            }

            SectionHeader("Reading")
            Column(Modifier.padding(horizontal = Space.l)) {
                ReaderSettingsChoices(settings) {
                    settings = it
                    scope.launch { repository.saveReaderSettings(it) }
                }
            }

            SectionHeader("Downloads")
            Row(
                Modifier.fillMaxWidth().padding(horizontal = Space.l),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text("Download on Wi-Fi only", Modifier.weight(1f))
                Switch(
                    values.wifiOnlyDownloads,
                    { on -> preferences.change { it.copy(wifiOnlyDownloads = on) } },
                    modifier = Modifier.semantics { contentDescription = "Download on Wi-Fi only" },
                )
            }

            SectionHeader("Storage")
            Column(
                Modifier.padding(horizontal = Space.l),
                verticalArrangement = Arrangement.spacedBy(Space.s),
            ) {
                Text("Page cache: ${megabytes(cacheBytes)} of 256 MB")
                Text("Downloaded chapters are managed in the Downloads tab.")
                OutlinedButton(onClick = {
                    scope.launch {
                        repository.clearCache()
                        cacheBytes = repository.cacheSizeBytes()
                    }
                }) { Text("Clear cache") }
            }

            SectionHeader("Backup and restore")
            BackupControls(repository) {
                scope.launch { settings = repository.readerSettings() }
            }

            SectionHeader("About")
            Row(
                Modifier.padding(horizontal = Space.l, vertical = Space.s),
                horizontalArrangement = Arrangement.spacedBy(Space.m),
            ) {
                Mascot(56.dp)
                Text(
                    "Rustoon ${healthCheck().coreVersion}. A reader and library manager. " +
                        "It hosts no content and only uses sources that permit it.",
                )
            }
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
        Modifier.padding(horizontal = Space.l),
        verticalArrangement = Arrangement.spacedBy(Space.s),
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
