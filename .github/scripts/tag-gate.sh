#!/usr/bin/env bash
# Release gate: the tagged commit must be on origin/main and every other check run on it must have succeeded.
# Fails closed on pending, failed, or zero checks. Needs GH_TOKEN (checks: read), GH_REPO, GITHUB_SHA, GITHUB_RUN_ID
# and a checkout with full history.
set -euo pipefail
git fetch --no-tags origin main
git merge-base --is-ancestor "$GITHUB_SHA" origin/main || { echo "gate: $GITHUB_SHA is not an ancestor of origin/main" >&2; exit 1; }
runs=$(gh api --paginate "repos/$GH_REPO/commits/$GITHUB_SHA/check-runs?per_page=100" --jq '.check_runs[]' |
  jq -s --arg run "/actions/runs/$GITHUB_RUN_ID/" '[.[] | select((.details_url // "") | contains($run) | not)]')
n=$(jq length <<<"$runs")
[ "$n" -gt 0 ] || { echo "gate: no check runs on $GITHUB_SHA" >&2; exit 1; }
bad=$(jq -r '.[] | select(.status != "completed" or .conclusion != "success") | "\(.name): \(.status)/\(.conclusion)"' <<<"$runs")
if [ -n "$bad" ]; then echo "gate: checks not green on $GITHUB_SHA:" >&2; echo "$bad" >&2; exit 1; fi
echo "gate: $n checks green, $GITHUB_SHA is on main"
