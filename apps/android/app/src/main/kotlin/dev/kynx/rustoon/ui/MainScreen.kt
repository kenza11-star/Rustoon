package dev.kynx.rustoon.ui

import androidx.annotation.DrawableRes
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import dev.kynx.rustoon.R
import dev.kynx.rustoon.data.RustoonRepository

enum class Tab(val label: String, @param:DrawableRes val icon: Int) {
    HOME("Home", R.drawable.ic_home),
    LIBRARY("Library", R.drawable.ic_library),
    BROWSE("Browse", R.drawable.ic_browse),
    HISTORY("History", R.drawable.ic_history),
    SETTINGS("Settings", R.drawable.ic_settings),
}

@Composable
fun MainScreen(repository: RustoonRepository, open: (Screen) -> Unit) {
    var tab by rememberSaveable { mutableStateOf(Tab.HOME) }
    val states = rememberSaveableStateHolder()
    Scaffold(
        bottomBar = {
            NavigationBar {
                Tab.entries.forEach {
                    NavigationBarItem(
                        selected = it == tab,
                        onClick = { tab = it },
                        // The label below already names the item.
                        icon = { Icon(painterResource(it.icon), contentDescription = null) },
                        label = { Text(it.label) },
                    )
                }
            }
        },
    ) { insets ->
        Box(Modifier.padding(insets)) {
            states.SaveableStateProvider(tab.name) {
                when (tab) {
                    Tab.HOME -> HomeScreen(repository, open) { tab = Tab.BROWSE }
                    Tab.LIBRARY -> LibraryScreen(repository, open)
                    Tab.BROWSE -> BrowseScreen(repository, open)
                    Tab.HISTORY -> HistoryScreen(repository, open)
                    Tab.SETTINGS -> SettingsScreen(repository, open)
                }
            }
        }
    }
}
