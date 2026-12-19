#!/usr/bin/env bats

setup() {
  T=$BATS_TEST_DIRNAME
  O=$T/../board/rootfs-overlay
  CHECK=$T/../scripts/check-target-cmds.sh
}

listed() { sed -n '/^CMDS="/,/"$/p' "$CHECK" | sed 's/^CMDS="//; s/"$//' | tr -s ' \n' '\n\n' | sort -u; }

# Command words in the overlay scripts: first word of a command (line start or after ; && || | $( then do else !),
# minus heredoc bodies, comments, keywords, builtins, functions defined in the scripts and variable assignments.
used() {
  files="$O/usr/libexec/pi-matrix/* $O/usr/bin/pi-matrix-update $O/etc/NetworkManager/dispatcher.d/20-chrony-dhcp"
  # shellcheck disable=SC2086
  funcs=$(cat $files | sed -n 's/^[[:space:]]*\([a-zA-Z_][a-zA-Z0-9_]*\)()[[:space:]]*{.*/\1/p')
  # shellcheck disable=SC2086
  for f in $files; do
    awk '
      hd != "" { t=$0; sub(/^[ \t]+/,"",t); if (t == hd) hd=""; next }
      { line=$0; sub(/^[ \t]*#.*/,"",line)
        if (match(line, /<<-?[ \t]*\\?["\x27]?[A-Za-z_]+/)) { h=substr(line,RSTART,RLENGTH); gsub(/<<-?[ \t]*\\?["\x27]?/,"",h); hd=h }
        print line }' "$f"
  done |
    sed -E 's/\$\(\([^)]*\)\)//g; s/"[^"]*"//g; s/'"'"'[^'"'"']*'"'"'//g' |
    grep -oE '(^|[;&|(]|\$\(|then|do|else|!)[[:space:]]*[a-z][a-z0-9._-]*([[:space:]]|$|;)' |
    sed -E 's/^(then|do|else|!)//; s/^[^a-z]*//; s/[^a-z0-9._-]*$//' | sort -u |
    # (the tail of the list are text or sed-script fragments the scan mistakes for commands)
    grep -vxE 'if|then|else|elif|fi|for|while|until|do|done|case|esac|in|break|continue|return|exit|shift|set|eval|exec|echo|printf|test|command|true|false|read|local|umask|unset|export|wait|trap|type|cd|exec|not|rest|disk_size|hosts|m|n|ne|size|t|time3.google.com|up|wn' |
    grep -vxF -f <(printf '%s\n' $funcs) || true
}

@test "every_command_used_by_overlay_scripts_is_checked" {
  extra=$(comm -23 <(used) <(listed))
  [ -z "$extra" ] || { echo "add to scripts/check-target-cmds.sh: $extra" >&2; false; }
}

@test "check_script_reports_missing_command" {
  d=$BATS_TEST_TMPDIR/t; mkdir -p "$d/bin"
  run "$CHECK" "$d"
  [ "$status" -ne 0 ]
  [[ "$output" == *timeout* ]]
}

@test "check_script_passes_when_all_present" {
  d=$BATS_TEST_TMPDIR/t; mkdir -p "$d/usr/bin"
  for c in $(listed); do touch "$d/usr/bin/$c"; done
  run "$CHECK" "$d"
  [ "$status" -eq 0 ]
}

@test "busybox_fragment_has_stat_and_timeout" {
  for o in CONFIG_TIMEOUT CONFIG_STAT CONFIG_FEATURE_STAT_FORMAT; do grep -qx "$o=y" "$T/../board/busybox.fragment"; done
}
