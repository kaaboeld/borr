#!/bin/sh
# Compatibility wrapper. The official build lives in scripts/build.sh.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
exec "$ROOT/scripts/build.sh"
