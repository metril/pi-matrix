#!/usr/bin/env bash
# Sources of the root helper (pi-matrix-helper): its verbs and allowlists live in the app crate but ship in the OS
# image, so a change to them is an OS change. Keep in sync with the paths filter of .github/workflows/os.yml.
# Left out on purpose because they change too often: app/src/models.rs (valid_host), app/src/update.rs,
# app/Cargo.toml, app/Cargo.lock and app/Dockerfile.
# shellcheck disable=SC2034
HELPER_PATHS=(
  app/src/helper.rs
  app/src/bin/pi-matrix-helper.rs
  app/src/system.rs
  app/src/appbundle.rs
  app/src/lw/chrony.rs
  app/src/lw/time.rs
  app/src/privs.rs
  app/src/watchdog.rs
)
# The build recipe outside os/ (os/build.sh is under os/): a change to it changes the OS key too.
RECIPE_PATHS=(
  .github/workflows/os.yml
  .github/scripts/os-key.sh
  .github/scripts/os-paths.sh
)
