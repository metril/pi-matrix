#!/usr/bin/env bats

setup() { CFG=$BATS_TEST_DIRNAME/../board/genimage.cfg; }

@test "partition_table_is_hybrid" {
  grep -q '^[[:space:]]*partition-table-type = "hybrid"' "$CFG"
}

@test "boot_partition_has_mbr_type_0xc" {
  run awk '/^[[:space:]]*partition boot[[:space:]]*\{/{b=1;next} b&&/^[[:space:]]*\}/{exit} b&&/^[[:space:]]*partition-type = 0xc$/{f=1} END{exit !f}' "$CFG"
  [ "$status" -eq 0 ]
}

@test "boot_partition_keeps_esp_uuid" {
  run awk '/^[[:space:]]*partition boot[[:space:]]*\{/{b=1;next} b&&/^[[:space:]]*\}/{exit} b&&/partition-type-uuid = U/{f=1} END{exit !f}' "$CFG"
  [ "$status" -eq 0 ]
}
