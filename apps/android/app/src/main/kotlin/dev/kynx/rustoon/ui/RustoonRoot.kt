package dev.kynx.rustoon.ui

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.reader.ReaderScreen

@Composable
fun RustoonRoot(repository: RustoonRepository) {
    val stack = rememberSaveable(saver = Screen.StackSaver) {
        mutableStateListOf<Screen>(Screen.Home)
    }
    val states = rememberSaveableStateHolder()
    BackHandler(enabled = stack.size > 1) { stack.removeAt(stack.lastIndex) }

    val screen = stack.last()
    // Keyed per screen, so going back restores scroll positions and a new
    // chapter never shows the previous chapter's state.
    states.SaveableStateProvider(screen.encode()) {
        when (screen) {
            Screen.Home -> HomeScreen(repository) { stack.add(Screen.Details(it)) }
            is Screen.Details -> DetailsScreen(repository, screen.content) { chapterId ->
                stack.add(Screen.Chapter(screen.content, chapterId))
            }
            is Screen.Chapter -> ReaderScreen(repository, screen.content, screen.chapterId) {
                stack[stack.lastIndex] = Screen.Chapter(screen.content, it)
            }
        }
    }
}
