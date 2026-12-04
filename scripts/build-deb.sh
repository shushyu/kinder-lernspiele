#!/usr/bin/env bash
# Baut ein .deb-Paket nach dist/.
#   scripts/build-deb.sh <kinderschreiber|abc-schreiber|walphabet>
# Mit cargo-zigbuild wird gegen glibc 2.31 gebaut (läuft ab Ubuntu 20.04),
# sonst gegen die glibc des Build-Systems.
set -euo pipefail

NAME=${1:?Programmname fehlt}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
TARGET=x86_64-unknown-linux-gnu
GLIBC=${GLIBC:-2.31}
VERSION=$(grep -m1 '^version' "$ROOT/$NAME/Cargo.toml" | cut -d'"' -f2)

cd "$ROOT"
if command -v cargo-zigbuild >/dev/null; then
  cargo zigbuild --release -p "$NAME" --target "$TARGET.$GLIBC"
  BIN="$ROOT/target/$TARGET/release/$NAME"
else
  echo "Hinweis: cargo-zigbuild fehlt – baue gegen die glibc dieses Systems" >&2
  cargo build --release -p "$NAME"
  BIN="$ROOT/target/release/$NAME"
fi

STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
install -Dm755 "$BIN" "$STAGE/usr/bin/$NAME"
install -Dm644 "$NAME/packaging/$NAME.desktop" "$STAGE/usr/share/applications/$NAME.desktop"
install -Dm644 "$NAME/packaging/$NAME.svg" "$STAGE/usr/share/icons/hicolor/scalable/apps/$NAME.svg"
install -Dm644 "$NAME/README.md" "$STAGE/usr/share/doc/$NAME/README.md"
for f in gemeinsam/assets/*.txt "$NAME"/assets/*.txt "$NAME"/assets/*.tsv; do
  [ -f "$f" ] && install -Dm644 "$f" "$STAGE/usr/share/doc/$NAME/$(basename "$f")"
done

mkdir -p "$STAGE/DEBIAN"
SIZE=$(du -sk "$STAGE/usr" | cut -f1)
sed -e "s/@VERSION@/$VERSION/" -e "s/@SIZE@/$SIZE/" "$NAME/packaging/control" > "$STAGE/DEBIAN/control"
install -m755 scripts/postinst "$STAGE/DEBIAN/postinst"
install -m755 scripts/postinst "$STAGE/DEBIAN/postrm"

mkdir -p dist
dpkg-deb --root-owner-group --build "$STAGE" "dist/${NAME}_${VERSION}_amd64.deb"
