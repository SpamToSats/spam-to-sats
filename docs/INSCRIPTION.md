# The whole game on Bitcoin

Can Hash Atlas be stored as a Bitcoin inscription and played from an explorer? **Yes: in three inscriptions**, each inside a standard transaction, about **523 KB** in all (465 KB in one language). This page says what was measured, what was only read in the documentation, and what has **not** been done: nothing has been inscribed yet.

## The constraint

- An inscription lives in the witness of one transaction. Bitcoin Core relays transactions of up to 400,000 weight units, and a byte of inscription content weighs one unit, so about **390,000 bytes** fit in one standard inscription (ord's own guidance: "390,000 weight units should be safe").
- Anything larger, up to a whole block (about 3.9 MB), has to be handed to a miner directly.
- `ord` stores content compressed with brotli (quality 11, 16 MB window) when asked with `--compress`, and explorers serve it with `Content-Encoding: br`, so what counts is the size **after** brotli.

## What the game weighs

Measured with `tools/inscribe_pack.py` on version 1.0.0 (run it to get the current figures):

| | Raw | After brotli |
|---|---|---|
| The game as one WebAssembly module, both languages | 1.80 MB | 519 KB |
| Same, Spanish only (`--features only_es`) | 1.62 MB | 459 KB |
| The page: HTML + painter, input and loader in JavaScript | 13 KB | 4.4 KB |

So the module alone is over the limit of one standard transaction, in either variant. Sounds (0.4 MB), fonts (0.6 MB) and narration (11 MB) are left out: the inscription uses the device's fonts, is silent, and its films run on subtitles.

## How it was made to fit

1. **A browser build with no baggage** ([BUILD-WEB.md](BUILD-WEB.md)). No bindings generator, no JavaScript framework: the module exports plain functions and the page is one small script.
2. **No interpreter inside the module.** On Android the simulation core runs as WebAssembly inside `wasmi`. In the browser the same core is linked in directly; shipping an interpreter (and the WebAssembly text parser it pulls in) would have roughly doubled the size.
3. **Built for size**: `opt-level = "z"`, fat LTO, one codegen unit, `panic = "abort"`, symbols stripped (the `web` profile in `Cargo.toml`). `wasm-opt -Oz` was tried: it makes the raw file 10% smaller and the brotli output 2% **larger**, so it is not used.
4. **One language compiled out** (optional): `only_es` / `only_en` turn the language test into a constant, and the other language's text disappears from the binary. That saves 60 KB after compression.
5. **Split in two.** The module is cut into two halves, each compressed on its own by `ord` (227 KB and 292 KB), and a 4 KB loader page fetches both by inscription id, joins them and starts the game. This is ordinary recursion: an inscription may read `/content/<id>` of any other.

The alternative, one file with the module embedded as base64, comes to 688 KB after brotli: too big for a standard transaction, fine for a miner who takes it directly.

## What it would cost

Reveal size is roughly a quarter of the content bytes, plus a few hundred virtual bytes per inscription. For the three pieces, both languages:

| Fee rate | Fee |
|---|---|
| 0.2 sat/vB | about 26,000 sats |
| 0.5 sat/vB | about 66,000 sats |
| 1 sat/vB | about 132,000 sats |
| 5 sat/vB | about 662,000 sats |

plus the postage of each inscription (10,000 sats by default in `ord`, which you keep). In December 2026 blocks were being mined with minimum rates between 0.12 and 0.14 sat/vB; a large, cheap transaction may wait.

## How to do it

The local packaging and module-loading test have been run. Publishing to Bitcoin or a regtest explorer has not been performed. Run the commands from the repository root; packaging needs Rust with `wasm32-unknown-unknown`, Python 3 and the `brotli` executable on `PATH`. Node is optional for the loading test.

```sh
rustup target add wasm32-unknown-unknown
python3 tools/inscribe_pack.py                 # or --features only_es
ls out/inscription
#   chunk-1.bin  chunk-2.bin  loader.html  single.html  REPORT.txt
node web/test/run.js out/inscription/chunk-*.bin
```

Check `REPORT.txt` for the current number and sizes of chunks. `single.html` can be served over HTTP for a local preview without inscription IDs. The generated `loader.html` still contains placeholders until the publishing steps below supply those IDs.

Try it first on a local chain (needs Bitcoin Core 28+ with `-txindex` and `ord`):

```sh
bitcoind -regtest -txindex
ord --regtest server --decompress              # --decompress: browsers do not accept brotli over plain http
ord --regtest wallet create
ord --regtest wallet receive                   # an address
bitcoin-cli -regtest generatetoaddress 101 <address>
ord --regtest wallet inscribe --fee-rate 1 --compress --file out/inscription/chunk-1.bin
ord --regtest wallet inscribe --fee-rate 1 --compress --file out/inscription/chunk-2.bin
bitcoin-cli -regtest generatetoaddress 1 <address>
```

Each command prints an inscription id. Put the two ids into `loader.html` in place of `CHUNK_1_INSCRIPTION_ID` and `CHUNK_2_INSCRIPTION_ID`, in that order, then:

```sh
ord --regtest wallet inscribe --fee-rate 1 --compress --file out/inscription/loader.html
bitcoin-cli -regtest generatetoaddress 1 <address>
```

and open `http://localhost/inscription/<loader id>` (the sandboxed view an explorer shows) and `http://localhost/content/<loader id>` (the page on its own).

On mainnet the commands are the same without `--regtest`, with a real fee rate, and the ids will be different, so the loader has to be edited again before it is inscribed. Use `--dry-run` first to see the fee.

The `.bin` extension matters: `ord` picks the content type from the file extension and has no entry for `.wasm`. The pieces go in as `application/octet-stream` and the loader instantiates them from the joined bytes.

## What works and what does not, inside an explorer

Explorers show an HTML inscription in `<iframe sandbox="allow-scripts">` with a content security policy that only lets it reach `/content/` and `/r/` on the same host.

| | |
|---|---|
| JavaScript, canvas, touch and mouse | work |
| WebAssembly | works: the policy includes `'unsafe-eval'`, which permits compiling a module from bytes |
| Fetching the two pieces | works, with relative URLs (`/content/<id>`); never hard-code a host |
| **Saving progress** | **does not work inside the restricted frame** when `localStorage` is unavailable. The game offers export as text, but rejects imports until it can persist them safely. Opened directly at `/content/<id>` in its own tab, storage may be available; this depends on the host and browser and has not been verified against a real explorer. |
| Sound, narration, custom fonts | left out to save space |
| Full screen | refused by the frame; the explorer's preview is a square of at most 576 px, so the game is drawn as a narrow column inside it |
| Links to sources | blocked by the sandbox (no pop-ups) |

The storage behaviour comes from the web platform's rules for sandboxed frames and from `ord`'s source; it has not been checked in a browser against a real `ord` server. The loading path (two pieces joined and instantiated) is exercised by `web/test/run.js`.

## Is it worth doing?

The package makes it possible to archive a playable version in the chain it describes. It omits sound and can lack persistent saves inside an explorer. The ordinary web and Android builds offer the complete experience; publishing the inscription remains a separate, untested deployment step. Recalculate sizes and fees before considering publication; the figures above are historical estimates.

It also sits on one side of the argument the last chapter tells. The game says so itself: almost everyone who works on Bitcoin considers this kind of data unwanted, and they disagree only about the remedy. A 523 KB inscription pays for its space like everything else.
