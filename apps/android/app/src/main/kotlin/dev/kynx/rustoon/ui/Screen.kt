package dev.kynx.rustoon.ui

import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.snapshots.SnapshotStateList
import androidx.compose.runtime.toMutableStateList
import dev.kynx.rustoon.core.ContentRef

/** Explicit navigation: a saveable back stack that survives process recreation. */
sealed interface Screen {
    data object Main : Screen
    data object Providers : Screen
    data object Updates : Screen
    data object History : Screen
    data class Details(val content: ContentRef) : Screen
    data class Chapter(val content: ContentRef, val chapterId: String) : Screen

    fun encode(): String = when (this) {
        Main -> "main"
        Providers -> "providers"
        Updates -> "updates"
        History -> "history"
        is Details -> listOf("details", content.providerId, content.contentId).joinToString(SEP)
        is Chapter ->
            listOf("chapter", content.providerId, content.contentId, chapterId).joinToString(SEP)
    }

    companion object {
        // Identifiers never contain control characters, so this cannot collide.
        private const val SEP = "\u0001"

        fun decode(text: String): Screen {
            val parts = text.split(SEP)
            return when {
                parts[0] == "providers" -> Providers
                parts[0] == "updates" -> Updates
                parts[0] == "history" -> History
                parts[0] == "details" && parts.size == 3 ->
                    Details(ContentRef(parts[1], parts[2]))
                parts[0] == "chapter" && parts.size == 4 ->
                    Chapter(ContentRef(parts[1], parts[2]), parts[3])
                else -> Main
            }
        }

        val StackSaver = listSaver<SnapshotStateList<Screen>, String>(
            save = { stack -> stack.map { it.encode() } },
            restore = { saved -> saved.map(::decode).toMutableStateList() },
        )
    }
}
