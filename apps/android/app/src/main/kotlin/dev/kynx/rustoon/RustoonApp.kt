package dev.kynx.rustoon

import android.app.Application
import android.content.ComponentCallbacks2
import dev.kynx.rustoon.data.RustoonRepository
import dev.kynx.rustoon.ui.reader.trimDecodedImages

class RustoonApp : Application() {
    val repository by lazy {
        RustoonRepository(
            dataDir = filesDir.resolve("data").absolutePath,
            cacheDir = cacheDir.absolutePath,
        )
    }

    override fun onTrimMemory(level: Int) {
        super.onTrimMemory(level)
        // Decoded pages can always be read again from disk.
        if (level >= ComponentCallbacks2.TRIM_MEMORY_BACKGROUND) trimDecodedImages()
    }
}
