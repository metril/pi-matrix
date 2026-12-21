#!/usr/bin/env bash
# OS identity of a commit: sha256 over the git tree hash of os/ and the blob hashes of the helper sources
# and the build recipe outside os/ (os-paths.sh).
# Two commits with the same key build the same OS image (apart from the factory app inside it).
# Usage: os-key.sh [rev]   (default HEAD; needs the objects locally)
set -euo pipefail
here=$(dirname "$0")
# shellcheck source=os-paths.sh
. "$here/os-paths.sh"
rev=${1:-HEAD}
{
  echo "os $(git rev-parse "$rev:os")"
  for p in "${HELPER_PATHS[@]}" "${RECIPE_PATHS[@]}"; do
    echo "$p $(git rev-parse -q --verify "$rev:$p" || echo none)"
  done
} | sha256sum | cut -d' ' -f1
