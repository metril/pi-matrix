#!/usr/bin/env bash
# PR check: a change to os/, the helper sources or the build recipe needs an os/VERSION bump (against the merge base).
# Usage: os-version-check.sh <base-ref>   (e.g. origin/main; needs full history)
set -euo pipefail
here=$(dirname "$0")
# shellcheck source=os-paths.sh
. "$here/os-paths.sh"
base=$(git merge-base "$1" HEAD)
changed=$(git diff --name-only "$base" HEAD -- os "${HELPER_PATHS[@]}" "${RECIPE_PATHS[@]}" ':!os/VERSION' ':!os/README.md')
[ -n "$changed" ] || { echo "no OS or helper change"; exit 0; }
old=$(git show "$base:os/VERSION" | tr -d '[:space:]')
new=$(tr -d '[:space:]' <os/VERSION)
if [ "$old" != "$new" ] && [ "$(printf '%s\n%s\n' "$old" "$new" | sort -V | tail -n1)" = "$new" ]; then
  echo "os/VERSION $old -> $new"
  exit 0
fi
echo "os/ or helper sources changed but os/VERSION is $new (base: $old); bump it:" >&2
echo "$changed" >&2
exit 1
