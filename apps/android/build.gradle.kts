// AGP 9 ships built-in Kotlin, so only the Compose compiler plugin is declared here.
plugins {
    id("com.android.application") version "9.5.1" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.20" apply false
}
