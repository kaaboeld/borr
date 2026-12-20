#!/bin/sh
# Build a git release: bump version, update CHANGELOG, compile, tag, pack dist/.
#
# Usage:
#   scripts/release.sh patch
#   scripts/release.sh minor
#   scripts/release.sh major
#   scripts/release.sh 1.2.3
#   scripts/release.sh patch --dry-run
#   scripts/release.sh patch --push
#   scripts/release.sh patch --github
set -eu

ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
PATH="${HOME}/.cargo/bin:/usr/local/bin:/opt/homebrew/bin:${PATH}"
export PATH

DRY_RUN=0
DO_PUSH=0
DO_GITHUB=0
BUMP=""

usage() {
  cat <<'EOF'
scripts/release.sh <patch|minor|major|X.Y.Z> [--dry-run] [--push] [--github]

Собирает git-релиз:
  1. поднимает VERSION, Cargo.toml и site/package.json
  2. переносит Unreleased в CHANGELOG.md и дописывает коммиты с прошлого тега
  3. собирает borr-pack и borr-unpack
  4. создаёт коммит и тег vX.Y.Z
  5. кладёт архив и SHA256SUMS в dist/
EOF
}

while [ $# -gt 0 ]; do
  case "$1" in
    -h|--help)
      usage
      exit 0
      ;;
    --dry-run)
      DRY_RUN=1
      ;;
    --push)
      DO_PUSH=1
      ;;
    --github)
      DO_GITHUB=1
      ;;
    patch|minor|major)
      BUMP=$1
      ;;
    *)
      if printf '%s' "$1" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'; then
        BUMP=$1
      else
        echo "неизвестный аргумент: $1" >&2
        usage >&2
        exit 2
      fi
      ;;
  esac
  shift
done

if [ -z "$BUMP" ]; then
  usage >&2
  exit 2
fi

if [ ! -f "$ROOT/VERSION" ]; then
  echo "нет файла VERSION" >&2
  exit 2
fi

CURRENT=$(tr -d '[:space:]' < "$ROOT/VERSION")
if ! printf '%s' "$CURRENT" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'; then
  echo "VERSION должен быть X.Y.Z, сейчас: $CURRENT" >&2
  exit 2
fi

next_version() {
  current=$1
  bump=$2
  major=${current%%.*}
  rest=${current#*.}
  minor=${rest%%.*}
  patch=${rest#*.}
  case "$bump" in
    major) echo "$((major + 1)).0.0" ;;
    minor) echo "${major}.$((minor + 1)).0" ;;
    patch) echo "${major}.${minor}.$((patch + 1))" ;;
    *) echo "$bump" ;;
  esac
}

NEXT=$(next_version "$CURRENT" "$BUMP")
TODAY=$(date +%Y-%m-%d)
TAG="v$NEXT"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "текущая версия: $CURRENT"
  echo "следующая версия: $NEXT"
  echo "тег: $TAG"
  echo "дата: $TODAY"
  echo "dry-run: файлы, git и dist не меняются"
  exit 0
fi

if ! command -v git >/dev/null 2>&1; then
  echo "git не найден" >&2
  exit 2
fi

if ! git -C "$ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "каталог ещё не git-репозиторий. Сначала: git init" >&2
  exit 2
fi

if [ -n "$(git -C "$ROOT" status --porcelain)" ]; then
  echo "рабочее дерево не чистое. Закоммитьте или уберите изменения перед релизом." >&2
  git -C "$ROOT" status --short >&2
  exit 2
fi

if git -C "$ROOT" rev-parse "$TAG" >/dev/null 2>&1; then
  echo "тег $TAG уже существует" >&2
  exit 2
fi

python3 - "$ROOT" "$CURRENT" "$NEXT" "$TODAY" <<'PY'
import pathlib, re, sys

root = pathlib.Path(sys.argv[1])
current, nxt, today = sys.argv[2], sys.argv[3], sys.argv[4]

(root / "VERSION").write_text(nxt + "\n", encoding="utf-8")

cargo = root / "borr-desktop" / "Cargo.toml"
text = cargo.read_text(encoding="utf-8")
text, n = re.subn(r'(?m)^version = "[^"]+"', f'version = "{nxt}"', text, count=1)
if n != 1:
    raise SystemExit("не удалось обновить version в Cargo.toml")
cargo.write_text(text, encoding="utf-8")

pkg_path = root / "site" / "package.json"
pkg = pkg_path.read_text(encoding="utf-8")
pkg, n = re.subn(r'"version":\s*"[^"]+"', f'"version": "{nxt}"', pkg, count=1)
if n != 1:
    raise SystemExit("не удалось обновить version в site/package.json")
pkg_path.write_text(pkg, encoding="utf-8")

changelog = root / "CHANGELOG.md"
body = changelog.read_text(encoding="utf-8")
unreleased = "## [Unreleased]"
if unreleased not in body:
    raise SystemExit("в CHANGELOG.md нет секции [Unreleased]")

# Collect commit subjects since the previous tag, if git history exists.
notes = []
try:
    import subprocess
    last = subprocess.run(
        ["git", "-C", str(root), "describe", "--tags", "--abbrev=0"],
        check=False, capture_output=True, text=True,
    )
    range_spec = f"{last.stdout.strip()}..HEAD" if last.returncode == 0 and last.stdout.strip() else "HEAD"
    log = subprocess.run(
        ["git", "-C", str(root), "log", range_spec, "--pretty=format:%s"],
        check=False, capture_output=True, text=True,
    )
    for line in log.stdout.splitlines():
        subject = line.strip()
        if subject and not subject.startswith("Release "):
            notes.append(f"- {subject}")
except Exception:
    notes = []

head, tail = body.split(unreleased, 1)
# tail starts after the Unreleased heading; keep its body until the next version heading
rest = tail.lstrip("\n")
next_heading = re.search(r"(?m)^## \[", rest)
unreleased_body = rest[: next_heading.start()] if next_heading else rest
after = rest[next_heading.start() :] if next_heading else ""

section_lines = [f"## [{nxt}] - {today}", ""]
cleaned = unreleased_body.strip()
if cleaned:
    section_lines.append(cleaned)
    section_lines.append("")
if notes:
    if "### Changed" not in cleaned and "### Added" not in cleaned and "### Fixed" not in cleaned:
        section_lines.append("### Changed")
        section_lines.append("")
    section_lines.extend(notes)
    section_lines.append("")

new_body = (
    head
    + unreleased
    + "\n\n"
    + "\n".join(section_lines).rstrip()
    + "\n\n"
    + after.lstrip("\n")
)
changelog.write_text(new_body.rstrip() + "\n", encoding="utf-8")
PY

"$ROOT/scripts/build.sh"

# Keep Cargo.lock version in sync after the crate version change.
cargo update --manifest-path "$ROOT/borr-desktop/Cargo.toml" --package borr --precise "$NEXT" >/dev/null 2>&1 || true
# cargo update --precise may fail for a path package; rewrite the lock version directly.
python3 - "$ROOT/borr-desktop/Cargo.lock" "$NEXT" <<'PY'
import pathlib, re, sys
path = pathlib.Path(sys.argv[1])
nxt = sys.argv[2]
text = path.read_text(encoding="utf-8")
text, n = re.subn(
    r'(name = "borr"\nversion = ")[^"]+(")',
    rf'\g<1>{nxt}\2',
    text,
    count=1,
)
if n != 1:
    raise SystemExit("не удалось обновить version в Cargo.lock")
path.write_text(text, encoding="utf-8")
PY

DIST="$ROOT/dist"
STAGE="$DIST/borr-$NEXT"
ARCHIVE="$DIST/borr-$NEXT-$(uname -s | tr '[:upper:]' '[:lower:]')-$(uname -m).tar.gz"
rm -rf "$STAGE"
mkdir -p "$STAGE"
cp "$ROOT/borr-desktop/release/borr-pack" "$STAGE/borr-pack"
cp "$ROOT/borr-desktop/release/borr-unpack" "$STAGE/borr-unpack"
cp "$ROOT/README.md" "$STAGE/README.md"
cp "$ROOT/CHANGELOG.md" "$STAGE/CHANGELOG.md"
cp "$ROOT/VERSION" "$STAGE/VERSION"
tar -C "$DIST" -czf "$ARCHIVE" "borr-$NEXT"
(
  cd "$DIST"
  shasum -a 256 "$(basename "$ARCHIVE")" > SHA256SUMS
)

git -C "$ROOT" add VERSION CHANGELOG.md borr-desktop/Cargo.toml borr-desktop/Cargo.lock site/package.json
git -C "$ROOT" commit -m "$(cat <<EOF
Release $NEXT

EOF
)"
git -C "$ROOT" tag -a "$TAG" -m "BORR $NEXT"

if [ "$DO_PUSH" -eq 1 ]; then
  git -C "$ROOT" push
  git -C "$ROOT" push origin "$TAG"
fi

if [ "$DO_GITHUB" -eq 1 ]; then
  if ! command -v gh >/dev/null 2>&1; then
    echo "gh не найден, GitHub Release не создан" >&2
    exit 2
  fi
  NOTES=$(python3 - "$ROOT/CHANGELOG.md" "$NEXT" <<'PY'
import pathlib, re, sys
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
ver = sys.argv[2]
match = re.search(rf"(?ms)^## \[{re.escape(ver)}\].*?(?=^## \[|\Z)", text)
print(match.group(0).strip() if match else f"BORR {ver}")
PY
)
  gh release create "$TAG" "$ARCHIVE" "$DIST/SHA256SUMS" --title "BORR $NEXT" --notes "$NOTES"
fi

echo "релиз $NEXT готов"
echo "  тег: $TAG"
echo "  архив: $ARCHIVE"
echo "  суммы: $DIST/SHA256SUMS"
