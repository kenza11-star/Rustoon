package dev.kynx.rustoon

import android.app.Application
import dev.kynx.rustoon.data.RustoonRepository

class RustoonApp : Application() {
    val repository by lazy {
        RustoonRepository(
            dataDir = filesDir.resolve("data").absolutePath,
            cacheDir = cacheDir.absolutePath,
        )
    }
}
