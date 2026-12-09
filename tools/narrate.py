#!/usr/bin/env python3
"""Generate multi-language narration for every film defined in src/cinema.rs.

Writes android/assets/vo/<lang>/<film>.ogg and android/assets/vo/<lang>/cues.json.

Supported engines (100% open-source & commercial/ad-safe licenses):
  --engine qwen   Qwen3-TTS (Apache-2.0): uses synthetically designed documentary
                  narrator reference voices (VoiceDesign 1.7B -> Base 0.6B FP32)
                  with optional Whisper-base ASR quality verification per line.
  --engine piper  Offline Piper ONNX TTS (check each voice's MODEL_CARD for CC0/MIT).

Usage:
  # Recommended: run inside a Python 3.12 virtualenv with `qwen-tts` and `soundfile`:
  ~/.cache/atlas-tts/venv/bin/python tools/narrate.py --engine qwen --lang all --codec opus --skip-existing

  # Regenerate a single film:
  ~/.cache/atlas-tts/venv/bin/python tools/narrate.py --engine qwen --lang es --only postage
"""
import argparse
import ctypes
import gc
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import unicodedata
import wave
from pathlib import Path

os.environ.setdefault("MALLOC_ARENA_MAX", "2")


def trim_native_memory() -> None:
    gc.collect()
    try:
        ctypes.CDLL("libc.so.6").malloc_trim(0)
    except Exception:
        pass


def current_rss_mb() -> float:
    try:
        for line in Path("/proc/self/status").read_text().splitlines():
            if line.startswith("VmRSS:"):
                return int(line.split()[1]) / 1024.0
    except Exception:
        pass
    return 0.0

ROOT = Path(__file__).resolve().parent.parent
GAP_MS = 360
LEAD_MS = 450

REF_ES_TEXT = (
    "En mil novecientos noventa y siete, enviar un correo electrónico no costaba "
    "absolutamente nada, pero cada sello exigía trabajo real."
)
REF_ES_INSTRUCT = (
    "A warm, calm, authoritative Spanish male documentary narrator from Spain in his early 40s, "
    "clear Castilian pronunciation, steady measured documentary pacing, rich studio microphone."
)
REF_EN_TEXT = (
    "In nineteen ninety-seven, sending an email cost nothing at all, until every message "
    "required a proof of real computational work."
)
REF_EN_INSTRUCT = (
    "A warm, calm, authoritative male documentary narrator in his early 40s, "
    "crisp clear diction, steady measured historical documentary pacing, rich studio microphone."
)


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


# ---------------------------------------------------------------------------
# Spanish number & technical acronym normalizer (for TTS audio only; the
# visual subtitles in src/cinema.rs remain untouched).
# ---------------------------------------------------------------------------
_ES_UNITS = [
    "cero", "uno", "dos", "tres", "cuatro", "cinco", "seis", "siete", "ocho", "nueve",
    "diez", "once", "doce", "trece", "catorce", "quince", "dieciséis", "diecisiete", "dieciocho", "diecinueve",
    "veinte", "veintiuno", "veintidós", "veintitrés", "veinticuatro", "veinticinco",
    "veintiséis", "veintisiete", "veintiocho", "veintinueve",
]
_ES_TENS = ["", "", "veinte", "treinta", "cuarenta", "cincuenta", "sesenta", "setenta", "ochenta", "noventa"]
_ES_HUNDREDS = [
    "", "ciento", "doscientos", "trescientos", "cuatrocientos",
    "quinientos", "seiscientos", "setecientos", "ochocientos", "novecientos",
]


def es_int_to_words(n: int) -> str:
    if n < 0:
        return "menos " + es_int_to_words(-n)
    if n < 30:
        return _ES_UNITS[n]
    if n < 100:
        t, r = divmod(n, 10)
        return _ES_TENS[t] if r == 0 else f"{_ES_TENS[t]} y {_ES_UNITS[r]}"
    if n == 100:
        return "cien"
    if n < 1000:
        h, r = divmod(n, 100)
        return _ES_HUNDREDS[h] if r == 0 else f"{_ES_HUNDREDS[h]} {es_int_to_words(r)}"
    if n < 1_000_000:
        th, r = divmod(n, 1000)
        prefix = "mil" if th == 1 else f"{es_int_to_words(th).replace('veintiuno', 'veintiún').replace(' uno', ' un')} mil"
        if th > 1 and prefix.startswith("uno mil"):
            prefix = "un mil"
        return prefix if r == 0 else f"{prefix} {es_int_to_words(r)}"
    if n < 1_000_000_000:
        ml, r = divmod(n, 1_000_000)
        if ml == 1:
            prefix = "un millón"
        else:
            w = es_int_to_words(ml).replace("veintiuno", "veintiún")
            if w.endswith(" uno"):
                w = w[:-4] + " un"
            prefix = f"{w} millones"
        return prefix if r == 0 else f"{prefix} {es_int_to_words(r)}"
    return str(n)


def normalize_for_tts(text: str, lang: str) -> str:
    if lang != "es":
        return text
    s = text
    # Thousands/millions with dots in Spanish FIRST (1.050.000, 420.000, 32.256)
    # before 3-part software versions like 0.3.10!
    s = re.sub(
        r"\b(\d{1,3})\.(\d{3})\.(\d{3})\b",
        lambda m: es_int_to_words(int(m.group(1) + m.group(2) + m.group(3))),
        s,
    )
    s = re.sub(
        r"\b(\d{1,3})\.(\d{3})\b",
        lambda m: es_int_to_words(int(m.group(1) + m.group(2))),
        s,
    )
    # Software version numbers like 0.3.10
    s = re.sub(
        r"\b(\d+)\.(\d+)\.(\d+)\b",
        lambda m: f"{es_int_to_words(int(m.group(1)))} punto {es_int_to_words(int(m.group(2)))} punto {es_int_to_words(int(m.group(3)))}",
        s,
    )
    # Dot decimals used in software versions like "la 0.8", "la 0.7"
    s = re.sub(
        r"\b(\d+)\.(\d{1,2})\b",
        lambda m: f"{es_int_to_words(int(m.group(1)))} punto {es_int_to_words(int(m.group(2)))}",
        s,
    )
    # Spanish comma decimals: 3,125 / 4,2 / 1,18 / 2,3
    def _comma_dec(m):
        whole = es_int_to_words(int(m.group(1)))
        frac_str = m.group(2)
        if frac_str.startswith("0"):
            frac = " ".join(_ES_UNITS[int(ch)] for ch in frac_str)
        else:
            frac = es_int_to_words(int(frac_str))
        return f"{whole} coma {frac}"

    s = re.sub(r"\b(\d+),(\d+)\b", _comma_dec, s)
    # Technical terms & acronyms before plain integers
    s = s.replace("SHA-256", "SHA dos cincuenta y seis")
    s = s.replace("BIP-110", "BIP ciento diez")
    s = s.replace("sat/vB", "satoshis por byte virtual")
    s = re.sub(r"\bFPGA\b", "F P G A", s)
    s = re.sub(r"\bCPU\b", "C P U", s)
    s = re.sub(r"\bGPU\b", "G P U", s)
    s = re.sub(r"\bPC\b", "P C", s)
    s = re.sub(r"(\d+)\s*%", lambda m: f"{es_int_to_words(int(m.group(1)))} por ciento", s)
    # Remaining plain integers (years like 1997, 2009, counts like 32, 64, 170)
    def _plain_int(m):
        val = int(m.group(0))
        return es_int_to_words(val)

    s = re.sub(r"\b\d+\b", _plain_int, s)
    # Capitalize start of sentence if it began with a number
    if s and s[0].islower() and text and (text[0].isdigit() or text[0].isupper()):
        s = s[0].upper() + s[1:]
    return s


def wav_ms(path: Path) -> int:
    with wave.open(str(path)) as w:
        return w.getnframes() * 1000 // w.getframerate()


def valid_wav(path: Path) -> bool:
    try:
        if not path.exists() or path.stat().st_size <= 2000:
            return False
        return wav_ms(path) >= 500
    except Exception:
        return False


def _words_norm(s: str) -> list[str]:
    s = unicodedata.normalize("NFKD", s.lower())
    s = "".join(ch for ch in s if not unicodedata.combining(ch))
    return re.findall(r"[a-z0-9]+", s)


def _trim_silence(wav, sr: int, thresh_db: float = -43.0, pad_head_ms: int = 35, pad_tail_ms: int = 75):
    import numpy as np

    if len(wav) == 0:
        return wav
    amp = np.abs(wav)
    peak = float(np.max(amp))
    if peak < 1e-4:
        return wav
    thr = max(10 ** (thresh_db / 20.0), peak * 0.015)
    win = max(1, sr // 100)  # 10 ms envelope
    kernel = np.ones(win, dtype=np.float32) / win
    env = np.convolve(amp, kernel, mode="same")
    idx = np.where(env > thr)[0]
    if len(idx) == 0:
        return wav
    start = max(0, int(idx[0]) - (sr * pad_head_ms // 1000))
    end = min(len(wav), int(idx[-1]) + (sr * pad_tail_ms // 1000))
    return wav[start:end]


class QwenEngine:
    def __init__(self, cache_dir: Path, threads: int, verify_asr: bool = True):
        os.environ.setdefault("HF_HOME", str(cache_dir / "hf"))
        os.environ["TOKENIZERS_PARALLELISM"] = "false"
        import torch
        from qwen_tts import Qwen3TTSModel

        torch.set_num_threads(max(1, threads))
        self.torch = torch
        self.cache_dir = cache_dir
        self.refs_dir = cache_dir / "refs"
        self.refs_dir.mkdir(parents=True, exist_ok=True)
        self._ensure_refs(Qwen3TTSModel)

        print(f"Loading Qwen/Qwen3-TTS-12Hz-0.6B-Base on CPU ({threads} threads, FP32)...", flush=True)
        self.model = Qwen3TTSModel.from_pretrained(
            "Qwen/Qwen3-TTS-12Hz-0.6B-Base",
            device_map="cpu",
            dtype=torch.float32,
            low_cpu_mem_usage=True,
            attn_implementation="sdpa",
        )
        # Keep the 151k-vocab text lookup table in FP16 (~593 MB instead of 1187 MB) and cast looked-up rows to FP32 on the fly.
        raw_emb = self.model.model.talker.model.text_embedding.half()

        class _HalfCpuEmb(torch.nn.Module):
            def __init__(self, emb):
                super().__init__()
                self.emb = emb

            def forward(self, x):
                return self.emb(x).float()

        self.model.model.talker.model.text_embedding = _HalfCpuEmb(raw_emb)
        self.prompts = {
            "es": self.model.create_voice_clone_prompt(
                ref_audio=str(self.refs_dir / "ref_es.wav"),
                x_vector_only_mode=True,
            ),
            "en": self.model.create_voice_clone_prompt(
                ref_audio=str(self.refs_dir / "ref_en.wav"),
                x_vector_only_mode=True,
            ),
        }
        self.asr = None
        if verify_asr:
            from transformers import pipeline

            self.asr = pipeline("automatic-speech-recognition", model="openai/whisper-base", device="cpu")
        trim_native_memory()
        print(f"Models loaded cleanly; baseline RSS = {current_rss_mb():.0f} MB", flush=True)

    def _ensure_refs(self, Qwen3TTSModel):
        import numpy as np
        import soundfile as sf

        ref_es = self.refs_dir / "ref_es.wav"
        ref_en = self.refs_dir / "ref_en.wav"
        if ref_es.exists() and ref_en.exists():
            return
        print("Designing synthetic Apache-2.0 documentary narrator voices (VoiceDesign 1.7B)...", flush=True)
        vd = Qwen3TTSModel.from_pretrained(
            "Qwen/Qwen3-TTS-12Hz-1.7B-VoiceDesign",
            device_map="cpu",
            dtype=self.torch.float32,
            attn_implementation="sdpa",
        )
        for lang_name, txt, ins, out_p in [
            ("Spanish", REF_ES_TEXT, REF_ES_INSTRUCT, ref_es),
            ("English", REF_EN_TEXT, REF_EN_INSTRUCT, ref_en),
        ]:
            if out_p.exists():
                continue
            for attempt in range(4):
                self.torch.manual_seed(20090103 + attempt)
                wavs, sr = vd.generate_voice_design(
                    text=txt,
                    language=lang_name,
                    instruct=ins,
                    non_streaming_mode=True,
                    temperature=0.72,
                    top_p=0.9,
                    repetition_penalty=1.08,
                    max_new_tokens=220,
                )
                w = wavs[0]
                dur = len(w) / sr
                rms = float(np.sqrt(np.mean(np.square(w))))
                if 5.0 <= dur <= 13.5 and rms > 0.01:
                    sf.write(str(out_p), w, sr)
                    break
            else:
                sf.write(str(out_p), w, sr)
        del vd
        gc.collect()

    def synth_line(self, raw_text: str, wav_out: Path, lang: str, seed_base: int = 0) -> None:
        import numpy as np
        import soundfile as sf

        tts_text = normalize_for_tts(raw_text, lang)
        lang_full = "Spanish" if lang == "es" else "English"
        vp = self.prompts[lang]
        # At 12.5 Hz codec rate (~0.83 tokens/char), ~1.12 tokens/char + 26 headroom prevents generating long silent tails.
        max_tok = max(48, min(340, int(len(tts_text) * 1.12) + 26))
        expected_s = max(1.3, len(tts_text) / 14.5)
        min_s = max(0.85, expected_s * 0.45)
        max_s = max(5.5, expected_s * 2.25)
        target_words = set(_words_norm(tts_text))

        best = None
        best_score = -1.0
        for attempt in range(4):
            self.torch.manual_seed(210000 + seed_base * 17 + attempt * 997)
            wavs, sr = self.model.generate_voice_clone(
                text=tts_text,
                language=lang_full,
                voice_clone_prompt=vp,
                non_streaming_mode=True,
                temperature=0.68 + 0.04 * attempt,
                top_p=0.9,
                repetition_penalty=1.08,
                max_new_tokens=max_tok,
            )
            w = _trim_silence(wavs[0], sr)
            dur = len(w) / sr
            rms = float(np.sqrt(np.mean(np.square(w)))) if len(w) else 0.0
            if rms < 0.008 or dur < 0.6:
                continue
            overlap = 1.0
            if self.asr is not None and target_words:
                sf.write(str(wav_out), w, sr)
                tr = self.asr(str(wav_out), generate_kwargs={"language": lang_full.lower()})["text"]
                got_words = set(_words_norm(tr))
                overlap = len(target_words & got_words) / max(1, len(target_words))
            dur_ok = min_s <= dur <= max_s
            score = overlap + (0.2 if dur_ok else 0.0)
            if score > best_score:
                best_score = score
                best = (w, sr)
            if dur_ok and overlap >= 0.52:
                sf.write(str(wav_out), w, sr)
                del wavs, w
                trim_native_memory()
                return
            del wavs, w
            trim_native_memory()
        if best is None:
            trim_native_memory()
            raise RuntimeError(f"Failed synthesizing ({lang}): {raw_text[:60]!r}")
        sf.write(str(wav_out), best[0], best[1])
        del best
        trim_native_memory()


def synth_line_piper(text: str, wav_out: Path, lang: str, args) -> None:
    voice = args.voice_es if lang == "es" else args.voice_en
    tts_text = normalize_for_tts(text, lang)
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
        input=tts_text.encode("utf-8"),
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )


def mix_film(fid: str, wavs: list[Path], outdir: Path, args):
    parts, table, t = [], [], LEAD_MS
    for w in wavs:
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
    return table, dur, ogg.stat().st_size


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--engine", choices=("qwen", "piper"), default="qwen")
    ap.add_argument("--lang", choices=("es", "en", "all"), default="all")
    ap.add_argument("--codec", choices=("opus", "vorbis"), default="opus")
    ap.add_argument("--bitrate", default="20k", help="Opus voice bitrate (default: 20k)")
    ap.add_argument("--cache-dir", default=os.path.expanduser("~/.cache/atlas-tts"))
    ap.add_argument("--threads", type=int, default=4, help="CPU threads for Qwen3-TTS")
    ap.add_argument("--no-asr", action="store_true", help="Skip Whisper-base ASR verification")
    ap.add_argument("--piper", default=os.path.expanduser("~/tts/piper/piper"))
    ap.add_argument("--voice-en", dest="voice_en", default=os.path.expanduser("~/tts/en_US-ryan-high.onnx"))
    ap.add_argument("--voice-es", dest="voice_es", default=os.path.expanduser("~/tts/es_ES-davefx-medium.onnx"))
    ap.add_argument("--only", default="")
    ap.add_argument("--shard", default="", help="Optional shard K/N (0-based K) for multi-process runs")
    ap.add_argument("--skip-existing", action="store_true")
    ap.add_argument("--max-films", type=int, default=3, help="Recycle Qwen worker process every N films to prevent glibc heap fragmentation")
    ap.add_argument("--max-rss-mb", type=int, default=6200, help="Recycle Qwen worker early if RSS exceeds this threshold (MB)")
    ap.add_argument("--_worker", action="store_true", help=argparse.SUPPRESS)
    a = ap.parse_args()

    all_films = films()
    film_ids = list(all_films.keys())
    if a.shard:
        k_str, n_str = a.shard.split("/")
        k, n_sh = int(k_str), int(n_str)
        film_ids = [fid for idx, fid in enumerate(film_ids) if idx % n_sh == k]

    langs = ["es", "en"] if a.lang == "all" else [a.lang]

    # Supervisor mode for Qwen3-TTS: run isolated short-lived child workers so
    # glibc/PyTorch CPU arena fragmentation can NEVER accumulate RAM or swap.
    if a.engine == "qwen" and not a._worker and a.max_films > 0:
        import shutil

        has_systemd_run = shutil.which("systemd-run") is not None
        env = os.environ.copy()
        env["MALLOC_ARENA_MAX"] = "2"
        env["OMP_NUM_THREADS"] = str(max(1, a.threads))
        env["MKL_NUM_THREADS"] = str(max(1, a.threads))

        for lang in langs:
            outdir = ROOT / "android" / "assets" / "vo" / lang
            cues_path = outdir / "cues.json"
            while True:
                cues = json.loads(cues_path.read_text(encoding="utf-8")) if cues_path.exists() else {}
                pending = [
                    fid for fid in film_ids
                    if (not a.only or fid == a.only)
                    and not (
                        (a.skip_existing or not a.only)
                        and (outdir / f"{fid}.ogg").exists()
                        and fid in cues
                        and len(cues[fid]) == len(all_films[fid])
                    )
                ]
                if not pending:
                    total_kb = sum((outdir / f"{fid}.ogg").stat().st_size for fid in cues if (outdir / f"{fid}.ogg").exists()) // 1024
                    print(f"== {lang} complete: {len(cues)} films in cues.json, {total_kb} KB total ==", flush=True)
                    break

                batch_cmd = [
                    sys.executable,
                    str(Path(__file__).resolve()),
                    "--_worker",
                    "--engine", a.engine,
                    "--lang", lang,
                    "--codec", a.codec,
                    "--bitrate", a.bitrate,
                    "--cache-dir", a.cache_dir,
                    "--threads", str(a.threads),
                    "--max-films", str(a.max_films),
                    "--max-rss-mb", str(a.max_rss_mb),
                    "--skip-existing",
                ]
                if a.no_asr:
                    batch_cmd.append("--no-asr")
                if a.only:
                    batch_cmd += ["--only", a.only]
                if a.shard:
                    batch_cmd += ["--shard", a.shard]

                if has_systemd_run:
                    cmd = [
                        "systemd-run", "--user", "--scope", "--quiet",
                        "-p", "MemoryMax=7200M",
                        "-p", "MemorySwapMax=512M",
                        *batch_cmd,
                    ]
                else:
                    cmd = batch_cmd

                print(f"[supervisor] {lang}: {len(pending)} films remaining; launching isolated worker (batch={a.max_films})...", flush=True)
                rc = subprocess.call(cmd, env=env)
                if rc not in (0, 75):
                    if has_systemd_run:
                        # Fallback once without systemd-run if user bus wasn't reachable
                        has_systemd_run = False
                        continue
                    raise RuntimeError(f"Worker exited with status {rc}")
                if a.only:
                    break
        return 0

    cache_dir = Path(a.cache_dir)
    qwen = QwenEngine(cache_dir, a.threads, verify_asr=not a.no_asr) if a.engine == "qwen" else None

    done_in_worker = 0
    for lang in langs:
        outdir = ROOT / "android" / "assets" / "vo" / lang
        outdir.mkdir(parents=True, exist_ok=True)
        cues_path = outdir / "cues.json"
        cues = json.loads(cues_path.read_text(encoding="utf-8")) if cues_path.exists() else {}
        todo = []
        for fid in film_ids:
            pairs = all_films[fid]
            if a.only and fid != a.only:
                continue
            if a.skip_existing and (outdir / f"{fid}.ogg").exists() and fid in cues and len(cues[fid]) == len(pairs):
                continue
            lines = [es if lang == "es" else en for en, es in pairs]
            todo.append((fid, lines))

        print(f"== {lang}: worker processing up to {a.max_films or len(todo)} of {len(todo)} pending films ==", flush=True)
        work_root = cache_dir / "work" / lang
        work_root.mkdir(parents=True, exist_ok=True)

        for f_idx, (fid, lines) in enumerate(todo):
            t_film = time.time()
            f_work = work_root / fid
            f_work.mkdir(parents=True, exist_ok=True)
            wavs = []
            for i, text in enumerate(lines):
                w = f_work / f"{i:02}.wav"
                if a.skip_existing and valid_wav(w):
                    wavs.append(w)
                    continue
                if qwen is not None:
                    qwen.synth_line(text, w, lang, seed_base=f_idx * 31 + i)
                    if a._worker and a.max_rss_mb > 0 and current_rss_mb() > a.max_rss_mb:
                        print(f"  [worker] RSS {current_rss_mb():.0f} MB > {a.max_rss_mb} MB; recycling worker cleanly...", flush=True)
                        os._exit(75)
                else:
                    synth_line_piper(text, w, lang, a)
                wavs.append(w)

            table, dur, sz = mix_film(fid, wavs, outdir, a)
            cur_cues = json.loads(cues_path.read_text(encoding="utf-8")) if cues_path.exists() else {}
            cur_cues[fid] = table
            ordered = {k_id: cur_cues[k_id] for k_id in all_films if k_id in cur_cues}
            tmp_cues = cues_path.with_suffix(f".tmp.{os.getpid()}.json")
            tmp_cues.write_text(json.dumps(ordered, indent=1), encoding="utf-8")
            tmp_cues.replace(cues_path)
            done_in_worker += 1
            print(
                f"  [{lang}] {fid}: {len(lines)} lines, {dur:.1f}s audio, "
                f"{sz // 1024} KB in {time.time() - t_film:.1f}s (RSS {current_rss_mb():.0f} MB)",
                flush=True,
            )
            trim_native_memory()
            if a._worker and a.max_films > 0 and done_in_worker >= a.max_films:
                os._exit(0)

    if a._worker:
        os._exit(0)
    return 0


if __name__ == "__main__":
    sys.exit(main())
