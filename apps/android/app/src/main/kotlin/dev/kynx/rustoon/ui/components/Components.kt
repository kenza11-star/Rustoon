package dev.kynx.rustoon.ui.components

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.core.ContentInfo
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.reader.decodeImage
import kotlinx.coroutines.CancellationException

@Composable
fun SectionTitle(text: String) {
    Text(
        text,
        style = MaterialTheme.typography.titleLarge,
        modifier = Modifier.padding(16.dp).semantics { heading() },
    )
}

/** Decorative: the title next to it says what it is. */
@Composable
fun Cover(repository: RustoonRepository, content: ContentRef, width: Int = 56) {
    val image by produceState<ImageBitmap?>(null, content) {
        value = try {
            repository.coverFile(content)?.let { decodeImage(it, width * 3) }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            // Offline or missing: the placeholder stays.
            null
        }
    }
    Box(
        Modifier.size(width.dp, (width * 3 / 2).dp)
            .background(MaterialTheme.colorScheme.surfaceContainer),
    ) {
        image?.let {
            Image(it, null, Modifier.size(width.dp, (width * 3 / 2).dp), contentScale = ContentScale.Crop)
        }
    }
}

@Composable
fun TitleRow(
    repository: RustoonRepository,
    title: ContentInfo,
    supporting: String = title.authors.joinToString(),
    onClick: () -> Unit,
) {
    ListItem(
        leadingContent = { Cover(repository, title.reference) },
        headlineContent = { Text(title.title) },
        supportingContent = { Text(supporting) },
        modifier = Modifier.clickable(role = Role.Button, onClick = onClick),
    )
}

fun ContentRef.listKey() = "$providerId/$contentId"
