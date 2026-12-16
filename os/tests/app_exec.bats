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
