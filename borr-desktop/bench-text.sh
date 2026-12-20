#!/bin/sh
# Manual text bench. Not part of cargo build or cargo test.
# Full corpora: ./bench-text.sh
# 2 MB chunk:   ./bench-text.sh chunk
# One file:     ./bench-text.sh one <src> <name>
set -eu
cd "$(dirname "$0")"
ROOT=$(pwd)

CORPUS=${CORPUS:-/tmp/corpora/silesia}
CHUNK=${CHUNK:-/tmp/text-chunk/freq-2mb}
TEXT=${TEXT:-/tmp/corpora/silesia/dickens}
OUT=${OUT:-/tmp/text-bench-fast}
KEY=${KEY:-textbench}
PACK=$ROOT/release/borr-pack
UNPACK=$ROOT/release/borr-unpack
JOBS=${JOBS:-$(sysctl -n hw.ncpu 2>/dev/null || echo 4)}

if [ ! -x "$PACK" ] || [ ! -x "$UNPACK" ]; then
  echo "сначала: scripts/build.sh" >&2
  exit 2
fi

pack_one() {
  src=$1
  name=$2
  dest="$OUT/$name.borr"
  if [ ! -f "$src" ]; then
    echo "нет файла $src" >&2
    exit 2
  fi
  rm -f "$dest"
  timeout 3600s "$PACK" "$src" --key "$KEY" --out "$dest"
  restored="$OUT/$name-out"
  rm -rf "$restored"
  mkdir -p "$restored"
  timeout 3600s "$UNPACK" "$dest" --key "$KEY" --out "$restored" >/dev/null
  if cmp -s "$src" "$restored/$name"; then
    echo "$name raw=$(wc -c < "$src" | tr -d ' ') borr=$(wc -c < "$dest" | tr -d ' ') roundtrip_ok"
  else
    echo "$name roundtrip_bad" >&2
    exit 1
  fi
}

mkdir -p "$OUT"

if [ "${1:-}" = "one" ]; then
  pack_one "$2" "$3"
  exit 0
fi

if [ "${1:-}" = "chunk" ]; then
  if [ ! -f "$TEXT" ]; then
    echo "нет файла $TEXT" >&2
    exit 2
  fi
  mkdir -p "$(dirname "$CHUNK")"
  head -c 2097152 "$TEXT" > "$CHUNK"
  pack_one "$CHUNK" freq-2mb
  exit 0
fi

# One 2 MB text chunk. JOBS defaults to core count.
if [ ! -f "$TEXT" ]; then
  echo "нет файла $TEXT" >&2
  exit 2
fi
mkdir -p "$(dirname "$CHUNK")"
head -c 2097152 "$TEXT" > "$CHUNK"
printf '%s %s\n' \
  "$CHUNK" freq-2mb \
| xargs -P "$JOBS" -n 2 "$ROOT/bench-text.sh" one
