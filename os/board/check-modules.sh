#!/usr/bin/env bash
# Usage: check-modules.sh <target dir>. Exit 1 when the kernel modules cannot be loaded by the image:
# compressed modules (kmod has no decompressor), or an index without the Wi-Fi driver.
set -euo pipefail
target=${1:?usage: $0 <target dir>}
n=0
for d in "$target"/lib/modules/*/; do
  [ -d "$d" ] || continue
  n=$((n + 1))
  z=$(find "$d" -name '*.ko.*' -print -quit)
  [ -z "$z" ] || { echo "modules: compressed module, kmod cannot load it: ${z#"$target"}" >&2; exit 1; }
  grep -q '/brcmfmac\.ko:.*/cfg80211\.ko' "$d/modules.dep" 2>/dev/null ||
    { echo "modules: brcmfmac and its dependencies are not in ${d#"$target"}modules.dep" >&2; exit 1; }
  grep -Eq '^alias sdio:.* brcmfmac$' "$d/modules.alias" 2>/dev/null ||
    { echo "modules: no sdio alias for brcmfmac in ${d#"$target"}modules.alias" >&2; exit 1; }
done
[ "$n" -gt 0 ] || { echo "modules: none in $target/lib/modules" >&2; exit 1; }
