#!/usr/bin/env bash
# Build the Pi 4 card image in a Docker builder, as the calling user.
#   os/build.sh --app <dir> [--keys <dir>] [--release] [--broken]
# --release: image trusts only the release cert; bundle is throwaway-signed unless --keys is the release key;
#   the version is exactly os/VERSION (otherwise <VERSION>-dev.<sha>).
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
# --release trusts only the committed release cert (the unit keyring) and never needs the release private key:
# without --keys the bundle is signed with a throwaway key and the CI sign job re-signs it (rauc resign).
# --release --keys <dir> signs directly with the release key (cert must equal the committed one).
rel_cert=$os/board/rauc/release-cert.pem
tmp_keys=''
trap 'rm -rf "$tmp_keys" "${keyring:-}"' EXIT
if [ "$release" = 1 ] && { [ ! -s "$rel_cert" ]; }; then
  echo "build: --release needs the release cert $rel_cert (commit it first)" >&2
  exit 1
fi
if [ -z "$keys" ]; then
  if [ "$release" = 1 ]; then
    keys=$(mktemp -d) && tmp_keys=$keys && rm -rf "$keys"
    "$os/scripts/gen-key.sh" "$keys" "pi-matrix throwaway"
  else
    keys=$os/keys/dev
    [ -s "$keys/key.pem" ] && [ -s "$keys/cert.pem" ] || { rm -f "$keys/key.pem"; "$os/scripts/gen-key.sh" "$keys" "pi-matrix dev"; }
  fi
elif [ "$release" = 1 ] && ! cmp -s "$keys/cert.pem" "$rel_cert"; then
  echo "build: --release --keys needs the signing cert to equal $rel_cert" >&2
  exit 1
fi
keys=$(cd "$keys" && pwd)
[ -s "$keys/key.pem" ] && [ -s "$keys/cert.pem" ] || { echo "build: $keys needs key.pem and cert.pem" >&2; exit 1; }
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
# keyring.pem is baked into the image; verify.pem only checks the freshly signed bundle.
if [ "$release" = 1 ]; then
  cp "$rel_cert" "$keyring/keyring.pem"
else
  cat "$keys/cert.pem" >"$keyring/keyring.pem"
  [ ! -s "$rel_cert" ] || cat "$rel_cert" >>"$keyring/keyring.pem"
fi
cat "$keyring/keyring.pem" "$keys/cert.pem" >"$keyring/verify.pem"

# The OS version is os/VERSION (a release is tagged os-v<VERSION>; plain vX.Y.Z tags are app releases).
# --release builds are the plain version (CI promotes main's build to the tag, so it must match). Other builds get
# -dev.<sha>[.dirty]: a pre-release below the plain version for ver_ge in lib.sh and rauc-pre-install.
version=$(tr -d '[:space:]' <"$os/VERSION")
case $version in [0-9]*.[0-9]*.[0-9]*) ;; *) echo "build: os/VERSION must be X.Y.Z, got '$version'" >&2; exit 1 ;; esac
if [ "$release" != 1 ]; then
  version=$version-dev.$(git -C "$root" rev-parse --short=9 HEAD 2>/dev/null || echo nogit)
  [ -z "$(git -C "$root" status --porcelain 2>/dev/null)" ] || version=$version.dirty
fi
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
  -e PIM_APP_PUB=/app-signing.pub -e RAUC_KEY=/keys/key.pem -e RAUC_CERT=/keys/cert.pem -e RAUC_KEYRING=/keyring/keyring.pem -e RAUC_VERIFY_KEYRING=/keyring/verify.pem \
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
