package dev.kynx.rustoon.ui

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.saveable.rememberSaveable
import dev.kynx.rustoon.data.RustoonRepository

@Composable
fun RustoonRoot(repository: RustoonRepository) {
    val stack = rememberSaveable(saver = Screen.StackSaver) {
        mutableStateListOf<Screen>(Screen.Home)
    }
    BackHandler(enabled = stack.size > 1) { stack.removeAt(stack.lastIndex) }

    when (val screen = stack.last()) {
        Screen.Home -> HomeScreen(repository) { stack.add(Screen.Details(it)) }
        is Screen.Details -> DetailsScreen(repository, screen.content) { chapterId ->
            stack.add(Screen.Chapter(screen.content, chapterId))
        }
        is Screen.Chapter -> ChapterScreen(repository, screen.content, screen.chapterId)
    }
}
