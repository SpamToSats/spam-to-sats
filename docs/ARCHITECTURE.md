# Architecture

## One library, a display list, thin hosts

The whole game is the Rust crate at the root. It never draws: every frame it returns a **display list**, a compact binary sequence of twelve operations (rounded rectangle, stroke, line, ring, dot, arc, vertical gradient, text, push transform, pop, polygon, clip). `src/draw.rs` builds it and documents the format; logical coordinates are 390 units wide and as tall as the screen allows.

A host has four jobs:

1. Call `frame(height, now, narration_position)` and paint the list.
2. Pass touches in: `down(x, y)` for a tap, `drag(dy)` for a vertical scroll, `scrub(dx, done)` for a sideways slide.
3. Do what the returned event strings ask: play a sound (`tap`, `reward`, `buy`, `click`, `deny`, `era`), control the narration (`vo:play:<film>`, `vo:pause`, `vo:seek:…`), open a link (`url:…`), copy text (`copy:…`), export or import the save.
4. Give the game somewhere to keep two JSON documents: the campaign and the preferences (`src/store.rs`).

The game never reads the clock: the host passes `now` in milliseconds. That is what makes it testable and identical everywhere.

| Host | Entry points | Painter |
|---|---|---|
| Android | JNI functions in `src/lib.rs` (`mod android`) ↔ `Native.java` | `MainActivity.GameView` on an Android `Canvas` |
| Desktop (Linux & Windows) | Rust crate in `desktop/src/main.rs` (`winit` + `softbuffer`) | `desktop/src/painter.rs` (`tiny-skia` + `ab_glyph`) |
| Desktop QA | the same JNI library loaded in a JVM | `qa/desktop/.../AwtPainter.java` (Java2D → PNG) |
| Web | `src/web.rs` (`ha_*` exports, no bindings generator) | `web/atlas.js` on a 2D canvas |

## The simulation core

`core/` is a separate crate with no dependencies. It implements SHA-1, SHA-256, reduced-target SHA-256d trials ([mining model](MINING-MODEL.md)), retargeting, the subsidy schedule, stale blocks and a small event ring. Its entire state is a fixed-size byte array with a checksum, which is what gets saved.

- **Android / desktop:** the core is compiled to `android/assets/core.wasm` and run with the `wasmi` interpreter (`src/sim.rs`, `mod host` for native targets). The game cannot reach into it except through its exported functions. The `host_hash` core build imports a bounds-checked SHA-256 callback using the same Rust implementation compiled natively; it avoids interpreting every compression round. Block scheduling and acceptance stay inside the core.
- **Web:** the game is already WebAssembly, so the same crate is linked as a normal dependency and called directly (`mod host` for `wasm32`). Running an interpreter inside WebAssembly would only add weight.

`src/forknet.rs` is a second, small simulator: a handful of nodes passing blocks to each other with a delay, each choosing the longest chain it has seen. It runs the fast-machine workshop, the two chain-repair chapters and the 51% attack lab, so that those outcomes come from nodes following the rule and not from a formula.

## Where things live

| File | Contents |
|---|---|
| `src/data.rs` | Chapters, goals, hardware, research, achievements, checkpoint questions, glossary, milestones, sources |
| `src/game.rs`, `src/ops.rs` | Rules, economy, pools, saves, time away |
| `src/ui.rs`, `src/ui_*.rs` | Screens and popups; `ui.rs` routes presses by the id of what was touched |
| `src/cinema.rs` | The films: one line of narration + subtitle + animated scene per beat |
| `src/code.rs`, `src/code_src.rs` | Encyclopedia: concepts with interactive benches, and annotated source code |
| `src/attack.rs` | The 51% attack lab |
| `src/sats.rs` | Rare satoshis in your own coinbases |
| `src/voices.rs` | Quotes that appear when the chain reaches their date |
| `src/perks.rs` | One small permanent advantage per achievement |
| `tools/narrate.py` | Generates the narration (`android/assets/vo/*.ogg`) and its cue file with Piper |
| `tools/inscribe_pack.py` | Splits the web module into inscription-sized pieces |
| `examples/preview.rs` | Dumps dozens of screens for the PNG previews |
| `examples/pacing.rs` | Plays the whole campaign with a bot to measure how long it takes |
| `examples/films.rs` | Dumps every film frame by frame, to render videos |

## Text and languages

All text is in the source, in Spanish and English side by side (`l!("…", "…")`, or `if en { … } else { … }`). The Cargo features `only_es` and `only_en` compile one language out, which matters when every byte counts (see [INSCRIPTION.md](INSCRIPTION.md)).

## Saves

`Save` (in `game.rs`) is one JSON document. Compatible updates migrate new fields while preserving progress and balances. Invalid or incompatible saves are set aside under another name, never overwritten. Tables that change size are clamped on load.
