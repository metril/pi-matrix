#!/usr/bin/env bats

setup() {
  L=$BATS_TEST_DIRNAME/../board/rootfs-overlay/usr/libexec/pi-matrix
  export PIM_ROOT=$BATS_TEST_TMPDIR/root
  mkdir -p "$PIM_ROOT/usr/local/bin" "$PIM_ROOT/data/app/1.0.0"
  printf '#!/bin/sh\necho factory "$@"\n' >"$PIM_ROOT/usr/local/bin/pi-matrix"
  chmod +x "$PIM_ROOT/usr/local/bin/pi-matrix"
}

@test "factory_binary_without_current" {
  run "$L/app-exec" pi-matrix --x
  [ "$status" -eq 0 ]
  [ "$output" = "factory --x" ]
}

@test "current_binary_wins" {
  printf '#!/bin/sh\necho v1 "$@"\n' >"$PIM_ROOT/data/app/1.0.0/pi-matrix"
  chmod +x "$PIM_ROOT/data/app/1.0.0/pi-matrix"
  ln -s 1.0.0 "$PIM_ROOT/data/app/current"
  run "$L/app-exec" pi-matrix a b
  [ "$output" = "v1 a b" ]
}

@test "non_executable_current_falls_back" {
  : >"$PIM_ROOT/data/app/1.0.0/pi-matrix"
  ln -s 1.0.0 "$PIM_ROOT/data/app/current"
  run "$L/app-exec" pi-matrix
  [ "$output" = "factory" ]
}

@test "dangling_current_falls_back" {
  ln -s 9.9.9 "$PIM_ROOT/data/app/current"
  run "$L/app-exec" pi-matrix
  [ "$output" = "factory" ]
}

@test "missing_bin_arg_fails" {
  run "$L/app-exec"
  [ "$status" -ne 0 ]
}

mk_current() { # <version>
  mkdir -p "$PIM_ROOT/data/app/$1"
  printf '#!/bin/sh\necho "v%s"\n' "$1" >"$PIM_ROOT/data/app/$1/pi-matrix"
  chmod +x "$PIM_ROOT/data/app/$1/pi-matrix"
  ln -sfn "$1" "$PIM_ROOT/data/app/current"
}
factory_version() { mkdir -p "$PIM_ROOT/usr/share/pi-matrix"; echo "$1" >"$PIM_ROOT/usr/share/pi-matrix/app-version"; }

@test "older_current_than_factory_is_ignored" {
  factory_version 1.10.0
  mk_current 1.9.0
  run "$L/app-exec" pi-matrix
  [ "$output" = "factory" ]
}

@test "equal_or_newer_current_runs" {
  factory_version 1.9.0
  mk_current 1.9.0
  run "$L/app-exec" pi-matrix
  [ "$output" = "v1.9.0" ]
  mk_current 1.10.0
  run "$L/app-exec" pi-matrix
  [ "$output" = "v1.10.0" ]
}

@test "prerelease_current_ranks_below_plain_factory" {
  factory_version 0.3.0
  mk_current 0.3.0-rc1
  run "$L/app-exec" pi-matrix
  [ "$output" = "factory" ]
}

@test "plain_current_beats_prerelease_factory_and_describe_beats_plain" {
  factory_version 0.3.0-rc1
  mk_current 0.3.0
  run "$L/app-exec" pi-matrix
  [ "$output" = "v0.3.0" ]
  factory_version 0.3.0
  mk_current 0.3.0-3-gabc
  run "$L/app-exec" pi-matrix
  [ "$output" = "v0.3.0-3-gabc" ]
}
