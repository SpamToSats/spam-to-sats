# Building for the web

The result is a folder of static files, `out/web/`, that any web server can serve. There is no backend, no framework and no bundler.

## What you need

- Rust (stable) with the WebAssembly target: `rustup target add wasm32-unknown-unknown`

That is all. No `wasm-bindgen`, no `wasm-pack`, no Node (Node is only used by the optional test).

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
| `media/` | 0.4 MB | sound effects (optional) |
| `vo/` | 11 MB | narration of the films (optional) |

Enable brotli or gzip for `.wasm` on your server. To publish on GitHub Pages, push the contents of `out/web/` to the branch Pages serves.

## Options

`index.html` sets `window.ATLAS` before loading `atlas.js`:

```js
window.ATLAS = {
  wasm:  ['hash_atlas.wasm'],  // one URL, or several whose bytes are joined in order
  fonts: 'fonts/',             // omit to use the device's own fonts
  media: 'media/',             // omit for no sound effects
  vo:    'vo/',                // omit and the films run on subtitles alone
  lang:  'es'                  // omit to follow the browser's language
};
```

Leaving out `fonts`, `media` and `vo` gives a build of two files plus the module, which is what the inscription uses.

## One-language builds

```sh
ATLAS_FEATURES=only_es bash web/build.sh     # Spanish only
ATLAS_FEATURES=only_en bash web/build.sh     # English only
```

The other language's text is compiled out: about 60 KB less after compression.

## Saves

The campaign is kept in `localStorage` under `hashatlas:campaign.json`. Settings → Export downloads it as a file; Import reads one back. Where the page has no storage (inside a sandboxed frame), the save is offered as text to copy and paste instead.

## How it works

`src/web.rs` exports about fifteen plain functions (`ha_boot`, `ha_frame`, `ha_down`, `ha_drag`, …). Text and frames come back in one shared buffer: each call returns a length and `ha_out()` returns the address. The only import the module needs is `env.ha_store(name, data)`, called whenever the game writes a save. `web/atlas.js` is the whole host: read it top to bottom, it is short.

## Test

```sh
node web/test/run.js out/web/hash_atlas.wasm
```

boots the module under Node with a stand-in canvas, plays the first minute, checks that every display list is read to its last byte and that a second boot resumes the saved campaign. It checks the logic, not the pixels: look at the real thing in a browser before publishing.
