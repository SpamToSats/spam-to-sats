#!/usr/bin/env python3
"""Pack Spam to Sats for a Bitcoin inscription.

Builds the browser module, splits it into pieces that each fit a standard
transaction once ord has compressed them (brotli, quality 11), and writes a
small HTML loader that fetches the pieces by inscription id.

    python3 tools/inscribe_pack.py --complete
    python3 tools/inscribe_pack.py [--features only_es|only_en] [--max 380000]

Without --complete this is the reduced, silent package: it omits fonts,
effects and narration. --complete preserves every asset in one HTML file.

Output, in out/inscription/:
    chunk-N.bin    the module, in order (inscribe each with `--compress`)
    loader.html    the page; put the chunks' inscription ids where it says
    single.html    everything in one file, for local testing or a miner
    REPORT.txt     sizes and what it costs at several fee rates

Needs: cargo with the wasm32-unknown-unknown target, and the `brotli` tool
(only to measure; ord does the real compression when it inscribes).
"""
import argparse, base64, hashlib, json, os, re, subprocess, sys
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "out", "inscription")

def compressed(data: bytes) -> bytes:
    p = subprocess.run(["brotli", "-q", "11", "--lgwin=24", "-c"], input=data, capture_output=True, check=True)
    return p.stdout

def br(data: bytes) -> int:
    return len(compressed(data))

def complete_page(wasm: bytes, js: str) -> tuple[str, dict]:
    """Embed exact asset bytes; only their URLs change, never their encoding."""
    assets, manifest = {}, {}
    types = {".ttf": "font/ttf", ".wav": "audio/wav", ".ogg": "audio/ogg", ".txt": "text/plain;charset=utf-8", ".json": "application/json"}
    for folder in ("fonts", "media", "vo"):
        for file in sorted((Path(ROOT) / "android/assets" / folder).iterdir()):
            if not file.is_file():
                continue
            data = file.read_bytes()
            name = f"{folder}/{file.name}"
            assets[name] = f"data:{types[file.suffix]};base64," + base64.b64encode(data).decode()
            manifest[name] = {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
    # Keep the shared host unchanged. Fail if its three resource paths change.
    for before, after in (
        ("fetch(cfg.media + n + '.wav')", "fetch(cfg.assets[cfg.media + n + '.wav'])"),
        ("new Audio(cfg.vo + c.slice(5) + '.ogg')", "new Audio(cfg.assets[cfg.vo + c.slice(5) + '.ogg'])"),
        ("'url(' + cfg.fonts + f + '.ttf)'", "'url(' + cfg.assets[cfg.fonts + f + '.ttf'] + ')'"),
    ):
        if js.count(before) != 1:
            raise ValueError("Update the complete packager for the changed web host: " + before)
        js = js.replace(before, after)
    config = {"wasm": ["data:application/octet-stream;base64," + base64.b64encode(wasm).decode()],
              "fonts": "fonts/", "media": "media/", "vo": "vo/", "assets": assets}
    template = (Path(ROOT) / "web/index.html").read_text(encoding="utf-8")
    template, count = re.subn(r"window\.ATLAS = .*?;", lambda _: "window.ATLAS=" + json.dumps(config, separators=(",", ":")) + ";", template, count=1)
    if count != 1 or template.count('<script src="atlas.js"></script>') != 1:
        raise ValueError("Update the complete packager for the changed web page")
    template = template.replace('<script src="atlas.js"></script>', "<script>\n" + js + "\n</script>")
    manifest["hash_atlas.wasm"] = {"bytes": len(wasm), "sha256": hashlib.sha256(wasm).hexdigest()}
    return template, manifest

def squeeze_js(src: str) -> str:
    """Drop comment lines and indentation. Not a minifier: brotli does the rest."""
    out = []
    for line in src.split("\n"):
        t = line.strip()
        if not t or t.startswith("//"):
            continue
        out.append(t)
    return "\n".join(out)

def page(config: str, js: str) -> str:
    return ("<!doctype html><html><head><meta charset=utf-8>"
            "<meta name=viewport content='width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no'>"
            "<title>Spam to Sats</title>"
            "<style>html,body{margin:0;height:100%;background:#05070b;overflow:hidden}canvas{display:block;touch-action:none}</style>"
            "</head><body><canvas id=atlas></canvas><script>window.ATLAS=" + config + ";</script><script>\n" + js + "\n</script></body></html>\n")

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--features", default="", help="only_es or only_en: one language, smaller")
    ap.add_argument("--max", type=int, default=380_000, help="largest piece after brotli (bytes)")
    ap.add_argument("--complete", action="store_true", help="preserve both languages, fonts, effects and narration; write out/inscription-complete")
    ap.add_argument("--wasm", type=Path, help="use an existing browser module instead of rebuilding")
    a = ap.parse_args()
    if a.complete and a.features:
        ap.error("--complete does not remove languages or enable platform-specific features")
    cmd = ["cargo", "build", "--profile", "web", "--target", "wasm32-unknown-unknown", "--lib"]
    if a.features:
        cmd += ["--features", a.features]
    if a.wasm is None:
        subprocess.run(cmd, cwd=ROOT, check=True)
    target = Path(os.environ.get("CARGO_TARGET_DIR", os.path.join(ROOT, "target")))
    if not target.is_absolute():
        target = Path(ROOT) / target
    wasm = (a.wasm or target / "wasm32-unknown-unknown/web/hash_atlas.wasm").read_bytes()
    js = squeeze_js(open(os.path.join(ROOT, "web", "atlas.js"), encoding="utf-8").read())
    if a.complete:
        full, manifest = complete_page(wasm, js)
        data = full.encode()
        packed = compressed(data)
        out = Path(ROOT) / "out/inscription-complete"
        out.mkdir(parents=True, exist_ok=True)
        (out / "single-complete.html").write_bytes(data)
        (out / "single-complete.html.br").write_bytes(packed)
        (out / "assets-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
        report = (f"Complete game: both languages, {len(manifest) - 1} original assets and WebAssembly.\n"
                  f"HTML: {len(data):,} bytes; Brotli quality 11/window 24: {len(packed):,} bytes.\n"
                  "Brotli bytes are a content measurement, not the weight of a signed transaction.\n"
                  "No assets were re-encoded. See assets-manifest.json for byte counts and SHA-256.\n"
                  "This is a local package, not an inscription. Explorer storage/CSP restrictions still apply.\n")
        (out / "REPORT.txt").write_text(report)
        sys.stdout.write(report)
        return
    os.makedirs(OUT, exist_ok=True)
    for f in os.listdir(OUT):
        os.remove(os.path.join(OUT, f))

    # As few pieces as will fit: try 1, 2, 3... equal parts until every one is under the limit.
    whole = br(wasm)
    n = 1
    while True:
        size = -(-len(wasm) // n)
        parts = [wasm[i:i + size] for i in range(0, len(wasm), size)]
        sizes = [br(p) for p in parts]
        if max(sizes) <= a.max:
            break
        n += 1
    for i, p in enumerate(parts, 1):
        open(os.path.join(OUT, f"chunk-{i}.bin"), "wb").write(p)

    lang = {"only_es": "'es'", "only_en": "'en'"}.get(a.features, "null")
    ids = ",".join(f"'/content/CHUNK_{i}_INSCRIPTION_ID'" for i in range(1, len(parts) + 1))
    loader = page("{wasm:[" + ids + "],lang:" + lang + "}", js)
    open(os.path.join(OUT, "loader.html"), "w", encoding="utf-8").write(loader)
    single = page("{wasm:['data:application/octet-stream;base64," + base64.b64encode(wasm).decode() + "'],lang:" + lang + "}", js)
    open(os.path.join(OUT, "single.html"), "w", encoding="utf-8").write(single)

    loader_br, single_br = br(loader.encode()), br(single.encode())
    total = loader_br + sum(sizes)
    def cost(nbytes, pieces, rate):
        # ord's rule of thumb: content bytes / 4, plus the commit and reveal overhead of each inscription.
        return int((nbytes * 1.0058 / 4 + 300 * pieces) * rate)
    lines = [
        f"Spam to Sats reduced inscription package ({a.features or 'both languages'})",
        "WARNING: no custom fonts, sound effects or narration; use --complete to preserve them.",
        "",
        f"module (wasm), raw            {len(wasm):>9,} bytes",
        f"module, brotli, in one piece  {whole:>9,} bytes   (over the ~390,000 a standard transaction carries: {'yes' if whole > 390_000 else 'no'})",
        "",
        "Pieces to inscribe (sizes after brotli, as `ord wallet inscribe --compress` stores them):",
    ]
    for i, s in enumerate(sizes, 1):
        lines.append(f"  chunk-{i}.bin   {s:>9,} bytes")
    lines += [
        f"  loader.html   {loader_br:>9,} bytes",
        f"  total         {total:>9,} bytes in {len(parts) + 1} inscriptions",
        "",
        f"single.html (module inside, base64): {single_br:,} bytes after brotli"
        + ("  -> fits one standard inscription" if single_br <= 390_000 else "  -> too big for a standard transaction; needs a miner (up to ~3.9 MB)"),
        "",
        "Fees (satoshis), not counting the postage of each inscription, which you keep:",
        f"  {'sat/vB':>8} {'pieces + loader':>18} {'single.html':>14}",
    ]
    for rate in (0.2, 0.5, 1, 2, 5, 10):
        lines.append(f"  {rate:>8} {cost(total, len(parts) + 1, rate):>18,} {cost(single_br, 1, rate):>14,}")
    report = "\n".join(lines) + "\n"
    open(os.path.join(OUT, "REPORT.txt"), "w", encoding="utf-8").write(report)
    sys.stdout.write(report)

if __name__ == "__main__":
    main()
