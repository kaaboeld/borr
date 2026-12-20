#!/bin/sh
# Build borr-pack and borr-unpack, then install them where the site expects them.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
VERSION=$(tr -d '[:space:]' < "$ROOT/VERSION")
CRATE="$ROOT/borr-desktop"
PATH="${HOME}/.cargo/bin:/usr/local/bin:/opt/homebrew/bin:${PATH}"
export PATH

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo не найден. Установите Rust: https://rustup.rs" >&2
  exit 2
fi

echo "сборка BORR ${VERSION}"
cargo build --manifest-path "$CRATE/Cargo.toml" --release --bin borr-pack --bin borr-unpack

TARGET_DIR=$(cargo metadata --manifest-path "$CRATE/Cargo.toml" --no-deps --format-version 1 \
  | python3 -c "import sys, json; print(json.load(sys.stdin)['target_directory'])")

mkdir -p "$CRATE/release" "$ROOT/site/public/downloads"
cp "$TARGET_DIR/release/borr-pack" "$CRATE/release/borr-pack"
cp "$TARGET_DIR/release/borr-unpack" "$CRATE/release/borr-unpack"
cp "$TARGET_DIR/release/borr-pack" "$ROOT/site/public/downloads/borr-pack"
cp "$TARGET_DIR/release/borr-unpack" "$ROOT/site/public/downloads/borr-unpack"
chmod +x "$CRATE/release/borr-pack" "$CRATE/release/borr-unpack" \
  "$ROOT/site/public/downloads/borr-pack" "$ROOT/site/public/downloads/borr-unpack"

echo "готово:"
echo "  $CRATE/release/borr-pack"
echo "  $CRATE/release/borr-unpack"
"$CRATE/release/borr-pack" --version
"$CRATE/release/borr-unpack" --version
