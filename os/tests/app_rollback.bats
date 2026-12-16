#!/usr/bin/env bats

# systemctl/curl/systemd-run are stubs logging to STUB_LOG; STUB_FAIL=curl makes /health fail.
setup() {
  L=$BATS_TEST_DIRNAME/../board/rootfs-overlay/usr/libexec/pi-matrix
  export PIM_ROOT=$BATS_TEST_TMPDIR/root STUB_LOG=$BATS_TEST_TMPDIR/log
  export PATH=$BATS_TEST_DIRNAME/stubs:$PATH
  : >"$STUB_LOG"
  A=$PIM_ROOT/data/app
  mkdir -p "$A/1.0.0" "$A/1.1.0"
}

logged() { grep -c "^$1" "$STUB_LOG" || true; }

pending_update() { # <new> [<previous>]
  ln -s "$1" "$A/current"
  [ -z "${2:-}" ] || ln -s "$2" "$A/previous"
  echo "$1" >"$A/pending"
}

@test "failure_with_pending_goes_back_to_previous" {
  pending_update 1.1.0 1.0.0
  run "$L/app-rollback"
  [ "$status" -eq 0 ]
  [ "$(readlink "$A/current")" = 1.0.0 ]
  [ ! -e "$A/previous" ]
  [ ! -e "$A/pending" ]
  [ "$(cat "$A/failed")" = 1.1.0 ]
  grep -q '^systemctl reset-failed pi-matrix.service' "$STUB_LOG"
  grep -q '^systemctl restart pi-matrix-fans.service pi-matrix.service' "$STUB_LOG"
}

@test "failure_without_previous_goes_to_factory" {
  pending_update 1.1.0
  run "$L/app-rollback"
  [ "$status" -eq 0 ]
  [ ! -e "$A/current" ] && [ ! -L "$A/current" ]
  [ ! -e "$A/pending" ]
  [ "$(cat "$A/failed")" = 1.1.0 ]
  [ "$(logged 'systemctl restart')" -eq 1 ]
}

@test "failure_without_pending_does_nothing" {
  ln -s 1.1.0 "$A/current"
  ln -s 1.0.0 "$A/previous"
  run "$L/app-rollback"
  [ "$status" -eq 0 ]
  [ "$(readlink "$A/current")" = 1.1.0 ]
  [ ! -e "$A/failed" ]
  [ "$(logged 'sleep 30')" -eq 1 ]
  grep -q '^systemctl reset-failed pi-matrix-fans.service' "$STUB_LOG"
  grep -q '^systemctl restart pi-matrix.service' "$STUB_LOG"
  [ "$(logged 'systemctl restart pi-matrix-fans.service pi-matrix.service')" -eq 0 ]
}

@test "arm_schedules_check_only_when_pending" {
  run "$L/app-rollback" --arm
  [ "$(logged systemd-run)" -eq 0 ]
  pending_update 1.1.0 1.0.0
  run "$L/app-rollback" --arm
  grep -q '^systemd-run .*--on-active=120 .*app-rollback --check' "$STUB_LOG"
}

@test "check_healthy_confirms" {
  pending_update 1.1.0 1.0.0
  run "$L/app-rollback" --check
  [ "$status" -eq 0 ]
  [ ! -e "$A/pending" ]
  [ "$(readlink "$A/current")" = 1.1.0 ]
  [ "$(logged 'systemctl restart')" -eq 0 ]
  grep -q '^curl .*http://127.0.0.1:8080/api/v1/health' "$STUB_LOG"
}

@test "check_unhealthy_rolls_back" {
  pending_update 1.1.0 1.0.0
  STUB_FAIL=curl run "$L/app-rollback" --check
  [ "$status" -eq 0 ]
  [ "$(readlink "$A/current")" = 1.0.0 ]
  [ "$(cat "$A/failed")" = 1.1.0 ]
}

@test "check_without_pending_does_nothing" {
  ln -s 1.1.0 "$A/current"
  STUB_FAIL=curl run "$L/app-rollback" --check
  [ "$status" -eq 0 ]
  [ "$(logged .)" -eq 0 ]
}

@test "failure_without_pending_skips_units_that_are_not_failed" {
  printf '#!/bin/sh\nexit 1\n' >"$BATS_TEST_TMPDIR/systemctl"; chmod +x "$BATS_TEST_TMPDIR/systemctl"
  PATH=$BATS_TEST_TMPDIR:$PATH run "$L/app-rollback"
  [ "$status" -eq 0 ]
}
