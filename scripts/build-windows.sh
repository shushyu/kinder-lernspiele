#!/usr/bin/env bash
# Baut ein ZIP mit .exe nach dist/. Läuft unter Windows (Git Bash, MSVC-Toolchain, 7z).
#   scripts/build-windows.sh <kinderschreiber|abc-schreiber|walphabet>
# Nicht signiert: SmartScreen warnt beim ersten Start (siehe LIESMICH.txt im ZIP).
set -euo pipefail

NAME=${1:?Programmname fehlt}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
TARGET=x86_64-pc-windows-msvc
cd "$ROOT"
VERSION=$(grep -m1 '^version' "$NAME/Cargo.toml" | cut -d'"' -f2)
TITLE=$(grep -m1 '^Name=' "$NAME/packaging/$NAME.desktop" | cut -d= -f2)

# crt-static: läuft ohne „Visual C++ Redistributable“
export CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS="-C target-feature=+crt-static"
cargo build --release --locked -p "$NAME" --target "$TARGET"

STAGE="dist/stage-windows/$TITLE"
rm -rf "$STAGE"
mkdir -p "$STAGE/Lizenzen"
cp "target/$TARGET/release/$NAME.exe" "$STAGE/$TITLE.exe"
cp scripts/LIESMICH-windows.txt "$STAGE/LIESMICH.txt"
cp LICENSE "$STAGE/Lizenzen/LICENSE.txt"
# Lizenzen: Schrift (gemeinsam) und ggf. eigene des Programms
for f in gemeinsam/assets/*.txt "$NAME"/assets/*.txt; do
  [ -f "$f" ] && cp "$f" "$STAGE/Lizenzen/"
done

OUT="dist/${NAME}_${VERSION}_windows_x64.zip"
rm -f "$OUT"
(cd dist/stage-windows && 7z a -tzip "../../$OUT" "$TITLE")
rm -rf dist/stage-windows
