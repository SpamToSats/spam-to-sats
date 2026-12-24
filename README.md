# Spam to Sats

**A playable history of Bitcoin, from anti-spam email stamps to proof of work, mining and consensus.**

![Spam to Sats — From Hashcash to Bitcoin: the history of mining, played](docs/screenshots/banner.png)

An incremental game with a technical campaign: learn why the protocol works by using its rules, from Hashcash in 1997 to the end of 2026.

<p align="center">
  <img src="docs/screenshots/hashcash-mailroom.png" alt="Hashcash email stamping gameplay" width="240" />
  <img src="docs/screenshots/mining-blocks.png" alt="Mining blocks with live SHA-256d target visualization" width="240" />
  <img src="docs/screenshots/network-telemetry.png" alt="Network difficulty, hashrate and node telemetry" width="240" />
</p>

You start by stamping emails by hand, chain the stamps into blocks, break the chain by making your computer too fast, choose the ten-minute interval, and then mine the real timeline: the 2010 overflow bug, the first pools, Satoshi leaving, FPGAs and ASICs, four halvings, the 2013 fork, the block size war, Taproot, inscriptions and runes, and the end of 2026.

- **Free, no ads, no network, no wallet.** It never asks for keys and never touches real funds. Everything runs on your device.
- **Proof of work at game scale.** Automatic mining checks real SHA-256d hashes against an easy target. The simulated hashrate and difficulty control the pace of attempts, preserving variable block times without turning your device into a Bitcoin miner. Difficulty retargets every 2,016 blocks, rewards mature after 100, and halvings come every 210,000. [Model and shortcuts](docs/MINING-MODEL.md).
- **Real history.** Milestones sit on real blocks with their real figures; quotes link to the original post, email or tweet; every chapter lists its sources.
- **21 chapters, 45 short films, an encyclopedia of 62 concepts** with real code (Bitcoin v0.1.5 to Bitcoin Core 30, BOLT 3, BIPs) **and 15 annotated source-code entries**, questions, achievements, and a 51% attack lab.
- **Choose your mining strategy.** Set the hashrate diverted to the BCH attack lab. Collect special sats from solo blocks, wait for their 100-block maturity, then keep them in your collection or sell each category manually.
- **English and Spanish.** Narration, subtitles and the interface follow the selected language.

> Español: [README.es.md](README.es.md)

## Get it

| Platform | How |
|---|---|
| Windows & Linux (`x86_64`, standalone) | [Download Windows `.zip` or Linux `.tar.gz`](https://github.com/SpamToSats/spam-to-sats/releases/latest) · [Build it yourself](docs/BUILD-DESKTOP.md) |
| Android (arm64, Android 8+) | [Download the signed APK](https://github.com/SpamToSats/spam-to-sats/releases/latest) · [Build it yourself](docs/BUILD-ANDROID.md) |
| Web / Linux, Windows and macOS browsers | [Play in your browser](https://spamtosats.com) · [Build static files](docs/BUILD-WEB.md). Tested in Chrome. |
| Nostr (Genesis edition) | [Play the decentralized Genesis edition](https://npub10504el4egfeeyrjy9aym8tu4g8tzf0ycp3ztyjlae5u8e4krtyts9v2u9j.nsite.lol/): version 1.0.11 frozen as an nsite, served from Blossom servers through a signed Nostr note, with no domain or hosting company. It is not updated with new releases. |
| iOS | Experimental web-view wrapper without donations; prepare its resources with `bash ios/build.sh`. No Xcode project or verified iOS build yet: [docs/BUILD-IOS.md](docs/BUILD-IOS.md) |

For all commands, prerequisites and the status of each platform in Spanish, see [docs/BUILD.es.md](docs/BUILD.es.md). `desktop/` builds the standalone Linux and Windows executables; `qa/desktop/` is a JVM JNI test and screenshot harness.

Public releases use the full campaign, the original narration and both interface languages. Ultra-compressed, English-only inscription builds and Opus comparisons are experiments, not release downloads. Nothing has been inscribed.

## How it is built

One Rust library holds the entire game and produces a binary display list for every frame. Each platform only paints that list and passes touches in. Phones use one column; wide screens arrange the same panels in two columns. Settings → Orientation selects Auto, Portrait or Landscape. Android and the iOS wrapper request native rotation; browsers may require turning the device manually.

| Layer | Where | What it does |
|---|---|---|
| Simulation core | `core/` | Real SHA-1 / SHA-256d, reduced-target mining trials, retargets, halvings, stale blocks. Its whole state is a byte array. On Android and desktop it runs as WebAssembly inside an interpreter (`wasmi`); in a browser it is linked in directly. |
| Game and interface | `src/` | Chapters, rules, economy, saves (`game.rs`, `data.rs`), screens (`ui*.rs`), films (`cinema.rs`), encyclopedia (`code.rs`, `code_src.rs`), the 51% lab (`attack.rs`). `draw.rs` documents the display list. |
| Android | `android/` | A single `Activity`: JNI (`Native.java`), the display-list decoder (`DrawList.java`) and a Canvas painter with touch, sound and narration (`MainActivity.java`). No Gradle, no dependencies. |
| Web | `web/` | `atlas.js` paints the same display list on a `<canvas>`; `src/web.rs` is the module's entry points. No framework, no bundler. |
| Desktop | `desktop/` | Standalone native Rust binary for Linux and Windows (`winit` + `softbuffer` + `tiny-skia` + `ab_glyph` + pure-Rust WAV/Opus/AAC mixer) with all assets embedded. No WebView. |
| Tests | `tests/`, `qa/desktop/`, `web/test/` | Over a hundred game tests, a JNI smoke test on a desktop JVM, PNG previews of every screen, and a Node harness for the web build. |

More in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Tests

```sh
cargo test --release -- --test-threads=1   # the game
python3 qa/test_java_build.py             # Java errors stop the APK build
bash qa/desktop/run.sh es                  # JNI smoke test + previews in out/previews
bash web/build.sh && node web/test/run.js out/web/hash_atlas.wasm
```

## Donations

Spam to Sats is free and will stay free. If it taught you something and you want to say thanks, this is the author's Bitcoin donation address:

```
bc1q5gtv4zkzrd9t3hk5nnfx6v773km4a3v56s8dhv
```

![Bitcoin donation QR](docs/donation-qr.png)

The same address and QR are available in the web game under **More → Donate**. The Android and iOS app builds exclude donations (Rust feature `no_donations`), because the app stores do not allow them; their **More** menu links to this repository and to the web game instead. The game does not hold funds or send payments; the wallet handles the donation.

To change the donation destination, edit `DONATION_BTC` in `src/data.rs`, update the address in both README files, then regenerate and check the QR:

```sh
python3 -m pip install 'qrcode[pil]'  # only for the QR maintenance tool
python3 tools/donation_qr.py
python3 tools/donation_qr.py --check
```

Commit both generated files, `src/donation_qr.rs` and `docs/donation-qr.png`, together with the address change. Normal game builds use those checked-in assets and do not need the Python QR packages. The QR encodes `bitcoin:<address>` without an amount, using the [BIP 321 URI format](https://bips.dev/321/).

## Credits and licences

- Fonts: Chakra Petch, IBM Plex Mono and VT323, under the SIL Open Font License (see `android/assets/fonts/`).
- Narration: Spanish and English tracks generated offline with [Qwen3-TTS](https://github.com/QwenLM/Qwen3-TTS) under the Apache License 2.0 (see `android/assets/vo/LICENSE-QWEN3-TTS.txt` and `tools/narrate.py`; `tools/narrate.py` also supports [Piper](https://github.com/rhasspy/piper)).
- Historical figures come from the sources listed in each chapter's Sources page; block data from mempool.space.
- Project code: [MIT licence](LICENSE). Third-party code, fonts and other assets retain their respective licences and notices.

This is a simulation for learning. Nothing in it is financial advice, and nothing in it mines, holds or moves real bitcoin.
