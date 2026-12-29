#!/usr/bin/env bash
# Build Spam to Sats as an Android App Bundle (.aab) for Google Play, signed
# with the upload key. Runs build.sh first (same native library and dex as
# the APK, without donations), then repackages them as a bundle.
#
# Needs, besides what build.sh needs:
#   - aapt2 from build-tools 35 (ATLAS_AAPT2)
#   - bundletool-all.jar from github.com/google/bundletool (ATLAS_BUNDLETOOL)
#   - jarsigner (any JDK 17+)
set -euo pipefail
here="$(cd -- "$(dirname -- "$0")" && pwd)"
cd "$here"

SDK="${ATLAS_SDK:-$HOME/android}"
JAR_LINK="${ATLAS_JAR_JAVAC:-$SDK/android-35/android.jar}"
AAPT2="${ATLAS_AAPT2:-$SDK/android-15/aapt2}"
BUNDLETOOL="${ATLAS_BUNDLETOOL:-$SDK/bundletool.jar}"
KEYDIR="${ATLAS_KEYDIR:-$here/../hash-atlas-2-keys}"
KEY="$KEYDIR/hash-atlas-2.jks"; PASS="$KEYDIR/password"
VERSION="$(sed -n 's/.*android:versionName="\([^"]*\)".*/\1/p' android/AndroidManifest.xml)"
OUT="$here/out"
B="$OUT/bundle"

# The bundle must be signed with the same upload key every time: never create one here.
[[ -f "$KEY" && -f "$PASS" ]] || { echo "upload key not found in $KEYDIR" >&2; exit 1; }

bash "$here/build.sh"

echo "== bundle 1/3 resources (proto format)"
rm -rf "$B"; mkdir -p "$B/base"
"$AAPT2" compile --dir android/res -o "$B/res.zip"
"$AAPT2" link --proto-format -o "$B/linked.apk" -I "$JAR_LINK" \
  --manifest android/AndroidManifest.xml -A android/assets --auto-add-overlay "$B/res.zip"

echo "== bundle 2/3 base module"
(cd "$B/base" && unzip -q ../linked.apk)
mkdir -p "$B/base/manifest" "$B/base/dex" "$B/base/lib/arm64-v8a"
mv "$B/base/AndroidManifest.xml" "$B/base/manifest/"
cp "$OUT/stage/dex/classes.dex" "$B/base/dex/"
cp target/aarch64-linux-android/release/libhash_atlas.so "$B/base/lib/arm64-v8a/"
(cd "$B/base" && zip -qr ../base.zip .)
# Sounds, music and narration are opened straight from the package: keep them uncompressed.
cat > "$B/BundleConfig.json" <<'EOF'
{"compression": {"uncompressedGlob": ["assets/**/*.ogg", "assets/**/*.wav", "assets/**/*.m4a"]}}
EOF

echo "== bundle 3/3 build and sign"
DST="$OUT/Spam-to-Sats-$VERSION.aab"
java -jar "$BUNDLETOOL" build-bundle --modules="$B/base.zip" --config="$B/BundleConfig.json" --output="$DST" --overwrite
java -jar "$BUNDLETOOL" validate --bundle="$DST" >/dev/null
jarsigner -keystore "$KEY" -storepass:file "$PASS" -sigalg SHA256withRSA -digestalg SHA-256 "$DST" atlas2 >/dev/null
jarsigner -verify "$DST" | tail -1
ls -la "$DST"; sha256sum "$DST"
