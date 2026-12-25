package dev.kynx.rustoon.ui.components

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.kynx.rustoon.R
import dev.kynx.rustoon.core.ContentInfo
import dev.kynx.rustoon.core.ContentRef
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.reader.decodeImage
import dev.kynx.rustoon.ui.theme.Brand
import dev.kynx.rustoon.ui.theme.Space
import kotlinx.coroutines.CancellationException

fun ContentRef.listKey() = "$providerId/$contentId"

/** The name people know a source by. */
fun sourceName(providerId: String) = when (providerId) {
    "peppercarrot" -> "Pepper&Carrot"
    "commons" -> "Wikimedia Commons"
    "demo" -> "Rustoon samples"
    else -> providerId
}

/** The Rustoon crab. Decorative wherever a label already says where we are. */
@Composable
fun Mascot(size: Dp, modifier: Modifier = Modifier) {
    Image(painterResource(R.drawable.ic_crab), null, modifier.size(size))
}

@Composable
fun SectionHeader(
    title: String,
    modifier: Modifier = Modifier,
    action: String? = null,
    onAction: () -> Unit = {},
) {
    Row(
        modifier.fillMaxWidth().heightIn(min = 48.dp).padding(start = Space.l, end = Space.s),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            title,
            style = MaterialTheme.typography.titleLarge,
            modifier = Modifier.weight(1f).semantics { heading() },
        )
        if (action != null) TextButton(onClick = onAction) { Text(action) }
    }
}

/** The main action of a screen, in the brand orange. */
@Composable
fun BrandButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    Button(
        onClick = onClick,
        modifier = modifier.heightIn(min = 48.dp),
        enabled = enabled,
        colors = ButtonDefaults.buttonColors(containerColor = Brand.Orange, contentColor = Brand.Ink),
    ) { Text(text) }
}

/** Cover art filling [modifier]. Decorative: the title next to it says what it is. */
@Composable
fun ComicPoster(repository: RustoonRepository, content: ContentRef, modifier: Modifier) {
    val image by produceState<ImageBitmap?>(null, content) {
        value = try {
            repository.coverFile(content)?.let { decodeImage(it, 360) }
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (error: Exception) {
            // Offline or missing: the placeholder stays.
            null
        }
    }
    Box(
        modifier.clip(MaterialTheme.shapes.medium)
            .background(MaterialTheme.colorScheme.surfaceVariant),
        Alignment.Center,
    ) {
        val cover = image
        if (cover == null) {
            Mascot(40.dp, Modifier.alpha(0.35f))
        } else {
            Image(cover, null, Modifier.fillMaxSize(), contentScale = ContentScale.Crop)
        }
    }
}

/** A cover with its title under it, for rows and grids. */
@Composable
fun ComicCard(
    repository: RustoonRepository,
    title: ContentInfo,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    supporting: String? = sourceName(title.reference.providerId),
    badge: String? = null,
    progress: Float? = null,
) {
    Column(
        modifier.clip(MaterialTheme.shapes.medium)
            .clickable(role = Role.Button, onClick = onClick)
            .padding(bottom = Space.xs),
        verticalArrangement = Arrangement.spacedBy(Space.xs),
    ) {
        Box {
            ComicPoster(repository, title.reference, Modifier.fillMaxWidth().aspectRatio(2f / 3f))
            if (badge != null) {
                Surface(
                    Modifier.padding(Space.xs),
                    color = Brand.Orange,
                    contentColor = Brand.Ink,
                    shape = MaterialTheme.shapes.extraSmall,
                ) {
                    Text(
                        badge,
                        Modifier.padding(horizontal = 6.dp, vertical = 2.dp),
                        style = MaterialTheme.typography.labelSmall,
                    )
                }
            }
        }
        if (progress != null) ReadingProgressIndicator(progress)
        Text(
            title.title,
            style = MaterialTheme.typography.titleSmall,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )
        if (supporting != null) {
            Text(
                supporting,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
fun FeaturedBanner(repository: RustoonRepository, title: ContentInfo, onClick: () -> Unit) {
    Surface(
        Modifier.fillMaxWidth().padding(horizontal = Space.l),
        shape = MaterialTheme.shapes.large,
        color = MaterialTheme.colorScheme.surfaceContainerHigh,
    ) {
        Row(
            Modifier.clickable(role = Role.Button, onClick = onClick).padding(Space.m),
            horizontalArrangement = Arrangement.spacedBy(Space.l),
        ) {
            ComicPoster(repository, title.reference, Modifier.width(112.dp).aspectRatio(2f / 3f))
            Column(verticalArrangement = Arrangement.spacedBy(Space.s)) {
                Text(
                    "Featured",
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.primary,
                )
                Text(
                    title.title,
                    style = MaterialTheme.typography.headlineSmall,
                    maxLines = 3,
                    overflow = TextOverflow.Ellipsis,
                )
                title.description?.let {
                    Text(
                        it,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 3,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                ProviderBadge(sourceName(title.reference.providerId))
            }
        }
    }
}

@Composable
fun ProviderBadge(name: String) {
    Surface(
        color = MaterialTheme.colorScheme.secondaryContainer,
        contentColor = MaterialTheme.colorScheme.onSecondaryContainer,
        shape = MaterialTheme.shapes.extraSmall,
    ) {
        Text(
            name,
            Modifier.padding(horizontal = Space.s, vertical = 2.dp),
            style = MaterialTheme.typography.labelMedium,
        )
    }
}

@Composable
fun GenreChip(label: String, selected: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    FilterChip(selected, onClick, { Text(label) }, modifier)
}

@Composable
fun SearchField(
    query: String,
    onQuery: (String) -> Unit,
    modifier: Modifier = Modifier,
    hint: String = "Search titles and authors",
) {
    OutlinedTextField(
        value = query,
        onValueChange = onQuery,
        placeholder = { Text(hint) },
        leadingIcon = { Icon(painterResource(R.drawable.ic_search), contentDescription = null) },
        trailingIcon = if (query.isEmpty()) {
            null
        } else {
            { TextButton(onClick = { onQuery("") }) { Text("Clear") } }
        },
        singleLine = true,
        shape = CircleShape,
        modifier = modifier.fillMaxWidth().semantics { contentDescription = "Search" },
    )
}

@Composable
fun ReadingProgressIndicator(fraction: Float, modifier: Modifier = Modifier) {
    LinearProgressIndicator(
        progress = { fraction.coerceIn(0f, 1f) },
        modifier = modifier.fillMaxWidth().height(4.dp),
        color = Brand.Orange,
        trackColor = MaterialTheme.colorScheme.outlineVariant,
        drawStopIndicator = {},
    )
}

@Composable
fun ChapterListItem(
    title: String,
    supporting: String?,
    read: Boolean,
    onClick: () -> Unit,
    trailing: @Composable () -> Unit,
) {
    ListItem(
        leadingContent = { UnreadDot(!read) },
        headlineContent = {
            Text(
                title,
                color = if (read) {
                    MaterialTheme.colorScheme.onSurfaceVariant
                } else {
                    MaterialTheme.colorScheme.onSurface
                },
            )
        },
        supportingContent = supporting?.let { { Text(it) } },
        trailingContent = trailing,
        colors = ListItemDefaults.colors(containerColor = Color.Transparent),
        modifier = Modifier.clickable(role = Role.Button, onClick = onClick),
    )
}

@Composable
private fun UnreadDot(unread: Boolean) {
    Box(
        Modifier.size(8.dp).clip(CircleShape)
            .background(if (unread) Brand.Orange else Color.Transparent)
            .semantics { contentDescription = if (unread) "Unread" else "Read" },
    )
}

/** A title, what happened to it, and what can be done about it. */
@Composable
fun UpdateListItem(
    repository: RustoonRepository,
    content: ContentInfo,
    headline: String,
    supporting: String,
    onClick: () -> Unit,
    progress: Float? = null,
    read: Boolean = false,
    trailing: @Composable () -> Unit = {},
) {
    Row(
        Modifier.fillMaxWidth()
            .clickable(role = Role.Button, onClick = onClick)
            .padding(start = Space.l, end = Space.s, top = Space.s, bottom = Space.s),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        ComicPoster(repository, content.reference, Modifier.size(56.dp, 84.dp))
        Spacer(Modifier.width(Space.m))
        Column(
            Modifier.weight(1f).alpha(if (read) 0.6f else 1f),
            verticalArrangement = Arrangement.spacedBy(Space.xs),
        ) {
            Text(
                headline,
                style = MaterialTheme.typography.titleSmall,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                supporting,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            if (progress != null) ReadingProgressIndicator(progress)
        }
        trailing()
    }
}

@Composable
fun IconAction(icon: Int, label: String, onClick: () -> Unit, enabled: Boolean = true) {
    IconButton(onClick = onClick, enabled = enabled) {
        Icon(painterResource(icon), contentDescription = label)
    }
}

@Composable
fun EmptyState(
    title: String,
    message: String,
    modifier: Modifier = Modifier.fillMaxSize(),
    action: String? = null,
    onAction: () -> Unit = {},
) {
    Column(
        modifier.padding(Space.xl),
        verticalArrangement = Arrangement.spacedBy(Space.m, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Mascot(72.dp)
        Text(title, style = MaterialTheme.typography.titleLarge, textAlign = TextAlign.Center)
        Text(
            message,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            textAlign = TextAlign.Center,
        )
        if (action != null) BrandButton(action, onAction)
    }
}

@Composable
fun ErrorState(message: String, retry: () -> Unit, modifier: Modifier = Modifier.fillMaxSize()) {
    Column(
        modifier.padding(Space.xl),
        verticalArrangement = Arrangement.spacedBy(Space.m, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text("That did not work", style = MaterialTheme.typography.titleLarge)
        Text(message, textAlign = TextAlign.Center)
        BrandButton("Try again", retry)
    }
}

/** A source that could not answer, beside whatever others returned. */
@Composable
fun Notice(message: String) {
    Surface(
        Modifier.fillMaxWidth().padding(horizontal = Space.l, vertical = Space.xs),
        color = MaterialTheme.colorScheme.errorContainer,
        contentColor = MaterialTheme.colorScheme.onErrorContainer,
        shape = MaterialTheme.shapes.small,
    ) {
        Text(message, Modifier.padding(Space.m), style = MaterialTheme.typography.bodySmall)
    }
}

/** Still placeholders while a list loads. */
@Composable
fun LoadingSkeleton(modifier: Modifier = Modifier.fillMaxSize()) {
    val color = MaterialTheme.colorScheme.surfaceVariant
    Column(
        modifier.padding(Space.l).semantics { contentDescription = "Loading" },
        verticalArrangement = Arrangement.spacedBy(Space.l),
    ) {
        repeat(3) {
            Row(horizontalArrangement = Arrangement.spacedBy(Space.m)) {
                repeat(3) {
                    Box(
                        Modifier.weight(1f).aspectRatio(2f / 3f)
                            .clip(MaterialTheme.shapes.medium).background(color),
                    )
                }
            }
        }
    }
}
