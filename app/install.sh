#!/usr/bin/env bash
# Install pi-matrix on the Pi. Run as root from the directory holding the binaries.
set -euo pipefail

[ "$(id -u)" -eq 0 ] || { echo "install.sh: run as root" >&2; exit 1; }
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

for b in pi-matrix pi-matrix-fans; do
    [ -f "$here/$b" ] || { echo "install.sh: missing $here/$b" >&2; exit 1; }
    install -m 0755 "$here/$b" "/usr/local/bin/$b"
done
# The units start binaries through app-exec; the OS image ships it, other systems get this one.
if [ ! -x /usr/libexec/pi-matrix/app-exec ]; then
    install -d -m 0755 /usr/libexec/pi-matrix
    cat >/usr/libexec/pi-matrix/app-exec <<'EOF'
#!/bin/sh
bin=${1:?usage: app-exec <bin> [args...]}
shift
[ ! -x "/data/app/current/$bin" ] || exec "/data/app/current/$bin" "$@"
exec "/usr/local/bin/$bin" "$@"
EOF
    chmod 0755 /usr/libexec/pi-matrix/app-exec
fi
for u in pi-matrix-fans pi-matrix; do
    src="$here/systemd/$u.service"
    [ -f "$src" ] || src="$here/$u.service"
    install -m 0644 "$src" "/etc/systemd/system/$u.service"
done
install -d -m 0700 /var/lib/pi-matrix
chmod 0700 /var/lib/pi-matrix

systemctl daemon-reload
systemctl enable pi-matrix-fans.service pi-matrix.service
# Fans first; also picks up replaced binaries on re-install.
systemctl restart pi-matrix-fans.service pi-matrix.service
