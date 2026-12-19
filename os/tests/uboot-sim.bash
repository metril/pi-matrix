# shellcheck shell=bash
# Minimal U-Boot command stubs so board/uboot/boot.ush runs under bash.
# State lives in $SIM_DIR (per test): bootstate (fake partition), mem (fake RAM
# at the env address) and *.log files. Knobs: SIM_LOADABLE (partition numbers
# that can load /boot/Image), SIM_FW_BOOTARGS (firmware /chosen/bootargs).
# shellcheck disable=SC2034

SIM_BS_START=2000 # what "part start" reports (hex, no 0x, like U-Boot)
SIM_BS_COPY2=2020 # second env copy, 0x20 sectors later

sim_init() {
  : "${SIM_DIR:?}"
  mkdir -p "$SIM_DIR"
  : >"$SIM_DIR/booti.log"
  : >"$SIM_DIR/reset.log"
  : >"$SIM_DIR/export.log"
  : >"$SIM_DIR/load.log"
  export SIM_LOADABLE="2 3"
  export SIM_FW_BOOTARGS="console=tty1 quiet"
  sim_blob 'BOOT_ORDER=A B' BOOT_A_LEFT=3 BOOT_B_LEFT=3
}

# sim_blob KEY=VAL...: write a valid env blob to the fake bootstate partition.
# Copy 1 is bootstate, copy 2 (0x20 sectors further) is bootstate2; both start identical.
sim_blob() { { echo CRCOK; printf '%s\n' "$@"; } >"$SIM_DIR/bootstate"; cp "$SIM_DIR/bootstate" "$SIM_DIR/bootstate2"; }
sim_bad_blob() { echo garbage >"$SIM_DIR/bootstate"; echo garbage >"$SIM_DIR/bootstate2"; }
# sim_tear 1|2: corrupt one copy only.
sim_tear() { if [ "$1" = 1 ]; then echo garbage >"$SIM_DIR/bootstate"; else echo garbage >"$SIM_DIR/bootstate2"; fi; }
# sim_saved KEY: value stored in the fake bootstate partition.
sim_saved() { sed -n "s/^$1=//p" "$SIM_DIR/bootstate"; }

# Variables the firmware / U-Boot provide.
serial=10000000abcd1234 # referenced as ${serial#} by the script
kernel_addr_r=0x00080000
ramdisk_addr_r=0x02700000
fdt_addr=0x2eff8e00

setenv() {
  if [ $# -eq 1 ]; then unset "$1"; else printf -v "$1" '%s' "${*:2}"; fi
}

_hex() { printf '%x' "$((16#${1#0x}))"; }

setexpr() { # setexpr name a op b  (hex in, hex out)
  local a b
  a=$((16#${2#0x})) b=$((16#${4#0x}))
  case $3 in
    -) printf -v "$1" '%x' "$((a - b))" ;;
    +) printf -v "$1" '%x' "$((a + b))" ;;
    *) return 1 ;;
  esac
}

part() {
  case $1 in
    start) # part start mmc 0 bootstate var
      [ "$3" = "${devnum:-0}" ] && [ "$4" = bootstate ] || return 1
      [ -z "${SIM_NO_BOOTSTATE:-}" ] || return 1
      printf -v "$5" '%s' "$SIM_BS_START" ;;
    uuid) # part uuid mmc 0:N var
      printf -v "$4" '11111111-2222-3333-4444-55555555550%s' "${3#"${devnum:-0}":}" ;;
    *) return 1 ;;
  esac
}

mmc() {
  case $1 in
    dev) return 0 ;;
    read) # mmc read addr blk cnt
      [ "$(_hex "$4")" = 20 ] || { echo "bad mmc read: $*" >>"$SIM_DIR/error.log"; return 1; }
      case $3 in
        "$SIM_BS_START") cp "$SIM_DIR/bootstate" "$SIM_DIR/mem" ;;
        "$SIM_BS_COPY2") cp "$SIM_DIR/bootstate2" "$SIM_DIR/mem" ;;
        *) echo "bad mmc read: $*" >>"$SIM_DIR/error.log"; return 1 ;;
      esac ;;
    write)
      [ "$(_hex "$4")" = 20 ] || { echo "bad mmc write: $*" >>"$SIM_DIR/error.log"; return 1; }
      case $3 in
        "$SIM_BS_START") cp "$SIM_DIR/mem" "$SIM_DIR/bootstate" ;;
        "$SIM_BS_COPY2") cp "$SIM_DIR/mem" "$SIM_DIR/bootstate2" ;;
        *) echo "bad mmc write: $*" >>"$SIM_DIR/error.log"; return 1 ;;
      esac ;;
    *) return 1 ;;
  esac
}

env() {
  local k v line
  case $1 in
    import) # env import -c addr size VAR...  (only the named vars)
      [ "$2" = -c ] && [ -f "$SIM_DIR/mem" ] && [ "$(head -n1 "$SIM_DIR/mem")" = CRCOK ] || return 1
      local want=" ${*:5} "
      while IFS='=' read -r k v; do
        [[ "$want" == *" $k "* ]] && printf -v "$k" '%s' "$v"
      done < <(tail -n +2 "$SIM_DIR/mem") ;;
    export) # env export -c -s size addr VAR...
      [ "$2" = -c ] && [ "$3" = -s ] || return 1
      shift 5
      echo "$*" >>"$SIM_DIR/export.log"
      { echo CRCOK; for k in "$@"; do echo "$k=${!k}"; done; } >"$SIM_DIR/mem" ;;
    *) return 1 ;;
  esac
}

load() { # load mmc 0:N addr path
  local n=${2#"${devnum:-0}":}
  echo "$n $4" >>"$SIM_DIR/load.log"
  [[ " $SIM_LOADABLE " == *" $n "* ]]
}

fdt() {
  case $1 in
    addr) return 0 ;;
    get) printf -v "$3" '%s' "$SIM_FW_BOOTARGS" ;; # fdt get value var /chosen bootargs
    *) return 1 ;;
  esac
}

booti() { echo "$*" >>"$SIM_DIR/booti.log"; [ -n "${SIM_BOOTI_FAIL:-}" ] && return 1; exit 0; }
reset() { echo reset >>"$SIM_DIR/reset.log"; exit 0; }
saveenv() { echo "saveenv" >>"$SIM_DIR/error.log"; }
