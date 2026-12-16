#!/usr/bin/env bash
# Create the Ed25519 key that signs app bundles: gen-app-key.sh <private-key.pem> [public-key-out]
# The public key (default: the OS overlay) is baked into the image as /etc/pi-matrix/app-signing.pub.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
[ $# -ge 1 ] && [ $# -le 2 ] || { echo "usage: $0 <private-key.pem> [public-key-out]" >&2; exit 2; }
key=$1 pub=${2:-$here/../board/rootfs-overlay/etc/pi-matrix/app-signing.pub}
[ ! -e "$key" ] || { echo "gen-app-key: $key exists" >&2; exit 1; }
mkdir -p "$(dirname "$key")" "$(dirname "$pub")"
(umask 077; openssl genpkey -algorithm ed25519 -out "$key")
openssl pkey -in "$key" -pubout -out "$pub"
cat >&2 <<EOF
app signing key: $key
public key:      $pub
For a release key: store the private key as the GitHub secret APP_SIGNING_KEY
  (gh secret set APP_SIGNING_KEY < $key), commit the public key, then delete $key
  or keep it somewhere safe. Never commit the private key.
EOF
