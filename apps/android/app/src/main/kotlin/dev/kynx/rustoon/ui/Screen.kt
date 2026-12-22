package dev.kynx.rustoon.ui

import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.snapshots.SnapshotStateList
import androidx.compose.runtime.toMutableStateList
import dev.kynx.rustoon.core.ContentRef

/** Explicit navigation: a saveable back stack that survives process recreation. */
sealed interface Screen {
    data object Home : Screen
    data class Details(val content: ContentRef) : Screen
    data class Chapter(val content: ContentRef, val chapterId: String) : Screen

    fun encode(): String = when (this) {
        Home -> "home"
        is Details -> listOf("details", content.providerId, content.contentId).joinToString(SEP)
        is Chapter ->
            listOf("chapter", content.providerId, content.contentId, chapterId).joinToString(SEP)
    }

    companion object {
        // Identifiers never contain control characters, so this cannot collide.
        private const val SEP = "\u0001"

        fun decode(text: String): Screen {
            val parts = text.split(SEP)
            return when (parts[0]) {
                "details" -> Details(ContentRef(parts[1], parts[2]))
                "chapter" -> Chapter(ContentRef(parts[1], parts[2]), parts[3])
                else -> Home
            }
        }

        val StackSaver = listSaver<SnapshotStateList<Screen>, String>(
            save = { stack -> stack.map { it.encode() } },
            restore = { saved -> saved.map(::decode).toMutableStateList() },
        )
    }
}
