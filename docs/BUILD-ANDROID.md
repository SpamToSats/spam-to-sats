# Building for Android

The result is a signed APK for arm64 devices running Android 8.0 (API 26) or later: `out/Spam-to-Sats-<version>.apk`.

There is no Gradle project. `build.sh` calls the tools directly: `cargo`, `javac`, `d8`, `aapt`, `zipalign`, `apksigner`. The complete build, JNI smoke test and APK signature verification have been run on **x86-64 Linux**. The script also accommodates an arm64 Linux host with matching native tools, such as Ubuntu under Termux/proot. The resulting APK has not been tested on a physical phone during this verification.

The script is Linux-oriented: it refers to Linux NDK runtime directories and `.so` files. Native macOS and Windows builds are not verified and need script changes or a Linux environment. See [the Spanish platform guide](BUILD.es.md) for an overview.

## What you need

| Tool | Notes |
|---|---|
| Rust (stable) | with targets `aarch64-linux-android` and `wasm32-unknown-unknown`: `rustup target add aarch64-linux-android wasm32-unknown-unknown` |
| Android NDK r27c | its sysroot and clang runtime are used; provide `clang` and `ld.lld` on `PATH` (the NDK binaries work on x86-64 Linux) |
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

Run from the repository root. With SDK platforms 35 and 30, build-tools 35.0.0 and NDK 27.2.12479018 installed, set `ATLAS_SDK` to that SDK's directory:

```sh
rustup target add aarch64-linux-android wasm32-unknown-unknown
export ATLAS_SDK="/path/to/Android/Sdk"
export ATLAS_NDK="$ATLAS_SDK/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64"
export ATLAS_JAR_JAVAC="$ATLAS_SDK/platforms/android-35/android.jar"
export ATLAS_JAR_AAPT="$ATLAS_SDK/platforms/android-30/android.jar"
export ATLAS_D8="$ATLAS_SDK/build-tools/35.0.0/lib/d8.jar"
export ATLAS_APKSIGNER="$ATLAS_SDK/build-tools/35.0.0/lib/apksigner.jar"
export PATH="$ATLAS_NDK/bin:$ATLAS_SDK/build-tools/35.0.0:$PATH"
export ATLAS_KEYDIR="/private/path/outside-the-repository"
bash build.sh
```

`java`, `javac` and `keytool` must be from JDK 17 or newer; `zip` must also be on `PATH`. Keep Cargo's default target directories for these scripts: they copy files from `target/` and `core/target/`.

For an update, `ATLAS_KEYDIR` must contain the existing `hash-atlas-2.jks` (alias `atlas2`) and its `password` file. If that key is missing, the script generates a **new identity**, which cannot update an installation signed by the original key. Keep both files outside Git. No signing keys or passwords are distributed in this repository.

## What the script does

1. Builds the simulation core to WebAssembly and copies it to `android/assets/core.wasm`.
2. Runs every test, then a JNI smoke test on a desktop JVM with the same `Native` and `DrawList` classes the app uses.
3. Builds `libhash_atlas.so` for `aarch64-linux-android` (16 KB page size).
4. Compiles the Java sources and converts them to DEX with `d8`.
5. Packages resources and assets with `aapt`, adds the DEX and the library, and aligns the archive.
6. Signs with `apksigner`. The first run creates a key in `ATLAS_KEYDIR`; **keep that folder**: an update must be signed with the same key or Android will refuse to install it over the old one.

The build stops on a Java compiler error before DEX packaging. The separate regression check is `python3 qa/test_java_build.py`.

The version is read from `android:versionName` in `android/AndroidManifest.xml`. Raise `android:versionCode` with every release.

## Narration

The `.ogg` files in `android/assets/vo/<lang>/` (`es/` and `en/`) are encoded in Opus mono voice (20 kbps) and generated offline with [Qwen3-TTS](https://github.com/QwenLM/Qwen3-TTS) under the Apache License 2.0 (see `android/assets/vo/LICENSE-QWEN3-TTS.txt`). `tools/narrate.py` designs synthetic documentary narrator references via `Qwen3-TTS-12Hz-1.7B-VoiceDesign`, synthesizes each film line with `Qwen3-TTS-12Hz-0.6B-Base`, verifies intelligibility with `openai/whisper-base`, mixes the ambient pad with `ffmpeg`, and writes `cues.json`. An offline `--engine piper` fallback is also available.

To set up the isolated Python 3.12 environment and regenerate one or both languages:

```sh
uv venv --python 3.12 ~/.cache/atlas-tts/venv
uv pip install --python ~/.cache/atlas-tts/venv/bin/python qwen-tts soundfile transformers
~/.cache/atlas-tts/venv/bin/python tools/narrate.py --engine qwen --lang all --codec opus --skip-existing
~/.cache/atlas-tts/venv/bin/python tools/narrate.py --engine qwen --lang es --only <film id>
```

After generating, run `python3 tools/vo_gain.py`. It lowers every film by 1 dB through the Opus header, without encoding again, so the peaks the encoder adds do not clip.

The background music, `android/assets/media/music.m4a` (AAC, 96 kbps, one loop of 2 min 40 s), was generated by the author with Google's music model in the Gemini app. The game plays it quietly outside films; Settings → Background music turns it off.

## Installing

```sh
adb install -r out/Spam-to-Sats-1.0.13.apk
```

or copy the file to the phone and open it (allow installing from that source).
