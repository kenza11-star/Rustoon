package dev.kynx.rustoon.ui

import androidx.annotation.DrawableRes
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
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
import dev.kynx.rustoon.data.AppPreferences
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.theme.Brand

enum class Tab(val label: String, @param:DrawableRes val icon: Int) {
    HOME("Home", R.drawable.ic_home),
    DISCOVER("Discover", R.drawable.ic_discover),
    MY_SERIES("My Series", R.drawable.ic_series),
    DOWNLOADS("Downloads", R.drawable.ic_downloads),
    PROFILE("Profile", R.drawable.ic_profile),
}

@Composable
private fun BottomNavigation(selected: Tab, onSelect: (Tab) -> Unit) {
    NavigationBar(containerColor = MaterialTheme.colorScheme.surfaceContainer) {
        Tab.entries.forEach {
            NavigationBarItem(
                selected = it == selected,
                onClick = { onSelect(it) },
                // The label below already names the item.
                icon = { Icon(painterResource(it.icon), contentDescription = null) },
                label = { Text(it.label, maxLines = 1) },
                colors = NavigationBarItemDefaults.colors(
                    indicatorColor = Brand.Orange,
                    selectedIconColor = Brand.Ink,
                ),
            )
        }
    }
}

@Composable
fun MainScreen(
    repository: RustoonRepository,
    preferences: AppPreferences,
    open: (Screen) -> Unit,
) {
    var tab by rememberSaveable { mutableStateOf(Tab.HOME) }
    val states = rememberSaveableStateHolder()
    Scaffold(bottomBar = { BottomNavigation(tab) { tab = it } }) { insets ->
        Box(Modifier.padding(insets).consumeWindowInsets(insets)) {
            states.SaveableStateProvider(tab.name) {
                when (tab) {
                    Tab.HOME -> HomeScreen(repository, preferences, open) { tab = Tab.DISCOVER }
                    Tab.DISCOVER -> DiscoverScreen(repository, open)
                    Tab.MY_SERIES -> MySeriesScreen(repository, preferences, open) {
                        tab = Tab.DISCOVER
                    }
                    Tab.DOWNLOADS -> DownloadsScreen(repository, open)
                    Tab.PROFILE -> ProfileScreen(repository, preferences, open)
                }
            }
        }
    }
}
