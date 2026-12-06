# Spam to Sats as an inscription

The **complete game** includes both languages, its original fonts, effects and all 45 narration files. The older package deliberately omitted those assets; it was a smaller, silent edition and did **not** preserve the complete experience.

Nothing has been inscribed. Packaging and local tests do not publish a transaction or spend bitcoin.

## Build the complete package without removing quality

From the repository root, with Rust's `wasm32-unknown-unknown` target, Python 3 and the `brotli` executable available:

```sh
python3 tools/inscribe_pack.py --complete
# out/inscription-complete/single-complete.html
# out/inscription-complete/single-complete.html.br
# out/inscription-complete/assets-manifest.json
# out/inscription-complete/REPORT.txt
```

`--complete` embeds the original WebAssembly module, five fonts, eight WAV files, 45 OGG recordings, font licences and narration metadata. It keeps both languages. Assets are base64-encoded inside HTML and the complete HTML is compressed with Brotli quality 11 and a 24-bit window. Base64 and Brotli are reversible: no sound is resampled, no recording or language is removed, and the game rules and graphics are unchanged.

The manifest records the original byte length and SHA-256 of every embedded resource. `--wasm path/to/hash_atlas.wasm` can reuse an existing browser module instead of compiling; the caller must supply the ordinary, bilingual web build. Without that option, Cargo builds the module and the tool respects `CARGO_TARGET_DIR`.

For a local preview, serve `single-complete.html` with a normal HTTP server. The `.br` file is the compressed representation; serving it as HTML also requires the `Content-Encoding: br` response header, or decompression first. A ZIP or tar archive is useful for distributing the game, but an explorer will not automatically unpack it into a playable website.

## Complete measurements, 6 December 2026

Measured against the distributed bilingual web module with SHA-256 `db8535c905f95cf090ffff40174c67516c1b7cf20c6252637bf24d5202c2ac4e`. The complete archive contains 65 files, totalling **14,227,163 bytes** before packaging, including 11,369,672 bytes of narration and its metadata. Rebuilds can differ; use the generated report for the current module.

| Lossless representation | Bytes |
|---|---:|
| Complete web archive, tar + Brotli 11/window 24 | **12,071,646** |
| Same tar, XZ 9 extreme | 12,213,136 |
| Same tar, Zstandard 22/window 27 | 12,214,053 |
| Same tar, Gzip 9 | 12,581,337 |
| Individual files in ZIP Deflate 9 | 12,587,340 |
| Complete playable HTML, before compression | 18,962,947 |
| Complete playable HTML, Brotli 11/window 24 | **12,424,996** |

Every archive was decompressed and compared with its original bytes. All 62 resources embedded in the complete HTML and its WebAssembly module were also checked byte-for-byte. Brotli was the smallest of these tested archive methods; this is not a claim of a mathematically optimal encoding. The complete HTML alone remains over three times a block's weight limit before transaction overhead, so it cannot be one inscription with these lossless representations.

The complete HTML was locally checked in Chrome in Spanish and English, including fonts, audio decoding/playback, saves and the donation screen. A local test under the explorer's restricted iframe policy correctly reported unavailable persistent storage. This did not involve a real ord server or an on-chain publication.

## Limits: one transaction and one block are different

Bitcoin Core's default standard-transaction limit is **400,000 weight units**, while the consensus block limit is **4,000,000 weight units**. Inscription content contributes witness bytes plus script, envelope and transaction overhead. The ord guide recommends about **390,000 weight units** as a safe inscription target; it is not a promise that any 390,000-byte file fits every transaction.

A reveal that exceeds standard relay policy might require a direct miner arrangement, but that does not remove the block-weight limit. If the compressed content alone exceeds four million bytes, it cannot fit in one Bitcoin transaction, even with a miner's help. Check the generated report instead of relying on historical package sizes.

Sources: [ord wallet guide](https://docs.ordinals.com/guides/wallet.html), [Bitcoin Core transaction policy](https://github.com/bitcoin/bitcoin/blob/master/src/policy/policy.h), [Bitcoin Core consensus limits](https://github.com/bitcoin/bitcoin/blob/master/src/consensus/consensus.h).

## Recursion can preserve the full assets across multiple inscriptions

A complete recursive release would store the module and assets in several inscriptions and use a small HTML entry point to read them through `/content/<id>`. Some individual recordings exceed the standard target and would also need splitting. This avoids requiring everything to fit in one transaction, but it does not remove the total data or its fees.

The complete single-file package does **not** generate or publish that recursive asset layout. Its local browser behaviour must also be distinguished from an explorer's sandbox: storage, opening source links, font/media content policy and downloading or importing saves can be restricted. A frozen on-chain version needs a real explorer/regtest test before publication; local packaging is not that validation.

## Existing reduced recursive package

The old path remains available for explicitly accepting the omissions:

```sh
python3 tools/inscribe_pack.py                 # bilingual, but without media/fonts
# optionally: --features only_es or --features only_en (also removes a language)
node web/test/run.js out/inscription/chunk-*.bin
```

It creates `chunk-N.bin`, `loader.html`, `single.html` and a size report under `out/inscription/`. The loader contains placeholders for inscription IDs; no publishing happens. `.bin` is used because ord recognises that content type. The chunks are measured with Brotli to target 380,000 compressed bytes per piece by default.

This path preserves game logic and subtitles, but **omits sound effects, narration and original fonts**. Its historical three-inscription totals must not be presented as the size of the complete game. Its `single.html` is likewise the reduced edition.

## Fees and permanence

Fee rates and transaction overhead must be measured at publication time; no current fee quote is included here. Use the actual assembled commit/reveal transactions and a dry run before committing funds. Recursion adds transactions and overhead as well as content.

A published version cannot be silently patched. Choose a stable release, test saves and long campaigns in the intended viewer, and retain the ordinary Android/web distribution for updates and accessible play. Inscribing an archive does not require issuing a Rune or adding a token to gameplay.
