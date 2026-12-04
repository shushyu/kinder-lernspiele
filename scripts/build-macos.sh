#!/usr/bin/env bash
# Baut ein ZIP mit .app (Intel + Apple Silicon) nach dist/. Läuft nur unter macOS.
#   scripts/build-macos.sh <kinderschreiber|abc-schreiber|walphabet>
# Ohne Apple-Zertifikat, nur Ad-hoc-Signatur (ohne die startet auf Apple Silicon nichts).
# Gatekeeper fragt beim ersten Start nach (siehe LIESMICH.txt im ZIP).
set -euo pipefail

NAME=${1:?Programmname fehlt}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
VERSION=$(grep -m1 '^version' "$NAME/Cargo.toml" | cut -d'"' -f2)
TITLE=$(grep -m1 '^Name=' "$NAME/packaging/$NAME.desktop" | cut -d= -f2)

export MACOSX_DEPLOYMENT_TARGET=11.0
for T in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --locked -p "$NAME" --target "$T"
done

STAGE="dist/stage-macos/$TITLE"
APP="$STAGE/$TITLE.app"
rm -rf "$STAGE"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/Lizenzen"
lipo -create -output "$APP/Contents/MacOS/$NAME" \
  "target/aarch64-apple-darwin/release/$NAME" "target/x86_64-apple-darwin/release/$NAME"
cp "$NAME/packaging/$NAME.icns" "$APP/Contents/Resources/"
cp LICENSE "$APP/Contents/Resources/Lizenzen/LICENSE.txt"
# Lizenzen: Schrift (gemeinsam) und ggf. eigene des Programms
for f in gemeinsam/assets/*.txt "$NAME"/assets/*.txt; do
  [ -f "$f" ] && cp "$f" "$APP/Contents/Resources/Lizenzen/"
done
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$TITLE</string>
  <key>CFBundleDisplayName</key><string>$TITLE</string>
  <key>CFBundleIdentifier</key><string>io.github.shushyu.$NAME</string>
  <key>CFBundleExecutable</key><string>$NAME</string>
  <key>CFBundleIconFile</key><string>$NAME</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleDevelopmentRegion</key><string>de</string>
  <key>LSMinimumSystemVersion</key><string>$MACOSX_DEPLOYMENT_TARGET</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.education</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
plutil -lint "$APP/Contents/Info.plist"
codesign --force --sign - "$APP"
codesign --verify --strict "$APP"
cp scripts/LIESMICH-macos.txt "$STAGE/LIESMICH.txt"

OUT="dist/${NAME}_${VERSION}_macos_universal.zip"
rm -f "$OUT"
ditto -c -k --keepParent "$STAGE" "$OUT"
rm -rf dist/stage-macos
