package dev.kynx.rustoon.data

import dev.kynx.rustoon.core.ApiException

/** A sentence for the user. The generated exception messages are meant for logs. */
fun Throwable.userMessage(): String = when (this) {
    is ApiException.NotFound -> "Not found"
    is ApiException.Network -> "Network problem: $reason"
    is ApiException.ProviderUnavailable -> "Source unavailable: $reason"
    is ApiException.NotPermitted -> "Not allowed: $reason"
    is ApiException.Storage -> "Storage problem: $reason"
    is ApiException.InvalidInput -> "Invalid request: $reason"
    else -> message?.takeIf { it.isNotBlank() } ?: "Something went wrong"
}
