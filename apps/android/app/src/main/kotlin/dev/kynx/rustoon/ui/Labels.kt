package dev.kynx.rustoon.ui

import dev.kynx.rustoon.core.ContentType
import dev.kynx.rustoon.core.PublicationStatus
import dev.kynx.rustoon.core.ReadingStatus

fun ContentType.label() = when (this) {
    ContentType.MANGA -> "Manga"
    ContentType.MANHWA -> "Manhwa"
    ContentType.MANHUA -> "Manhua"
    ContentType.WEBTOON -> "Webtoon"
    ContentType.WEBCOMIC -> "Webcomic"
    ContentType.COMIC_STRIP -> "Comic strip"
}

fun PublicationStatus.label() = when (this) {
    PublicationStatus.ONGOING -> "Ongoing"
    PublicationStatus.COMPLETED -> "Completed"
    PublicationStatus.HIATUS -> "On hiatus"
}

fun ReadingStatus.label() = when (this) {
    ReadingStatus.READING -> "Reading"
    ReadingStatus.COMPLETED -> "Completed"
    ReadingStatus.PLAN_TO_READ -> "Plan to read"
    ReadingStatus.ON_HOLD -> "On hold"
    ReadingStatus.DROPPED -> "Dropped"
}
