#!/bin/sh
# Build the CLI binary and the macOS desktop app.
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
VERSION=$(tr -d '[:space:]' < "$ROOT/VERSION")
CRATE="$ROOT/borr-desktop"
MACOS="$CRATE/macos"
PATH="${HOME}/.cargo/bin:/usr/local/bin:/opt/homebrew/bin:${PATH}"
export PATH

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo не найден. Установите Rust: https://rustup.rs" >&2
  exit 2
fi
if ! command -v swiftc >/dev/null 2>&1; then
  echo "swiftc не найден. Нужны инструменты Xcode для десктоп-приложения." >&2
  exit 2
fi

echo "сборка BORR ${VERSION}"
cargo build --manifest-path "$CRATE/Cargo.toml" --release --bin borr

TARGET_DIR=$(cargo metadata --manifest-path "$CRATE/Cargo.toml" --no-deps --format-version 1 \
  | python3 -c "import sys, json; print(json.load(sys.stdin)['target_directory'])")

mkdir -p "$CRATE/release"
cp "$TARGET_DIR/release/borr" "$CRATE/release/borr"
chmod +x "$CRATE/release/borr"

APP="$CRATE/release/BORR.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
python3 - "$MACOS/Info.plist" "$APP/Contents/Info.plist" "$VERSION" <<'PY'
import pathlib, sys
src, dest, version = sys.argv[1], sys.argv[2], sys.argv[3]
text = pathlib.Path(src).read_text(encoding="utf-8").replace("VERSION_PLACEHOLDER", version)
pathlib.Path(dest).write_text(text, encoding="utf-8")
PY
swiftc -O -o "$APP/Contents/MacOS/BORR" "$MACOS/BORR.swift" -framework AppKit
cp "$CRATE/release/borr" "$APP/Contents/Resources/borr"
chmod +x "$APP/Contents/MacOS/BORR" "$APP/Contents/Resources/borr"
if command -v codesign >/dev/null 2>&1; then
  codesign --force --deep -s - "$APP" >/dev/null
fi

if [ -d "$ROOT/../site" ]; then
  mkdir -p "$ROOT/../site/bin"
  cp "$CRATE/release/borr" "$ROOT/../site/bin/borr"
  chmod +x "$ROOT/../site/bin/borr"
fi

echo "готово:"
echo "  $CRATE/release/borr"
echo "  $APP"
"$CRATE/release/borr" --version
