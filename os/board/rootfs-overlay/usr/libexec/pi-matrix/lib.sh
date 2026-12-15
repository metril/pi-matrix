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
