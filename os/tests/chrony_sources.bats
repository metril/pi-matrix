#!/usr/bin/env bats

setup() {
  T=$BATS_TEST_DIRNAME
  X=$T/../board/rootfs-overlay/usr/libexec/pi-matrix/chrony-sources
  export PIM_ROOT=$BATS_TEST_TMPDIR/root
  S=$PIM_ROOT/var/lib/pi-matrix/settings.json
  OUT=$PIM_ROOT/run/chrony.d/pi-matrix.sources
  mkdir -p "${S%/*}"
}

seeded() {
  [ "$(cat "$OUT")" = "server time1.google.com iburst prefer
server time2.google.com iburst
server time3.google.com iburst
server time4.google.com iburst" ]
}

@test "missing_file_seeds_google" { run "$X"; [ "$status" -eq 0 ]; seeded; }
@test "invalid_json_seeds_google" { echo '{nope' >"$S"; run "$X"; [ "$status" -eq 0 ]; seeded; }
@test "absent_time_seeds_google" { echo '{"living_window":{}}' >"$S"; run "$X"; seeded; }

@test "custom_lists_used_as_is" {
  echo '{"living_window":{"time":{"primary":["a.example"],"backup":["b.example","10.0.0.1"]}}}' >"$S"
  run "$X"
  [ "$(cat "$OUT")" = "server a.example iburst prefer
server b.example iburst
server 10.0.0.1 iburst" ]
}

@test "empty_lists_fall_back_to_seed" {
  echo '{"living_window":{"time":{"primary":[],"backup":[]}}}' >"$S"
  run "$X"; [ "$status" -eq 0 ]; seeded
}

@test "only_invalid_hosts_fall_back_to_seed" {
  echo '{"living_window":{"time":{"primary":["a b"],"backup":"nope"}}}' >"$S"
  run "$X"; [ "$status" -eq 0 ]; seeded
}

@test "missing_array_is_empty" {
  echo '{"living_window":{"time":{"primary":["a.example"]}}}' >"$S"
  run "$X"; [ "$(cat "$OUT")" = "server a.example iburst prefer" ]
}

@test "bad_hosts_dropped" {
  echo '{"living_window":{"time":{"primary":["a b","ok.example","x;rm","5"],"backup":[]}}}' >"$S"
  run "$X"; [ "$status" -eq 0 ]
  [ "$(cat "$OUT")" = "server ok.example iburst prefer
server 5 iburst prefer" ]
}

@test "caps_4_primary_8_backup" {
  jq -n '{living_window:{time:{primary:[range(6)|"p\(.).x"],backup:[range(12)|"b\(.).x"]}}}' >"$S"
  run "$X"
  [ "$(grep -c prefer "$OUT")" -eq 4 ]
  [ "$(grep -vc prefer "$OUT")" -eq 8 ]
}

@test "chrony_conf_has_no_disk_or_default_servers" {
  c=$T/../board/rootfs-overlay/etc/chrony.conf
  run grep -Eq 'driftfile|dumpdir|logdir|rtc|pool|^server' <(grep -v '^#' "$c")
  [ "$status" -ne 0 ]
  grep -q '^sourcedir /run/chrony.d' "$c"
}
