#!/usr/bin/env bash
# Sources of the root helper (pi-matrix-helper): its verbs and allowlists live in the app crate but ship in the OS
# image, so a change to them is an OS change. Keep in sync with the paths filter of .github/workflows/os.yml.
# models.rs (valid_host) is left out: it changes with every settings model.
# shellcheck disable=SC2034
HELPER_PATHS=(
  app/src/helper.rs
  app/src/bin/pi-matrix-helper.rs
  app/src/system.rs
  app/src/appbundle.rs
  app/src/lw/chrony.rs
)
