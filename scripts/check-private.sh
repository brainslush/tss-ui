#!/usr/bin/env bash
# Fails when a word from the git-ignored .private-words file appears in the tree or in a
# commit message. One word per line, case-insensitive; lines starting with # are comments.
# Without the file (a fresh clone) the check is skipped.
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
list=.private-words
if [ ! -f "$list" ]; then
  echo "skipped: no .private-words"
  exit 0
fi
words="$(mktemp)"
trap 'rm -f "$words"' EXIT
grep -v -e '^[[:space:]]*#' -e '^[[:space:]]*$' "$list" > "$words" || true
if [ ! -s "$words" ]; then
  echo "skipped: .private-words is empty"
  exit 0
fi
# grep exits 0 on a match, 1 on none, 2 on an error; an error fails the check too.
found=0
status=0
grep -r -I -i -n -F -f "$words" --exclude-dir=.git --exclude-dir=target --exclude="$list" . || status=$?
if [ "$status" -eq 0 ]; then found=1; elif [ "$status" -ne 1 ]; then exit "$status"; fi
if git rev-parse --verify -q HEAD > /dev/null; then
  status=0
  git log --all --format='%H %B' | grep -i -F -f "$words" || status=$?
  if [ "$status" -eq 0 ]; then found=1; elif [ "$status" -ne 1 ]; then exit "$status"; fi
fi
if [ "$found" -ne 0 ]; then
  echo "private words found (see above)" >&2
  exit 1
fi
echo "no private words"
