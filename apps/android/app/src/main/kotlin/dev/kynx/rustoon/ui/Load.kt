package dev.kynx.rustoon.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import dev.kynx.rustoon.data.userMessage
import dev.kynx.rustoon.ui.components.ErrorState
import dev.kynx.rustoon.ui.components.LoadingSkeleton
import kotlinx.coroutines.CancellationException

sealed interface Load<out T> {
    data object Loading : Load<Nothing>
    data class Ready<T>(val value: T) : Load<T>
    data class Failed(val message: String) : Load<Nothing>
}

/** Runs [load] again whenever [keys] change, then shows loading, error or [content]. */
@Composable
fun <T> Loaded(
    vararg keys: Any?,
    load: suspend () -> T,
    content: @Composable (T) -> Unit,
) {
    var attempt by remember { mutableIntStateOf(0) }
    val state by produceState<Load<T>>(Load.Loading, attempt, *keys) {
        value = try {
            Load.Ready(load())
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            Load.Failed(error.userMessage())
        }
    }
    when (val current = state) {
        Load.Loading -> LoadingSkeleton()
        is Load.Failed -> ErrorState(current.message, { attempt++ })
        is Load.Ready -> content(current.value)
    }
}
