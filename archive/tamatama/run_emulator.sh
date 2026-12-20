#!/bin/zsh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ARDENS="${HOME}/Applications/Ardens.app/Contents/MacOS/Ardens"
HEX="$ROOT/build/TamaTama.ino.hex"
FX="$ROOT/TamaTama/fxdata/fxdata.bin"
SAVE="$ROOT/TamaTama/fxdata/fxdata-save.bin"

if [[ ! -x "$ARDENS" ]]; then
  echo "Ardens not found at $ARDENS" >&2
  exit 1
fi
if [[ ! -f "$HEX" ]]; then
  echo "Missing $HEX — compile first:" >&2
  echo "  arduino-cli compile --fqbn arduboy-homemade:avr:arduboy-fxc --output-dir build TamaTama" >&2
  exit 1
fi

exec "$ARDENS" --fxport mini --file "$HEX" --file "$FX" --save "$SAVE" z=1 size=960x600 "$@"
