# Building for the web

The result is a folder of static files, `out/web/`, that any web server can serve. There is no backend, no framework and no bundler.

This is a build from the shared Rust source, not a conversion or emulation of the APK. The web build and complete campaign have been checked in Chrome. Other browser engines have not been verified here. For Linux, Windows and macOS players, this is the available desktop version; there is no native desktop app package.

## What you need

- Rust (stable) with the WebAssembly target: `rustup target add wasm32-unknown-unknown`.
- Bash and the usual shell tools used by `web/build.sh` (`cp`, `mkdir`, `rm`, `du`). The build has been verified on Linux. Windows developers can use a Linux environment such as WSL; a native Windows command script is not provided.
- Python 3 for the local server command below, or another HTTP server.

No `wasm-bindgen`, `wasm-pack` or bundler is needed. Node is only used by the optional test. Run the commands from the repository root. The script also supports Cargo's `CARGO_TARGET_DIR` override.

## Build

```sh
bash web/build.sh
python3 -m http.server -d out/web 8080      # then open http://localhost:8080
```

It must be served over http(s): browsers do not load WebAssembly from `file://`.

| File | Size | What |
|---|---|---|
| `hash_atlas.wasm` | about 1.8 MB (520 KB with brotli) | the whole game |
| `atlas.js` | 17 KB | painter, input, sound, storage |
| `index.html` | under 1 KB | a canvas and the options |
| `fonts/` | 0.6 MB | the five typefaces (optional) |
| `media/` | 0.1 MB | sound effects (optional) |
| `vo/` | 12.5 MB (Opus) | neural narration of the 45 films in Spanish and English (`vo/es/`, `vo/en/`, optional) |

Enable brotli or gzip for `.wasm` on your server. To publish on GitHub Pages, push the contents of `out/web/` to the branch Pages serves.

### Vercel

The public game is at [spam-to-sats.vercel.app](https://spam-to-sats.vercel.app). Vercel is connected to `SpamToSats/spam-to-sats`: pushes to `main` build and publish the normal game automatically. The GitHub app is limited to this repository.

Import the repository with the **Other** framework preset and the repository root as the root directory. The checked-in `vercel.json` runs `bash web/vercel-build.sh` and serves `out/web/`. The build script installs Rust 1.99.1 with the WebAssembly target if necessary, then builds the normal bilingual version with the original audio. No environment variables or backend are required.

## Options

`index.html` sets `window.ATLAS` before loading `atlas.js`:

```js
window.ATLAS = {
  wasm:  ['hash_atlas.wasm'],  // one URL, or several whose bytes are joined in order
  fonts: 'fonts/',             // omit to use the device's own fonts
  media: 'media/',             // omit for no sound effects
  vo:    'vo/',                // omit and the films run on subtitles alone
  lang:  'en'                  // force English; omit to follow browser language
};
```

Leaving out `fonts`, `media` and `vo` gives a build of two files plus the module, which can be used for inscription experiments.

## Experimental one-language builds

```sh
ATLAS_FEATURES=only_es bash web/build.sh     # Spanish only
ATLAS_FEATURES=only_en bash web/build.sh     # English only
```

These reduce the compiled language content, but some unused strings from the other language may remain. They are research builds for inscription size measurements, not the public web or APK release.

## Saves

The campaign is kept in `localStorage` under `hashatlas:campaign.json`. Settings → Export downloads it as a file; Import reads one back. If the browser refuses writes (for example, when storage is full or inside a sandboxed frame), a visible warning offers export as text. Imports are rejected without replacing the current campaign until storage works again. Export the session before closing a page that cannot save.

The shared Settings menu includes Auto, Portrait and Landscape. Wide screens use two columns; selecting Portrait keeps the single-column layout. Browser orientation locks require browser support and may request fullscreen. If locking is unavailable, turn the device manually. Ambient room tone, vibration and keeping the screen awake are native-host controls.

## How it works

`src/web.rs` exports about fifteen plain functions (`ha_boot`, `ha_frame`, `ha_down`, `ha_drag`, …). Text and frames come back in one shared buffer: each call returns a length and `ha_out()` returns the address. The only import the module needs is `env.ha_store(name, data)`, called whenever the game writes a save; it returns 1 after successful persistence and 0 on failure. Deploy the generated JavaScript and WASM together. `web/atlas.js` is the whole host: read it top to bottom, it is short. `window.ATLAS.ready` resolves to true when startup finishes, or false when it fails.

## Test

```sh
node web/test/run.js out/web/hash_atlas.wasm
```

boots the module under Node with a stand-in canvas, plays the first minute, checks that every display list is read to its last byte and that a second boot resumes the saved campaign. It also checks delayed startup, failed-save rollback, recovery, all navigation pages, every mail/checkpoint answer, saved orientation, high-DPI coordinates and resizing during a gesture. It checks the logic, not the pixels: look at the real thing in a browser before publishing.
