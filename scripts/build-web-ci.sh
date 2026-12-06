#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
STAGE_DIR="$ROOT_DIR/.dist-next"
trap 'rm -rf "$STAGE_DIR"' EXIT
WASM_TARGET="wasm32-unknown-unknown"
WASM_ARTIFACT="$ROOT_DIR/target/$WASM_TARGET/release/waking_the_kingdom.wasm"

cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --lib --target "$WASM_TARGET" --release

RUNE_FONTS_DIR="$(find "$HOME/.cargo/git/checkouts" -path "*ab1a2a6*/crates/rune/assets/web/first" -type d | head -n 1)"
if [ -z "$RUNE_FONTS_DIR" ]; then
  echo "Rune web fonts directory not found in cargo git checkouts" >&2
  exit 1
fi

wasm-bindgen "$WASM_ARTIFACT" \
  --target web \
  --out-dir "$STAGE_DIR" \
  --out-name "game" \
  --remove-name-section

for face in Inter-Regular.ttf Inter-Medium.ttf Inter-SemiBold.ttf; do
  cp -f "$RUNE_FONTS_DIR/$face" "$STAGE_DIR/$face"
done

cp -f "$ROOT_DIR/index.html" "$STAGE_DIR/index.html"
cp -f "$ROOT_DIR/manifest.webmanifest" "$STAGE_DIR/manifest.webmanifest"

rm -rf "$STAGE_DIR/assets"
mkdir -p "$STAGE_DIR/assets"
cp -r "$ROOT_DIR/assets/images" "$STAGE_DIR/assets/images"
cp -r "$ROOT_DIR/assets/audio" "$STAGE_DIR/assets/audio"
cp -r "$ROOT_DIR/assets/fonts" "$STAGE_DIR/assets/fonts"

rm -rf "$DIST_DIR"
mkdir -p "$DIST_DIR"
cp -a "$STAGE_DIR"/. "$DIST_DIR"/

echo "Built CI web bundle in $DIST_DIR"
