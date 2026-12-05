# Building for Android

The result is a signed APK for arm64 devices running Android 8.0 (API 26) or later: `out/Hash-Atlas-<version>.apk`.

There is no Gradle project. `build.sh` calls the tools directly: `cargo`, `javac`, `d8`, `aapt`, `zipalign`, `apksigner`. It was written to run on an **arm64 Linux host** (it is developed on a phone, in Ubuntu under Termux/proot), where Google's x86-64 SDK binaries do not run; it works the same on an x86-64 Linux or macOS machine once the paths point at a normal SDK.

## What you need

| Tool | Notes |
|---|---|
| Rust (stable) | with targets `aarch64-linux-android` and `wasm32-unknown-unknown`: `rustup target add aarch64-linux-android wasm32-unknown-unknown` |
| Android NDK r27c or newer | only its sysroot and clang runtime are used; the linker is your system `clang` + `lld` |
| JDK 17 or newer | `javac`, `java`, `keytool` |
| Android build-tools 35 | `lib/d8.jar` and `lib/apksigner.jar` (pure Java, they run anywhere) |
| `android.jar` | API 35 for `javac`; any older one (API 30 works) for `aapt` v1 |
| `aapt` (v1), `zipalign`, `zip` | from your distribution (`apt install aapt zipalign zip`) or from build-tools |

## Paths

`build.sh` reads these variables (defaults in brackets):

| Variable | Meaning |
|---|---|
| `ATLAS_SDK` | folder holding the pieces below [`~/android`] |
| `ATLAS_NDK` | NDK toolchain root [`$ATLAS_SDK/android-ndk-r27c/toolchains/llvm/prebuilt/linux-x86_64`] |
| `ATLAS_JAR_JAVAC` | `android.jar` to compile against [`$ATLAS_SDK/android-35/android.jar`] |
| `ATLAS_JAR_AAPT` | `android.jar` for `aapt` [`$ATLAS_SDK/android-11/android.jar`] |
| `ATLAS_D8`, `ATLAS_APKSIGNER` | the two jars [`$ATLAS_SDK/android-15/lib/…`] |
| `ATLAS_KEYDIR` | where the signing key lives [`../hash-atlas-2-keys`, outside the repository] |
| `ATLAS_SKIP_TESTS=1` | skip the test stage |

With a standard SDK installed by Android Studio, for example:

```sh
export ATLAS_NDK="$ANDROID_HOME/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64"
export ATLAS_JAR_JAVAC="$ANDROID_HOME/platforms/android-35/android.jar"
export ATLAS_JAR_AAPT="$ANDROID_HOME/platforms/android-30/android.jar"
export ATLAS_D8="$ANDROID_HOME/build-tools/35.0.0/lib/d8.jar"
export ATLAS_APKSIGNER="$ANDROID_HOME/build-tools/35.0.0/lib/apksigner.jar"
./build.sh
```

## What the script does

1. Builds the simulation core to WebAssembly and copies it to `android/assets/core.wasm`.
2. Runs every test, then a JNI smoke test on a desktop JVM with the same `Native` and `DrawList` classes the app uses.
3. Builds `libhash_atlas.so` for `aarch64-linux-android` (16 KB page size).
4. Compiles the Java sources and converts them to DEX with `d8`.
5. Packages resources and assets with `aapt`, adds the DEX and the library, and aligns the archive.
6. Signs with `apksigner`. The first run creates a key in `ATLAS_KEYDIR`; **keep that folder**: an update must be signed with the same key or Android will refuse to install it over the old one.

The version is read from `android:versionName` in `android/AndroidManifest.xml`. Raise `android:versionCode` with every release.

## Narration

The `.ogg` files in `android/assets/vo/` are in the repository. To regenerate one after changing a film's text:

```sh
python3 tools/narrate.py --only <film id>     # needs Piper and a voice model, see the script's header
```

## Installing

```sh
adb install -r out/Hash-Atlas-1.0.0.apk
```

or copy the file to the phone and open it (allow installing from that source).
