#!/usr/bin/env bash
# Build the Pi 4 card image in a Docker builder, as the calling user.
#   os/build.sh --app <dir> [--keys <dir>] [--release] [--broken]
set -euo pipefail

usage() { echo "usage: $0 --app <dir> [--keys <dir>] [--release] [--broken]" >&2; exit 2; }

root=$(cd "$(dirname "$0")/.." && pwd)
os=$root/os
app='' keys='' release=0 broken=0
while [ $# -gt 0 ]; do
  case $1 in
    --app) app=${2:?}; shift 2 ;;
    --keys) keys=${2:?}; shift 2 ;;
    --release) release=1; shift ;;
    --broken) broken=1; shift ;;
    *) usage ;;
  esac
done
[ -n "$app" ] || usage
app=$(cd "$app" && pwd)
for f in pi-matrix pi-matrix-fans pi-matrix-helper MAX_GLIBC VERSION systemd/pi-matrix.service systemd/pi-matrix-fans.service systemd/pi-matrix-helper.service; do
  [ -e "$app/$f" ] || { echo "build: $app/$f missing (docker build --target out -o dist app)" >&2; exit 1; }
done

# Signing: without --keys a throwaway dev key is created once in os/keys/dev (git-ignored, never committed).
# --release signs with --keys <dir> or RAUC_KEY/RAUC_CERT (host paths) and trusts only that cert.
rel_cert=$os/board/rauc/release-cert.pem
tmp_keys=''
trap 'rm -rf "$tmp_keys" "${keyring:-}"' EXIT
if [ -z "$keys" ]; then
  if [ "$release" = 1 ]; then
    [ -n "${RAUC_KEY:-}" ] && [ -n "${RAUC_CERT:-}" ] || { echo "build: --release needs --keys or RAUC_KEY and RAUC_CERT" >&2; exit 1; }
    keys=$(mktemp -d) && tmp_keys=$keys
    cp "$RAUC_KEY" "$keys/key.pem" && cp "$RAUC_CERT" "$keys/cert.pem"
  else
    keys=$os/keys/dev
    [ -s "$keys/key.pem" ] && [ -s "$keys/cert.pem" ] || { rm -f "$keys/key.pem"; "$os/scripts/gen-key.sh" "$keys" "pi-matrix dev"; }
  fi
fi
keys=$(cd "$keys" && pwd)
[ -s "$keys/key.pem" ] && [ -s "$keys/cert.pem" ] || { echo "build: $keys needs key.pem and cert.pem" >&2; exit 1; }
if [ "$release" = 1 ] && { [ ! -s "$rel_cert" ] || ! cmp -s "$keys/cert.pem" "$rel_cert"; }; then
  echo "build: --release needs the signing cert to equal $rel_cert (commit the release cert first)" >&2
  exit 1
fi
# App bundle signing: the committed public key is the real one; without it a dev build gets a
# throwaway key pair (os/keys/dev/app-key.pem signs bundles for local testing). Releases need the real one.
app_pub=$os/board/rootfs-overlay/etc/pi-matrix/app-signing.pub
if [ ! -s "$app_pub" ]; then
  if [ "$release" = 1 ]; then
    echo "build: --release needs the app public key $app_pub (run os/scripts/gen-app-key.sh and commit it)" >&2
    exit 1
  fi
  app_pub=$os/keys/dev/app-signing.pub
  [ -s "$app_pub" ] && [ -s "$os/keys/dev/app-key.pem" ] || { rm -f "$os/keys/dev/app-key.pem"; "$os/scripts/gen-app-key.sh" "$os/keys/dev/app-key.pem" "$app_pub" 2>/dev/null; }
fi
keyring=$(mktemp -d)
chmod 755 "$keyring"
if [ "$release" = 1 ]; then
  cp "$keys/cert.pem" "$keyring/keyring.pem"
else
  cat "$keys/cert.pem" >"$keyring/keyring.pem"
  [ ! -s "$rel_cert" ] || cat "$rel_cert" >>"$keyring/keyring.pem"
fi

# OS releases are tagged os-vX.Y.Z (plain vX.Y.Z tags are app releases).
version=$(git -C "$root" describe --tags --match 'os-v*' --always --dirty)
version=${version#os-}
mkdir -p "$os/output" "$os/dl" "$os/ccache"

image=pi-matrix-os-builder:$(id -u)
docker build -q -t "$image" --build-arg "UID=$(id -u)" --build-arg "GID=$(id -g)" "$os" >/dev/null

targets=${PIM_MAKE_TARGETS:-all}
docker run --rm --init \
  -v "$root:/src:ro" \
  -v "$os/output:/work/output" -v "$os/dl:/work/dl" -v "$os/ccache:/work/ccache" \
  -v "$app:/app:ro" -v "$app_pub:/app-signing.pub:ro" -v "$keys:/keys:ro" -v "$keyring:/keyring:ro" \
  -e HOME=/tmp -e BR2_DL_DIR=/work/dl \
  -e PIM_APP_DIR=/app -e "PIM_VERSION=$version" -e PIM_BROKEN="$broken" -e PIM_TARGETS="$targets" \
  -e PIM_APP_PUB=/app-signing.pub -e RAUC_KEY=/keys/key.pem -e RAUC_CERT=/keys/cert.pem -e RAUC_KEYRING=/keyring/keyring.pem \
  "$image" bash -ec '
    export BR2_EXTERNAL=/src/os
    make O=/work/output pi_matrix_rpi4_defconfig
    if [ "$PIM_BROKEN" = 1 ]; then
      echo BR2_PACKAGE_PI_MATRIX_BROKEN_TEST=y >>/work/output/.config
      make O=/work/output olddefconfig
    fi
    make O=/work/output pi-matrix-dirclean
    make O=/work/output $PIM_TARGETS
  '
