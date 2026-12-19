#!/bin/sh
# Shared helpers. PIM_ROOT is a path prefix (empty in production) so tests can fake the system.
PIM_ROOT=${PIM_ROOT:-}

# Last 4 hex digits of the Pi serial, lowercase.
serial4() {
  tr -d '\0' <"$PIM_ROOT/proc/device-tree/serial-number" | tail -c 4 | tr 'A-F' 'a-f'
}

default_hostname() { echo "pi-matrix-$(serial4)"; }

# Exit 0 if a default route exists that is not via the setup AP interface.
has_uplink() {
  _ap=$(nmcli -t -f DEVICE,NAME con show --active 2>/dev/null | awk -F: '$2=="setup-ap"{print $1; exit}')
  _routes=$({ ip -4 route show default; ip -6 route show default; } 2>/dev/null |
    awk -v d="$_ap" 'NF { if (d != "") for (i = 1; i < NF; i++) if ($i == "dev" && $(i+1) == d) next; print }')
  [ -n "$_routes" ]
}

# Monotonic seconds (uptime; the Pi has no RTC, so wall time can step). PIM_NOW overrides for tests.
now() { [ -z "${PIM_NOW:-}" ] || { echo "$PIM_NOW"; return; }; cut -d. -f1 "$PIM_ROOT/proc/uptime"; }

# Numeric part of a version, e.g. 1.2.3 from 1.2.3-rc1 or 1.2.3-3-gabc.
base() { printf '%s' "$1" | sed 's/^[^0-9]*\([0-9.]*\).*/\1/'; }
# "-rc1" style suffix; "-3-gabc" (git describe) is not a pre-release.
ispre() { _v=${1#v}; case ${_v#"$(base "$_v")"} in -[A-Za-z]*) return 0 ;; esac; return 1; }
# $1 >= $2, pre-releases below the plain version, as is_newer in the app.
ver_ge() {
  _a=$(base "$1") _b=$(base "$2")
  if [ "$_a" != "$_b" ]; then
    [ "$(printf '%s\n%s\n' "$_a" "$_b" | sort -V | tail -n1)" = "$_a" ]
  else
    ! { ispre "$1" && ! ispre "$2"; }
  fi
}
# Version of the running OS (VERSION_ID in os-release).
os_version() { sed -n 's/^VERSION_ID=//p' "$PIM_ROOT/etc/os-release" 2>/dev/null | tr -d '"' | head -n1; }
