#!/usr/bin/env python3
"""Set the output gain of the narration without encoding it again.

At 20 kbit/s the Opus encoder overshoots the level it was given, so a film
normalised to a true peak of -2 dB can decode a little above full scale and
clip. An Ogg Opus file carries an "output gain" in its first header that every
decoder applies before it clips, so lowering it there costs no quality.

Usage:
  python3 tools/vo_gain.py            # -1 dB on every android/assets/vo/<lang>/*.ogg
  python3 tools/vo_gain.py --db -1.5 android/assets/vo/es/postage.ogg

Run it after tools/narrate.py. It sets the gain, it does not add to it, so
running it twice changes nothing.
"""
import argparse
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def _crc_table():
    table = []
    for i in range(256):
        r = i << 24
        for _ in range(8):
            r = ((r << 1) ^ 0x04C11DB7) if r & 0x80000000 else (r << 1)
        table.append(r & 0xFFFFFFFF)
    return table


CRC = _crc_table()


def ogg_crc(page: bytes) -> int:
    crc = 0
    for b in page:
        crc = ((crc << 8) & 0xFFFFFFFF) ^ CRC[((crc >> 24) & 0xFF) ^ b]
    return crc


def set_gain(path: Path, db: float) -> bool:
    """Write `db` into the OpusHead of `path`. Returns whether the file changed."""
    data = bytearray(path.read_bytes())
    if data[:4] != b"OggS" or len(data) < 28:
        raise ValueError(f"{path}: not an Ogg file")
    segments = data[26]
    body = 27 + segments
    size = body + sum(data[27:body])
    head = data[body:size]
    if head[:8] != b"OpusHead" or len(head) < 19:
        raise ValueError(f"{path}: the first page is not an Opus header")
    q8 = round(db * 256)
    if not -32768 <= q8 <= 32767:
        raise ValueError("gain out of range")
    if struct.unpack_from("<h", data, body + 16)[0] == q8:
        return False
    struct.pack_into("<h", data, body + 16, q8)
    data[22:26] = b"\0\0\0\0"
    struct.pack_into("<I", data, 22, ogg_crc(bytes(data[:size])))
    path.write_bytes(data)
    return True


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--db", type=float, default=-1.0, help="output gain in dB (default: -1)")
    ap.add_argument("files", nargs="*", type=Path, help="default: every narration file")
    a = ap.parse_args()
    files = a.files or sorted((ROOT / "android" / "assets" / "vo").glob("*/*.ogg"))
    if not files:
        sys.exit("no narration files found")
    changed = sum(set_gain(f, a.db) for f in files)
    print(f"{changed} of {len(files)} files set to {a.db:+.2f} dB")


if __name__ == "__main__":
    main()
