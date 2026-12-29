#!/usr/bin/env bats

setup() {
  chk=$BATS_TEST_DIRNAME/../board/check-modules.sh
  t=$BATS_TEST_TMPDIR/target
  d=$t/lib/modules/6.18.0-v8
  mkdir -p "$d/kernel"
  touch "$d/kernel/brcmfmac.ko"
  echo 'kernel/x/brcmfmac.ko: kernel/x/brcmutil.ko kernel/net/wireless/cfg80211.ko' >"$d/modules.dep"
  echo 'alias sdio:c*v02D0dA9A6* brcmfmac' >"$d/modules.alias"
}

@test "good_index_passes" { run "$chk" "$t"; [ "$status" -eq 0 ]; }

@test "compressed_module_fails" {
  touch "$d/kernel/rfkill.ko.xz"
  run "$chk" "$t"
  [ "$status" -eq 1 ]; [[ "$output" == *"compressed module"* ]]
}

@test "empty_index_fails" {
  : >"$d/modules.dep"
  run "$chk" "$t"
  [ "$status" -eq 1 ]; [[ "$output" == *"modules.dep"* ]]
}

@test "missing_alias_fails" {
  echo '# Aliases extracted from modules themselves.' >"$d/modules.alias"
  run "$chk" "$t"
  [ "$status" -eq 1 ]; [[ "$output" == *"modules.alias"* ]]
}

@test "no_modules_fails" { rm -rf "$t/lib/modules"; run "$chk" "$t"; [ "$status" -eq 1 ]; }
