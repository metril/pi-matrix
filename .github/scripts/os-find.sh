#!/usr/bin/env bash
# Where the OS assets of an app release come from. Writes `key=<os key>` and either `source=run run_id=<id>` or
# `source=release tag=<tag>` to $GITHUB_OUTPUT (stdout if unset). Needs GH_TOKEN (actions: read), GH_REPO,
# GITHUB_SHA, GITHUB_REF_NAME and a full-history checkout.
# The OS identity is os-key.sh: the tree of os/ plus the helper sources. The image's factory app may be older than
# the release; the unit updates the app itself afterwards.
#  1. main's os.yml run (push or dispatch) for the same key. A queued or running one is waited for (OS_WAIT seconds, default
#     7200, polled every 120 s); a successful one needs a live artifact `pi-matrix-rpi4`;
#  2. else an earlier published `v*` release that carries `pi-matrix-rpi4-os-<os/VERSION>.raucb` and whose os.json
#     "tree" equals the key (older releases have no "tree": no match);
#  3. else fail.
set -euo pipefail
out=${GITHUB_OUTPUT:-/dev/stdout}
here=$(dirname "$0")
v=$(tr -d '[:space:]' <os/VERSION)
key=$("$here/os-key.sh" "$GITHUB_SHA")
echo "OS $v, key $key" >&2
echo "key=$key" >>"$out"

# Prints "run <id>" (usable), "wait <id>" (still running) or nothing.
scan() {
  local id sha status concl n
  while read -r id sha status concl; do
    [ -n "$id" ] || continue
    git cat-file -e "$sha^{commit}" 2>/dev/null || continue
    [ "$("$here/os-key.sh" "$sha")" = "$key" ] || continue
    case "$status" in
      queued | in_progress | waiting | pending | requested)
        echo "wait $id"; return ;;
      completed)
        [ "$concl" = success ] || continue
        n=$(gh api "repos/$GH_REPO/actions/runs/$id/artifacts" --jq '[.artifacts[] | select(.name == "pi-matrix-rpi4" and (.expired | not))] | length')
        [ "$n" -gt 0 ] && { echo "run $id"; return; } ;;
    esac
  done < <(gh api "repos/$GH_REPO/actions/workflows/os.yml/runs?branch=main&per_page=50" \
    --jq '.workflow_runs[] | select(.event == "push" or .event == "workflow_dispatch")
      | select(.head_repository.full_name == "'"$GITHUB_REPOSITORY"'") | "\(.id) \(.head_sha) \(.status) \(.conclusion)"')
}

deadline=$((SECONDS + ${OS_WAIT:-7200}))
while :; do
  r=$(scan)
  case "$r" in
    "run "*)
      echo "main os run ${r#run }" >&2
      echo "source=run" >>"$out"; echo "run_id=${r#run }" >>"$out"
      exit 0 ;;
    "wait "*)
      [ "$SECONDS" -lt "$deadline" ] || { echo "os run ${r#wait } still running after the wait limit" >&2; exit 1; }
      echo "waiting for main's os run ${r#wait }" >&2
      sleep "${OS_POLL:-120}" ;;
    *) break ;;
  esac
done

asset="pi-matrix-rpi4-os-$v.raucb"
tags=$(gh api "repos/$GH_REPO/releases?per_page=100" --jq "[.[] | select(.draft | not) | select(.prerelease | not)
  | select(.tag_name | test(\"^v[0-9]+[.][0-9]+[.][0-9]+\$\")) | select(.tag_name != \"$GITHUB_REF_NAME\")
  | select(any(.assets[]; .name == \"$asset\" and .state == \"uploaded\")) | .tag_name][]")
tmp=$(mktemp -d)
for tag in $tags; do
  rm -f "$tmp/os.json"
  gh release download "$tag" --dir "$tmp" --pattern os.json 2>/dev/null || continue
  if [ "$(jq -r '.tree // empty' "$tmp/os.json")" = "$key" ]; then
    echo "no usable main os run; reusing the assets of $tag (same OS key)" >&2
    echo "source=release" >>"$out"; echo "tag=$tag" >>"$out"
    exit 0
  fi
done
echo "no OS build for this tree: no main os.yml run with key $key and no earlier release carrying it." >&2
echo "Run os.yml on main (workflow_dispatch), wait for it, then re-run this release." >&2
exit 1
