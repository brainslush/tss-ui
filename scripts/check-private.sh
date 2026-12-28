#!/usr/bin/env bash
# Fails when a word from the git-ignored .private-words file appears in the tree or in a
# commit message. One word per line, case-insensitive; lines starting with # are comments;
# CR line endings and surrounding spaces are ignored. Without the file (a fresh clone) the
# check is skipped. With --staged (the pre-commit hook) it checks the staged changes instead.
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
list=.private-words
if [ ! -e "$list" ]; then
  echo "skipped: no .private-words"
  exit 0
fi
if [ ! -r "$list" ]; then
  echo "cannot read .private-words" >&2
  exit 2
fi
words="$(mktemp)"
trap 'rm -f "$words"' EXIT
tr -d '\r' < "$list" | sed -e 's/^[[:space:]]*//' -e 's/[[:space:]]*$//' \
  | { grep -v -e '^#' -e '^$' || true; } > "$words"
if [ ! -s "$words" ]; then
  echo "skipped: .private-words has no words"
  exit 0
fi
found=0
# grep exits 0 on a match, 1 on none, 2 on an error; an error fails the check too.
scan() {
  local status=0
  "$@" || status=$?
  if [ "$status" -eq 0 ]; then found=1; elif [ "$status" -ne 1 ]; then exit "$status"; fi
}
if [ "${1:-}" = "--staged" ]; then
  scan bash -c 'git diff --cached --no-color -U0 --text | grep "^+" | grep -i -F -f "$1"' _ "$words"
else
  scan grep -r -i -n -F -f "$words" --exclude-dir=.git --exclude-dir=target --exclude-dir=node_modules --exclude="$list" .
  if git rev-parse --verify -q HEAD > /dev/null; then
    scan bash -c 'git log --all --format="%H %B" | grep -i -F -f "$1"' _ "$words"
  fi
fi
if [ "$found" -ne 0 ]; then
  echo "private words found (see above)" >&2
  exit 1
fi
echo "no private words"
