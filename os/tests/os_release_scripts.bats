#!/usr/bin/env bats
# .github/scripts/os-version-check.sh and os-key.sh on a throwaway repository.

setup() {
  S=$BATS_TEST_DIRNAME/../../.github/scripts
  R=$BATS_TEST_TMPDIR/repo
  mkdir -p "$R/os" "$R/app/src" "$R/.github/workflows"
  cd "$R"
  git init -q -b main
  git config user.email t@t; git config user.name t
  echo 0.7.2 >os/VERSION; echo a >os/x; echo h >app/src/helper.rs; echo d >README
  git add -A; git commit -qm base
  git checkout -qb pr
}

commit() { git add -A; git commit -qm "$1"; }

@test "unrelated change needs no bump" {
  echo e >README; commit docs
  run "$S/os-version-check.sh" main
  [ "$status" -eq 0 ]
}

@test "os change without bump fails" {
  echo b >os/x; commit os
  run "$S/os-version-check.sh" main
  [ "$status" -eq 1 ]
}

@test "helper change without bump fails, with bump passes" {
  echo b >app/src/helper.rs; commit helper
  run "$S/os-version-check.sh" main
  [ "$status" -eq 1 ]
  echo 0.7.3 >os/VERSION; commit bump
  run "$S/os-version-check.sh" main
  [ "$status" -eq 0 ]
}

@test "recipe change needs a bump and changes the key" {
  k0=$("$S/os-key.sh" main)
  echo r >.github/workflows/os.yml; commit recipe
  [ "$("$S/os-key.sh")" != "$k0" ]
  run "$S/os-version-check.sh" main
  [ "$status" -eq 1 ]
}

@test "a lower version is not a bump" {
  echo b >os/x; echo 0.7.1 >os/VERSION; commit down
  run "$S/os-version-check.sh" main
  [ "$status" -eq 1 ]
}

@test "key follows os/ and helper sources only" {
  k0=$("$S/os-key.sh" main)
  echo e >README; commit docs
  [ "$("$S/os-key.sh")" = "$k0" ]
  echo b >app/src/helper.rs; commit helper
  [ "$("$S/os-key.sh")" != "$k0" ]
}
