#!/usr/bin/env bats

setup() { CHECK=$BATS_TEST_DIRNAME/../board/check-kernel-config.sh; }

good() {
  cat <<'CFG'
CONFIG_PREEMPT_RT=y
CONFIG_NO_HZ_FULL=y
CONFIG_RCU_NOCB_CPU=y
CONFIG_CPU_ISOLATION=y
CONFIG_BCM2835_WDT=y
CONFIG_SENSORS_RASPBERRYPI_HWMON=y
CONFIG_BLK_DEV_NBD=y
CONFIG_EROFS_FS=y
CONFIG_EROFS_FS_ZIP=y
CONFIG_IPV6=y
CONFIG_NETFILTER=y
CONFIG_NF_CONNTRACK=y
CONFIG_NF_TABLES=y
CONFIG_NF_TABLES_INET=y
CONFIG_NFT_CT=y
# CONFIG_SND_BCM2835 is not set
CFG
}

@test "good_config_passes" {
  good >"$BATS_TEST_TMPDIR/.config"
  run "$CHECK" "$BATS_TEST_TMPDIR/.config"
  [ "$status" -eq 0 ]
}

@test "absent_sound_option_passes" {
  good | grep -v SND_ >"$BATS_TEST_TMPDIR/.config"
  run "$CHECK" "$BATS_TEST_TMPDIR/.config"
  [ "$status" -eq 0 ]
}

@test "bad_config_names_each_wrong_option" {
  good | sed -e 's/^CONFIG_PREEMPT_RT=y/CONFIG_PREEMPT_RT=m/' \
             -e '/NO_HZ_FULL/d' \
             -e 's/^# CONFIG_SND_BCM2835 is not set/CONFIG_SND_BCM2835=y/' >"$BATS_TEST_TMPDIR/.config"
  run "$CHECK" "$BATS_TEST_TMPDIR/.config"
  [ "$status" -eq 1 ]
  [[ "$output" == *PREEMPT_RT* ]]
  [[ "$output" == *NO_HZ_FULL* ]]
  [[ "$output" == *SND_BCM2835* ]]
  [[ "$output" != *EROFS_FS* ]]
}

@test "missing_file_fails" {
  run "$CHECK" "$BATS_TEST_TMPDIR/nope"
  [ "$status" -ne 0 ]
}

@test "nonempty_cmdline_fails" {
  { good; echo 'CONFIG_CMDLINE="console=ttyAMA0"'; } >"$BATS_TEST_TMPDIR/.config"
  run "$CHECK" "$BATS_TEST_TMPDIR/.config"
  [ "$status" -eq 1 ]
  [[ "$output" == *CMDLINE* ]]
}

@test "empty_cmdline_passes" {
  { good; echo 'CONFIG_CMDLINE=""'; } >"$BATS_TEST_TMPDIR/.config"
  run "$CHECK" "$BATS_TEST_TMPDIR/.config"
  [ "$status" -eq 0 ]
}

@test "compressed_modules_fail" {
  { good; echo 'CONFIG_MODULE_COMPRESS=y'; } >"$BATS_TEST_TMPDIR/.config"
  run "$CHECK" "$BATS_TEST_TMPDIR/.config"
  [ "$status" -eq 1 ]
  [[ "$output" == *MODULE_COMPRESS* ]]
}
