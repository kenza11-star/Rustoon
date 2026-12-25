package dev.kynx.rustoon.ui

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import dev.kynx.rustoon.data.AppPreferences
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.reader.ReaderScreen

@Composable
fun RustoonRoot(repository: RustoonRepository, preferences: AppPreferences) {
    val stack = rememberSaveable(saver = Screen.StackSaver) {
        mutableStateListOf<Screen>(Screen.Main)
    }
    val states = rememberSaveableStateHolder()

    // A closed screen forgets its state, so reopening it reads the database again.
    fun back() {
        if (stack.size > 1) states.removeState(stack.removeAt(stack.lastIndex).encode())
    }
    fun open(screen: Screen) {
        stack.add(screen)
    }
    BackHandler(enabled = stack.size > 1) { back() }

    val screen = stack.last()
    states.SaveableStateProvider(screen.encode()) {
        when (screen) {
            Screen.Main -> MainScreen(repository, preferences, ::open)
            Screen.Providers -> ProvidersScreen(repository, ::back, ::open)
            Screen.Updates -> UpdatesScreen(repository, ::back, ::open)
            Screen.History -> HistoryScreen(repository, ::back, ::open)
            is Screen.Details -> DetailsScreen(repository, screen.content, ::back) { chapterId ->
                open(Screen.Chapter(screen.content, chapterId))
            }
            is Screen.Chapter ->
                ReaderScreen(repository, preferences, screen.content, screen.chapterId, ::back) {
                    stack[stack.lastIndex] = Screen.Chapter(screen.content, it)
                    states.removeState(screen.encode())
                }
        }
    }
}
