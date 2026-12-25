package dev.kynx.rustoon

import android.app.Application
import android.content.ComponentCallbacks2
import android.net.ConnectivityManager
import dev.kynx.rustoon.data.AppPreferences
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.reader.trimDecodedImages

class RustoonApp : Application() {
    val preferences by lazy { AppPreferences(this) }

    val repository by lazy {
        RustoonRepository(
            dataDir = filesDir.resolve("data").absolutePath,
            cacheDir = cacheDir.absolutePath,
            downloadBlocker = ::downloadBlocker,
        )
    }

    private fun downloadBlocker(): String? {
        if (!preferences.values.value.wifiOnlyDownloads) return null
        val network = getSystemService(ConnectivityManager::class.java)
        return if (network.isActiveNetworkMetered) "Waiting for Wi-Fi (see Profile)" else null
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        // Decoded pages can always be read again from disk.
        if (level >= ComponentCallbacks2.TRIM_MEMORY_BACKGROUND) trimDecodedImages()
    }
}
