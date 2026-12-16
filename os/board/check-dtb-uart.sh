#!/usr/bin/env bash
# Usage: check-dtb-uart.sh <dtb>. Exit 1 unless each PL011 node lists brcm,bcm2835-pl011 (U-Boot needs it).
set -euo pipefail
dtb=${1:?usage: $0 <dtb>}
[ -r "$dtb" ] || { echo "cannot read $dtb" >&2; exit 2; }

bad=0
for n in serial@7e201000 serial@7e201400 serial@7e201600 serial@7e201800 serial@7e201a00; do
  c=$(fdtget -t s "$dtb" "/soc/$n" compatible 2>/dev/null || true)
  case " $c " in
    *" brcm,bcm2835-pl011 "*) ;;
    *) echo "DTB node $n lacks brcm,bcm2835-pl011 (compatible: ${c:-none})" >&2; bad=1 ;;
  esac
done
exit "$bad"
