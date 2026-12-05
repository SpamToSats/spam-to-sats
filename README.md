# Hash Atlas

**An idle game that teaches Bitcoin mining by walking through its history, from Hashcash in 1997 to today.**

You start by stamping emails by hand, chain the stamps into blocks, break the chain by making your computer too fast, choose the ten-minute interval, and then mine the real timeline: the 2010 overflow bug, the first pools, Satoshi leaving, FPGAs and ASICs, four halvings, the 2013 fork, the block size war, Taproot, inscriptions and runes, and the end of 2026.

- **Free, no ads, no network, no wallet.** It never asks for keys and never touches real funds. Everything runs on your device.
- **Real rules.** Every tap is a real hash. Blocks arrive as a Poisson process against a real difficulty that retargets every 2,016 blocks. Rewards mature after 100 blocks. Halvings come every 210,000.
- **Real history.** Milestones sit on real blocks with their real figures; quotes link to the original post, email or tweet; every chapter lists its sources.
- **21 chapters, 45 short films, an encyclopedia of 62 concepts** with real code (Bitcoin v0.1.5 to Bitcoin Core 30, BOLT 3, BIPs) **and 15 annotated source-code entries**, questions, achievements, and a 51% attack lab.
- **Spanish and English.**

> Español: [README.es.md](README.es.md)

## Get it

| Platform | How |
|---|---|
| Android (arm64, Android 8+) | Build the APK: [docs/BUILD-ANDROID.md](docs/BUILD-ANDROID.md) |
| Web (any modern browser) | Build a folder of static files: [docs/BUILD-WEB.md](docs/BUILD-WEB.md) |
| iOS | Wrap the web build in a web view: [docs/BUILD-IOS.md](docs/BUILD-IOS.md) |
| On Bitcoin itself | The whole game fits in three inscriptions: [docs/INSCRIPTION.md](docs/INSCRIPTION.md) |

## How it is built

One Rust library holds the entire game and produces a binary display list for every frame. Each platform only paints that list and passes touches in.

| Layer | Where | What it does |
|---|---|---|
| Simulation core | `core/` | Real SHA-1 / SHA-256, the Poisson block process, retargets, halvings, stale blocks. Its whole state is a byte array. On Android and desktop it runs as WebAssembly inside an interpreter (`wasmi`); in a browser it is linked in directly. |
| Game and interface | `src/` | Chapters, rules, economy, saves (`game.rs`, `data.rs`), screens (`ui*.rs`), films (`cinema.rs`), encyclopedia (`code.rs`, `code_src.rs`), the 51% lab (`attack.rs`). `draw.rs` documents the display list. |
| Android | `android/` | A single `Activity`: JNI (`Native.java`), the display-list decoder (`DrawList.java`) and a Canvas painter with touch, sound and narration (`MainActivity.java`). No Gradle, no dependencies. |
| Web | `web/` | `atlas.js` paints the same display list on a `<canvas>`; `src/web.rs` is the module's entry points. No framework, no bundler. |
| Tests | `tests/`, `qa/desktop/`, `web/test/` | Over a hundred game tests, a JNI smoke test on a desktop JVM, PNG previews of every screen, and a Node harness for the web build. |

More in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Tests

```sh
cargo test --release -- --test-threads=1   # the game
bash qa/desktop/run.sh es                  # JNI smoke test + previews in out/previews
bash web/build.sh && node web/test/run.js out/web/hash_atlas.wasm
```

## Donations

Hash Atlas is free and will stay free. If it taught you something and you want to say thanks:

```
BTC: (address pending)
```

## Credits and licences

- Fonts: Chakra Petch, IBM Plex Mono and VT323, under the SIL Open Font License (see `android/assets/fonts/`).
- Narration: generated with [Piper](https://github.com/rhasspy/piper) (`tools/narrate.py`).
- Historical figures come from the sources listed in each chapter's Sources page; block data from mempool.space.
- Code licence: not chosen yet. Until the author adds a `LICENSE` file, all rights are reserved.

This is a simulation for learning. Nothing in it is financial advice, and nothing in it mines, holds or moves real bitcoin.
