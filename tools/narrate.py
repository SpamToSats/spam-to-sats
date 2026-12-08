#!/usr/bin/env python3
"""Generate multi-language narration for every film defined in src/cinema.rs.

Writes android/assets/vo/<lang>/<film>.ogg and android/assets/vo/<lang>/cues.json.

Supports:
  --engine edge   Neural voices (es-ES-AlvaroNeural / en-US-AndrewNeural) via
                  Python `edge-tts` or Node `msedge-tts`, mixed with ffmpeg.
  --engine piper  Offline Piper TTS (https://github.com/rhasspy/piper) + ffmpeg.

Usage:
  python3 tools/narrate.py --lang all --codec opus
  python3 tools/narrate.py --lang es --only postage
  python3 tools/narrate.py --engine piper --lang en --voice ~/tts/en_US-ryan-high.onnx
"""
import argparse, concurrent.futures, json, os, re, shutil, subprocess, sys, tempfile, time, wave
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GAP_MS = 360
LEAD_MS = 450

DEFAULT_EDGE_VOICES = {
    "es": "es-ES-AlvaroNeural",
    "en": "en-US-AndrewNeural",
}

NODE_SYNTH = r"""
const fs = require("fs");
const path = require("path");
const { MsEdgeTTS, OUTPUT_FORMAT } = require(process.argv[2]);
const voice = process.argv[3];
const outPath = process.argv[4];
const text = fs.readFileSync(0, "utf8")
  .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
(async () => {
  const dir = path.dirname(outPath);
  fs.mkdirSync(dir, { recursive: true });
  const tts = new MsEdgeTTS();
  await tts.setMetadata(voice, OUTPUT_FORMAT.AUDIO_24KHZ_48KBITRATE_MONO_MP3);
  const { audioFilePath } = await tts.toFile(dir, text);
  fs.renameSync(audioFilePath, outPath);
  tts.close();
  process.exit(0);
})().catch(e => { console.error(e); process.exit(1); });
"""


def unescape_rust(s: str) -> str:
    return (
        s.replace('\\"', '"')
        .replace("\\'", "'")
        .replace("\\n", " ")
        .replace("\\\\", "\\")
    )


def films():
    src = (ROOT / "src" / "cinema.rs").read_text(encoding="utf-8")
    out = {}
    for m in re.finditer(r'Film \{ id: "(\w+)".*?lines: &\[(.*?)\]\},', src, re.S):
        fid, body = m.group(1), m.group(2)
        lines = re.findall(
            r'line!\(Beat::[^,]*?(?:\([^)]*\))?,\s*"((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)"\)',
            body,
        )
        out[fid] = [(unescape_rust(en), unescape_rust(es)) for en, es in lines]
    return out


def wav_ms(path: Path) -> int:
    with wave.open(str(path)) as w:
        return w.getnframes() * 1000 // w.getframerate()


def find_node_msedge() -> str:
    candidates = [
        os.environ.get("ATLAS_MSEDGE_TTS", ""),
        "/tmp/tts-node/node_modules/msedge-tts",
        str(ROOT / "node_modules" / "msedge-tts"),
    ]
    for c in candidates:
        if c and Path(c).exists():
            return c
    return ""


def synth_line(text: str, wav_out: Path, lang: str, args) -> None:
    if args.engine == "piper":
        voice = args.voice_es if lang == "es" else args.voice_en
        subprocess.run(
            [
                args.piper,
                "--model",
                voice,
                "--output_file",
                str(wav_out),
                "--length_scale",
                "1.04",
                "--sentence_silence",
                "0.15",
            ],
            input=text.encode("utf-8"),
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        return

    voice = args.voice_es if lang == "es" else args.voice_en
    mp3_out = wav_out.with_suffix(".mp3")
    last_err = None
    for attempt in range(4):
        try:
            if shutil.which("edge-tts"):
                subprocess.run(
                    ["edge-tts", "--voice", voice, "--text", text, "--write-media", str(mp3_out)],
                    check=True,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.PIPE,
                    timeout=35,
                )
            else:
                mod = find_node_msedge()
                if not mod:
                    raise RuntimeError("Install `edge-tts` (Python) or `msedge-tts` (Node) to use --engine edge")
                line_dir = wav_out.parent / f"edge_{wav_out.stem}_{attempt}"
                line_mp3 = line_dir / "audio.mp3"
                subprocess.run(
                    ["node", "-e", NODE_SYNTH, mod, voice, str(line_mp3)],
                    input=text.encode("utf-8"),
                    check=True,
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.PIPE,
                    timeout=45,
                )
                if line_mp3.exists():
                    line_mp3.replace(mp3_out)
            if mp3_out.exists() and mp3_out.stat().st_size > 200:
                subprocess.run(
                    [
                        "ffmpeg",
                        "-y",
                        "-hide_banner",
                        "-loglevel",
                        "error",
                        "-i",
                        str(mp3_out),
                        "-ac",
                        "1",
                        "-ar",
                        "24000",
                        str(wav_out),
                    ],
                    check=True,
                )
                return
        except Exception as exc:
            last_err = exc
            time.sleep(0.8 * (attempt + 1))
    raise RuntimeError(f"Failed synthesizing ({lang}): {text[:40]!r}: {last_err}")


def build_film(fid: str, lines: list[str], lang: str, outdir: Path, args):
    with tempfile.TemporaryDirectory() as td:
        td = Path(td)
        parts, table, t = [], [], LEAD_MS
        for i, text in enumerate(lines):
            w = td / f"{i:02}.wav"
            synth_line(text, w, lang, args)
            d = wav_ms(w)
            table.append({"start": t, "end": t + d})
            parts.append((w, t))
            t += d + GAP_MS
        total = t + 550
        sr = 24000 if args.codec == "opus" else 22050
        inputs, filters = [], []
        for k, (w, off) in enumerate(parts):
            inputs += ["-i", str(w)]
            filters.append(f"[{k}:a]aresample={sr},adelay={off}|{off}[v{k}]")
        n = len(parts)
        dur = total / 1000.0
        pad = (
            f"sine=f=55:d={dur},volume=0.045[p1];sine=f=82.4:d={dur},volume=0.025[p2];"
            f"sine=f=110:d={dur},volume=0.018,tremolo=f=0.2:d=0.6[p3];"
            f"[p1][p2][p3]amix=inputs=3:normalize=0,afade=t=in:d=1.2,afade=t=out:st={max(dur-1.8,0)}:d=1.8,aresample={sr}[pad]"
        )
        mix = "".join(f"[v{k}]" for k in range(n)) + f"amix=inputs={n}:normalize=0:duration=longest[voice]"
        graph = (
            ";".join(filters)
            + ";"
            + pad
            + ";"
            + mix
            + f";[voice][pad]amix=inputs=2:normalize=0:duration=first,apad=whole_dur={dur},loudnorm=I=-18:TP=-2[out]"
        )
        ogg = outdir / f"{fid}.ogg"
        if args.codec == "opus":
            enc = ["-ac", "1", "-c:a", "libopus", "-b:a", args.bitrate, "-vbr", "on", "-application", "voip"]
        else:
            enc = ["-ac", "1", "-ar", "22050", "-c:a", "libvorbis", "-q:a", "3"]
        subprocess.run(
            ["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *inputs, "-filter_complex", graph, "-map", "[out]", *enc, str(ogg)],
            check=True,
        )
        return fid, table, len(lines), dur, ogg.stat().st_size


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", choices=("edge", "piper"), default="edge")
    ap.add_argument("--lang", choices=("es", "en", "all"), default="all")
    ap.add_argument("--codec", choices=("opus", "vorbis"), default="opus")
    ap.add_argument("--bitrate", default="20k", help="Opus voice bitrate (default: 20k)")
    ap.add_argument("--piper", default=os.path.expanduser("~/tts/piper/piper"))
    ap.add_argument("--voice-en", dest="voice_en", default="")
    ap.add_argument("--voice-es", dest="voice_es", default="")
    ap.add_argument("--only", default="")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--skip-existing", action="store_true")
    a = ap.parse_args()

    if not a.voice_en:
        a.voice_en = DEFAULT_EDGE_VOICES["en"] if a.engine == "edge" else os.path.expanduser("~/tts/en_US-ryan-high.onnx")
    if not a.voice_es:
        a.voice_es = DEFAULT_EDGE_VOICES["es"] if a.engine == "edge" else os.path.expanduser("~/tts/es_ES-davefx-medium.onnx")

    all_films = films()
    langs = ["es", "en"] if a.lang == "all" else [a.lang]
    for lang in langs:
        outdir = ROOT / "android" / "assets" / "vo" / lang
        outdir.mkdir(parents=True, exist_ok=True)
        cues_path = outdir / "cues.json"
        cues = json.loads(cues_path.read_text(encoding="utf-8")) if cues_path.exists() else {}
        todo = []
        for fid, pairs in all_films.items():
            if a.only and fid != a.only:
                continue
            if a.skip_existing and (outdir / f"{fid}.ogg").exists() and fid in cues and len(cues[fid]) == len(pairs):
                continue
            lines = [es if lang == "es" else en for en, es in pairs]
            todo.append((fid, lines))
        print(f"== {lang}: generating {len(todo)} films ({a.engine}, {a.codec}) ==", flush=True)
        with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, a.jobs)) as pool:
            futs = [pool.submit(build_film, fid, lines, lang, outdir, a) for fid, lines in todo]
            for fut in concurrent.futures.as_completed(futs):
                fid, table, nlines, dur, sz = fut.result()
                cues[fid] = table
                cues_path.write_text(json.dumps(cues, indent=1), encoding="utf-8")
                print(f"  [{lang}] {fid}: {nlines} lines, {dur:.1f}s, {sz // 1024} KB", flush=True)
        # Keep deterministic key order matching src/cinema.rs
        ordered = {fid: cues[fid] for fid in all_films if fid in cues}
        cues_path.write_text(json.dumps(ordered, indent=1), encoding="utf-8")
        total_kb = sum((outdir / f"{fid}.ogg").stat().st_size for fid in ordered if (outdir / f"{fid}.ogg").exists()) // 1024
        print(f"== {lang} done: {len(ordered)} films, {total_kb} KB total ==", flush=True)


if __name__ == "__main__":
    sys.exit(main())
