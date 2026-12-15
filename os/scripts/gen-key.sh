#!/usr/bin/env bash
# Create a RAUC signing key and self-signed certificate: gen-key.sh <dir> <cn>
set -euo pipefail
[ $# -eq 2 ] || { echo "usage: $0 <dir> <cn>" >&2; exit 2; }
dir=$1 cn=$2
mkdir -p "$dir"
[ ! -e "$dir/key.pem" ] || { echo "gen-key: $dir/key.pem exists" >&2; exit 1; }
(umask 077; openssl req -x509 -newkey rsa:4096 -nodes -days 36500 \
  -subj "/O=pi-matrix/CN=$cn" -keyout "$dir/key.pem" -out "$dir/cert.pem" 2>/dev/null)
chmod 600 "$dir/key.pem"
