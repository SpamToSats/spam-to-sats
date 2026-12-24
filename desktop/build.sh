#!/usr/bin/env bash
# Build standalone desktop packages for Spam to Sats into out/desktop/.
#
# Usage:
#   bash desktop/build.sh              # build Linux + Windows (if MinGW or Zig is available)
#   bash desktop/build.sh --linux      # build Linux x86_64 only
#   bash desktop/build.sh --windows    # build Windows x86_64 only
#
# Optional environment variables:
#   ATLAS_ZIG=/path/to/zig             # enables glibc 2.28 Linux linking + zero-MinGW Windows cross-build
#   ATLAS_FEATURES=no_donations        # build without the in-game donation screen
set -euo pipefail

here="$(cd -- "$(dirname -- "$0")" && pwd)"
root="$(cd -- "$here/.." && pwd)"
cd "$root"

[[ -f "${CARGO_HOME:-$HOME/.cargo}/env" ]] && source "${CARGO_HOME:-$HOME/.cargo}/env"

MODE="${1:---all}"
case "$MODE" in
  --all|--linux|--windows) ;;
  *) echo "usage: bash desktop/build.sh [--all|--linux|--windows]" >&2; exit 2 ;;
esac

VERSION="$(sed -n 's/^version = "\([^"]*\)".*/\1/p' Cargo.toml | head -1)"
OUT="$root/out/desktop"
TOOLS="$OUT/.zig-wrappers"
mkdir -p "$OUT"

ZIG_BIN="${ATLAS_ZIG:-}"
if [[ -z "$ZIG_BIN" ]] && command -v zig >/dev/null 2>&1; then
  ZIG_BIN="$(command -v zig)"
fi

echo "== 1/4 simulation core (wasm)"
rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true
(cd core && cargo build --release --target wasm32-unknown-unknown --features host_hash)
cp core/target/wasm32-unknown-unknown/release/atlas_core.wasm android/assets/core.wasm

FEAT_ARGS=()
if [[ -n "${ATLAS_FEATURES:-}" ]]; then
  FEAT_ARGS=(--features "$ATLAS_FEATURES")
fi

prepare_zig_wrappers() {
  mkdir -p "$TOOLS/bin"
  cat > "$TOOLS/bin/x86_64-w64-mingw32-dlltool" <<EOF
#!/bin/sh
if command -v llvm-dlltool >/dev/null 2>&1; then exec llvm-dlltool "\$@"; fi
if [ -x /usr/lib/llvm-21/bin/llvm-dlltool ]; then exec /usr/lib/llvm-21/bin/llvm-dlltool "\$@"; fi
if [ -x /usr/lib/llvm-18/bin/llvm-dlltool ]; then exec /usr/lib/llvm-18/bin/llvm-dlltool "\$@"; fi
exec "$ZIG_BIN" dlltool "\$@"
EOF
  chmod +x "$TOOLS/bin/x86_64-w64-mingw32-dlltool"

  cat > "$TOOLS/bin/x86_64-w64-mingw32-ar" <<EOF
#!/bin/sh
exec "$ZIG_BIN" ar "\$@"
EOF
  chmod +x "$TOOLS/bin/x86_64-w64-mingw32-ar"

  cat > "$TOOLS/linux-gnu228-cc" <<EOF
#!/usr/bin/env python3
import os, sys
ZIG = "$ZIG_BIN"
DROP = {"-Wl,-Bsymbolic-functions"}
def filt(a):
    if a in DROP: return None
    return a
out = [x for x in (filt(a) for a in sys.argv[1:]) if x is not None]
os.execv(ZIG, [ZIG, "cc", "-target", "x86_64-linux-gnu.2.28", "-Wl,--allow-shlib-undefined"] + out)
EOF
  chmod +x "$TOOLS/linux-gnu228-cc"

  cat > "$TOOLS/windows-gnu-cc" <<EOF
#!/usr/bin/env python3
import os, sys
ZIG = "$ZIG_BIN"
DROP = {
    "-fno-use-linker-plugin", "-nodefaultlibs", "-lgcc_eh", "-lgcc",
    "-l:libpthread.a", "-lmsvcrt", "-lmingwex", "-lmingw32", "-Wl,-O1",
    "-Wl,--nxcompat", "-Wl,--dynamicbase", "-Wl,--high-entropy-va",
    "-Wl,--large-address-aware", "-Wl,--disable-auto-image-base",
    "-Wl,-Bstatic", "-Wl,-Bdynamic",
}
def filt(a):
    if a in DROP: return None
    if a.startswith("-Wl,") and a.endswith(".def"): return a[4:]
    if a.endswith(("dllcrt2.o", "crt2.o", "rsbegin.o", "rsend.o")): return None
    if "libcompiler_builtins-" in os.path.basename(a) and a.endswith(".rlib"): return None
    return a
out = []
for a in sys.argv[1:]:
    if a.startswith("@"):
        rsp = a[1:]
        with open(rsp, "r", encoding="utf-8") as f:
            lines = [l.strip().strip('"') for l in f if l.strip()]
        kept = [x for x in (filt(l) for l in lines) if x is not None]
        nrsp = rsp + ".zig"
        with open(nrsp, "w", encoding="utf-8") as f:
            for l in kept:
                f.write('"' + l.replace("\\\\", "\\\\\\\\").replace('"', '\\\\"') + '"\n')
        out.append("@" + nrsp)
    else:
        fa = filt(a)
        if fa is not None: out.append(fa)
os.execv(ZIG, [ZIG, "cc", "-target", "x86_64-windows-gnu", "-Wno-dll-attribute-on-redeclaration"] + out + ["-lunwind"])
EOF
  chmod +x "$TOOLS/windows-gnu-cc"
}

if [[ -n "$ZIG_BIN" ]]; then
  prepare_zig_wrappers
fi

write_readme_txt() {
  local dst="$1" exe="$2"
  cat > "$dst" <<EOF
Spam to Sats v$VERSION
======================

A playable history of Bitcoin, from anti-spam email stamps (Hashcash, 1997)
to proof of work, mining and consensus (2026).

100% offline, single-file executable — all fonts, sound effects, music and
English/Spanish voice narrations are built into $exe.

Controls:
  - Mouse / Touch : Click or tap controls, drag or mouse-wheel to scroll,
                    drag sideways to scrub short films and block chains.
  - F11 / Alt+Enter : Toggle full screen.
  - Escape / Backspace : Back / close popup or film.
  - Tab / Shift+Tab / Enter / Space : Keyboard control navigation.

Saves:
  - Linux   : ~/.local/share/spam-to-sats/ (or ./saves/ next to binary for portable mode)
  - Windows : %APPDATA%\\SpamToSats\\ (or .\\saves\\ next to Spam-to-Sats.exe for portable mode)

Source code (MIT) & updates: https://github.com/SpamToSats/spam-to-sats
Play in browser:             https://spamtosats.com
EOF
}

if [[ "$MODE" == "--all" || "$MODE" == "--linux" ]]; then
  echo "== 2/4 Linux x86_64 standalone binary"
  if [[ -n "$ZIG_BIN" ]]; then
    CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER="$TOOLS/linux-gnu228-cc" \
      cargo build --release --manifest-path desktop/Cargo.toml --target x86_64-unknown-linux-gnu "${FEAT_ARGS[@]}"
    LINUX_BIN="desktop/target/x86_64-unknown-linux-gnu/release/spam-to-sats"
  else
    cargo build --release --manifest-path desktop/Cargo.toml "${FEAT_ARGS[@]}"
    LINUX_BIN="desktop/target/release/spam-to-sats"
  fi
  "$LINUX_BIN" --headless-test "$OUT/smoke"
  STAGE_L="$OUT/Spam-to-Sats-$VERSION-linux-x86_64"
  rm -rf "$STAGE_L" && mkdir -p "$STAGE_L"
  cp "$LINUX_BIN" "$STAGE_L/spam-to-sats"
  chmod +x "$STAGE_L/spam-to-sats"
  cp LICENSE "$STAGE_L/LICENSE.txt"
  write_readme_txt "$STAGE_L/README.txt" "spam-to-sats"
  TAR_DST="$OUT/Spam-to-Sats-$VERSION-linux-x86_64.tar.gz"
  rm -f "$TAR_DST"
  (cd "$OUT" && tar -czf "$TAR_DST" "Spam-to-Sats-$VERSION-linux-x86_64")
  rm -rf "$STAGE_L"
fi

if [[ "$MODE" == "--all" || "$MODE" == "--windows" ]]; then
  echo "== 3/4 Windows x86_64 standalone .exe"
  rustup target add x86_64-pc-windows-gnu >/dev/null 2>&1 || true
  if command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
    cargo build --release --manifest-path desktop/Cargo.toml --target x86_64-pc-windows-gnu "${FEAT_ARGS[@]}"
  elif [[ -n "$ZIG_BIN" ]]; then
    PATH="$TOOLS/bin:$PATH" \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$TOOLS/windows-gnu-cc" \
      cargo build --release --manifest-path desktop/Cargo.toml --target x86_64-pc-windows-gnu "${FEAT_ARGS[@]}"
  else
    echo "error: Windows cross-build from Linux needs either x86_64-w64-mingw32-gcc (mingw-w64) or zig (set ATLAS_ZIG=/path/to/zig)" >&2
    exit 1
  fi
  WIN_BIN="desktop/target/x86_64-pc-windows-gnu/release/spam-to-sats.exe"
  STAGE_W="$OUT/Spam-to-Sats-$VERSION-windows-x86_64"
  rm -rf "$STAGE_W" && mkdir -p "$STAGE_W"
  cp "$WIN_BIN" "$STAGE_W/Spam-to-Sats.exe"
  cp LICENSE "$STAGE_W/LICENSE.txt"
  write_readme_txt "$STAGE_W/README.txt" "Spam-to-Sats.exe"
  ZIP_DST="$OUT/Spam-to-Sats-$VERSION-windows-x86_64.zip"
  rm -f "$ZIP_DST"
  (cd "$OUT" && zip -qr "$ZIP_DST" "Spam-to-Sats-$VERSION-windows-x86_64")
  rm -rf "$STAGE_W"
fi

rm -rf "$TOOLS" "$OUT/smoke"
echo "== 4/4 packages ready in $OUT"
(cd "$OUT" && sha256sum Spam-to-Sats-* > SHA256SUMS-desktop.txt && cat SHA256SUMS-desktop.txt && ls -lh Spam-to-Sats-*)
