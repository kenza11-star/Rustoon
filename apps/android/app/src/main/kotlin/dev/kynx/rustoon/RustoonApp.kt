package dev.kynx.rustoon

import android.app.Application
import dev.kynx.rustoon.data.RustoonRepository

class RustoonApp : Application() {
    val repository by lazy { RustoonRepository(filesDir.resolve("data").absolutePath) }
}
