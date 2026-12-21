#!/usr/bin/env bash
# Where the OS assets of an app release come from. Prints `source=run run_id=<id>` or `source=release tag=<tag>` to
# $GITHUB_OUTPUT (stdout if unset). Needs GH_TOKEN (actions: read), GH_REPO, GITHUB_SHA, GITHUB_REF_NAME and a
# full-history checkout.
#  1. newest successful main `os.yml` push run whose commit has the same `os/` tree as the tag commit (the image
#     is a function of os/ and the already-released app) and whose artifact `pi-matrix-rpi4` has not expired;
#  2. else the newest earlier published `v*` release that carries `pi-matrix-rpi4-os-<os/VERSION>.raucb`.
set -euo pipefail
out=${GITHUB_OUTPUT:-/dev/stdout}
v=$(tr -d '[:space:]' <os/VERSION)
tree=$(git rev-parse "$GITHUB_SHA:os")
runs=$(gh api "repos/$GH_REPO/actions/workflows/os.yml/runs?branch=main&event=push&status=success&per_page=50" \
  --jq '.workflow_runs[] | "\(.id) \(.head_sha)"')
while read -r id sha; do
  [ -n "$id" ] || continue
  git cat-file -e "$sha^{commit}" 2>/dev/null || continue
  [ "$(git rev-parse "$sha:os" 2>/dev/null)" = "$tree" ] || continue
  n=$(gh api "repos/$GH_REPO/actions/runs/$id/artifacts" --jq '[.artifacts[] | select(.name == "pi-matrix-rpi4" and (.expired | not))] | length')
  if [ "$n" -gt 0 ]; then
    echo "OS $v: main os run $id ($sha)" >&2
    echo "source=run" >>"$out"; echo "run_id=$id" >>"$out"
    exit 0
  fi
done <<<"$runs"
asset="pi-matrix-rpi4-os-$v.raucb"
tag=$(gh api "repos/$GH_REPO/releases?per_page=100" --jq "[.[] | select(.draft | not) | select(.prerelease | not)
  | select(.tag_name | test(\"^v[0-9]+[.][0-9]+[.][0-9]+\$\")) | select(.tag_name != \"$GITHUB_REF_NAME\")
  | select(any(.assets[]; .name == \"$asset\"))][0].tag_name // empty")
if [ -n "$tag" ]; then
  echo "OS $v: no usable main os run (expired or none); reusing the assets of $tag" >&2
  echo "source=release" >>"$out"; echo "tag=$tag" >>"$out"
  exit 0
fi
echo "no OS $v build for $GITHUB_SHA: no successful main os.yml run with the same os/ tree and a live artifact, and no earlier v* release carries $asset." >&2
echo "Re-run main's os workflow run for the last os/** commit (Actions, Re-run all jobs), then re-run this workflow." >&2
exit 1
