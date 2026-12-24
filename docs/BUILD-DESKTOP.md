# Building for desktop (Linux and Windows)

`desktop/` builds **Spam to Sats** as a standalone native desktop executable (`spam-to-sats` on Linux, `Spam-to-Sats.exe` on Windows) with no WebView, browser runtime or external asset folder.

All game assets from `android/assets/` (`core.wasm`, the five `.ttf` fonts, `.wav` sound effects, `.ogg` Opus room tones, `music.m4a`, and all 90 English and Spanish `.ogg` Opus film narrations) plus the window icon are embedded into the binary at compile time.

## Quick native build (current OS)

First make sure `android/assets/core.wasm` exists, then build `desktop/`:

```sh
rustup target add wasm32-unknown-unknown
(cd core && cargo build --release --target wasm32-unknown-unknown --features host_hash)
cp core/target/wasm32-unknown-unknown/release/atlas_core.wasm android/assets/core.wasm

cargo build --release --manifest-path desktop/Cargo.toml
```

- **Linux (`x86_64`):** requires only Rust and a basic C linker (`cc`/`gcc`). No X11, Wayland, GTK, WebKit, ALSA or PulseAudio `-dev` headers are required at compile time (`libX11`, `libwayland-client`, `libpulse-simple` and `libasound` are loaded dynamically at runtime if present). Output: `desktop/target/release/spam-to-sats`.
- **Windows (`x86_64`):** requires only Rust (MSVC or GNU toolchain). Uses built-in Win32 system DLLs (`user32`, `gdi32`, `winmm`, `comdlg32`, `shell32`) with no extra runtime installer. Output: `desktop/target/release/spam-to-sats.exe`.

## Building release packages (`Linux + Windows` from Linux)

`desktop/build.sh` compiles `core.wasm`, runs a headless smoke test (verifying WASM boot, WAV/Opus/M4A audio decoding and 1-column/2-column frame rendering), and creates ready-to-distribute archives in `out/desktop/`:

- `out/desktop/Spam-to-Sats-<version>-linux-x86_64.tar.gz`
- `out/desktop/Spam-to-Sats-<version>-windows-x86_64.zip`
- `out/desktop/SHA256SUMS-desktop.txt`

### Prerequisites on Linux for cross-compiling Windows

Install the Rust Windows GNU target:

```sh
rustup target add wasm32-unknown-unknown x86_64-pc-windows-gnu
```

And provide **either**:
1. **MinGW-w64** (`sudo apt install mingw-w64 zip`), **or**
2. **Portable Zig** (no root privileges required; also links the Linux binary against `glibc 2.28` for broad distro compatibility including older Debian/Ubuntu and Steam Deck):

```sh
# Option A: with mingw-w64 installed in PATH
bash desktop/build.sh

# Option B: with Zig (in PATH or via ATLAS_ZIG)
ATLAS_ZIG=/path/to/zig bash desktop/build.sh
```

You can also build a single target:

```sh
bash desktop/build.sh --linux
bash desktop/build.sh --windows
```

To build without the in-game Bitcoin donation screen (for stores that prohibit donation links):

```sh
ATLAS_FEATURES=no_donations bash desktop/build.sh
```

## Headless verification

```sh
./desktop/target/release/spam-to-sats --headless-test out/desktop-smoke
```

Boots the embedded `core.wasm`, decodes embedded `.wav`, `.ogg` (Opus) and `.m4a` (AAC) assets, simulates input and persistence, and renders PNG screenshots (`desktop-wide-1280x800.png`, `desktop-gameplay-1280x800.png` and `desktop-portrait-430x860.png`).

## Controls and saves

- **Mouse / touch:** click or tap controls; drag vertically or use the mouse wheel to scroll; drag horizontally to scrub films and chains.
- **Keyboard:** `F11` or `Alt+Enter` toggles full screen; `Escape` or `Backspace` goes back; `Tab` / `Shift+Tab` cycles controls and `Enter` / `Space` activates the highlighted control.
- **Save directory:**
  - Linux: `$XDG_DATA_HOME/spam-to-sats/` (defaults to `~/.local/share/spam-to-sats/`)
  - Windows: `%APPDATA%\SpamToSats\`
  - **Portable mode:** if a folder named `saves` exists next to the executable, `campaign.json` and `prefs.json` are stored there instead.
