# Android app

Kotlin + Jetpack Compose, calling the Rust core through UniFFI.

## Build

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk --locked
export ANDROID_NDK_HOME=/path/to/ndk
bash tools/build-android.sh            # from the repository root
cd apps/android && gradle assembleDebug
```

Gradle 9.6 or newer and JDK 17 or newer are required. No Gradle wrapper is
committed yet; run `gradle wrapper` once if you want one.

`src/main/jniLibs/` and `src/main/java/` are generated and ignored by git.
