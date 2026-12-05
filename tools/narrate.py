#!/usr/bin/env python3
"""Generate the English narration for every film defined in src/cinema.rs.

Requires Piper (https://github.com/rhasspy/piper) and ffmpeg.
Usage: python3 tools/narrate.py [--piper ~/tts/piper/piper] [--voice ~/tts/en_US-ryan-high.onnx]
Writes android/assets/vo/<film>.ogg and android/assets/vo/cues.json.
"""
import argparse, json, os, re, subprocess, sys, tempfile, wave
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GAP_MS = 380
LEAD_MS = 500

def films():
    src = (ROOT / "src" / "cinema.rs").read_text(encoding="utf-8")
    out = {}
    for m in re.finditer(r'Film \{ id: "(\w+)".*?lines: &\[(.*?)\]\},', src, re.S):
        fid, body = m.group(1), m.group(2)
        lines = re.findall(r'line!\(Beat::[^,]*?(?:\([^)]*\))?,\s*"((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)"\)', body)
        out[fid] = [en for en, _ in lines]
    return out

def wav_ms(path):
    with wave.open(str(path)) as w:
        return w.getnframes() * 1000 // w.getframerate()

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--piper", default=os.path.expanduser("~/tts/piper/piper"))
    ap.add_argument("--voice", default=os.path.expanduser("~/tts/en_US-ryan-high.onnx"))
    ap.add_argument("--only", default="")
    a = ap.parse_args()
    outdir = ROOT / "android" / "assets" / "vo"
    outdir.mkdir(parents=True, exist_ok=True)
    cues_path = outdir / "cues.json"
    cues = json.loads(cues_path.read_text()) if cues_path.exists() else {}
    for fid, lines in films().items():
        if a.only and fid != a.only:
            continue
        with tempfile.TemporaryDirectory() as td:
            td = Path(td)
            parts, table, t = [], [], LEAD_MS
            for i, text in enumerate(lines):
                w = td / f"{i:02}.wav"
                subprocess.run([a.piper, "--model", a.voice, "--output_file", str(w), "--length_scale", "1.04", "--sentence_silence", "0.15"],
                               input=text.encode(), check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                d = wav_ms(w)
                table.append({"start": t, "end": t + d})
                parts.append((w, t))
                t += d + GAP_MS
            total = t + 600
            # Mix voice clips at their offsets over a quiet synth pad.
            inputs, filters = [], []
            for k, (w, off) in enumerate(parts):
                inputs += ["-i", str(w)]
                filters.append(f"[{k}:a]aresample=22050,adelay={off}|{off}[v{k}]")
            n = len(parts)
            dur = total / 1000
            pad = (f"sine=f=55:d={dur},volume=0.05[p1];sine=f=82.4:d={dur},volume=0.03[p2];"
                   f"sine=f=110:d={dur},volume=0.02,tremolo=f=0.2:d=0.6[p3];"
                   f"[p1][p2][p3]amix=inputs=3:normalize=0,afade=t=in:d=1.5,afade=t=out:st={max(dur-2,0)}:d=2,aresample=22050[pad]")
            mix = "".join(f"[v{k}]" for k in range(n)) + f"amix=inputs={n}:normalize=0:duration=longest[voice]"
            graph = ";".join(filters) + ";" + pad + ";" + mix + ";[voice][pad]amix=inputs=2:normalize=0:duration=first,apad=whole_dur=" + f"{dur}" + ",loudnorm=I=-18:TP=-2[out]"
            ogg = outdir / f"{fid}.ogg"
            subprocess.run(["ffmpeg", "-y", "-hide_banner", "-loglevel", "error", *inputs, "-filter_complex", graph,
                            "-map", "[out]", "-ac", "1", "-ar", "22050", "-c:a", "libvorbis", "-q:a", "3", str(ogg)], check=True)
            cues[fid] = table
            print(f"{fid}: {len(lines)} lines, {total/1000:.1f} s, {ogg.stat().st_size//1024} KB")
    cues_path.write_text(json.dumps(cues, indent=1))

if __name__ == "__main__":
    sys.exit(main())
