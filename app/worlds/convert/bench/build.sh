#!/bin/bash
# Builds pim-world-bench for aarch64 (rust/all, every converted world in one program) in a build image that has the
# Rust target and the cross gcc, without network. IMAGE names it: docker build --target build -t pim-build app
set -e
APP=$(cd "$(dirname "$0")/../../.." && pwd); D=${PORT_TMP:-${TMPDIR:-/tmp}/pim-port}/xall; IMAGE=${IMAGE:-pim-build}
mkdir -p "$D"
# the image has no shared libgcc for the target
printf '#!/bin/bash\na=(); for x in "$@"; do [ "$x" = -lgcc_s ] && a+=(-lgcc_eh -lgcc) || a+=("$x"); done; exec /usr/bin/aarch64-linux-gnu-gcc "${a[@]}"\n' > "$D/aarch64-linux-gnu-gcc"; chmod +x "$D/aarch64-linux-gnu-gcc"
[ -d "$D/vendor" ] || cargo vendor --manifest-path "$APP/worlds/convert/rust/all/Cargo.toml" "$D/vendor" > /dev/null
docker run --rm --network none --cpus 5 -v "$APP":/app:ro -v "$D":/w -w /app/worlds/convert/rust/all \
  -e CARGO_HOME=/w/home -e CARGO_TARGET_DIR=/w/t -e CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=/w/aarch64-linux-gnu-gcc "$IMAGE" \
  sh -c "nice -n 15 cargo build --offline --locked --release -j5 --target aarch64-unknown-linux-gnu --config 'source.crates-io.replace-with=\"v\"' --config 'source.v.directory=\"/w/vendor\"'; chown -R $(id -u):$(id -g) /w"
f=$D/t/aarch64-unknown-linux-gnu/release/pim-world-bench; ls -l "$f"; aarch64-linux-gnu-size "$f"
aarch64-linux-gnu-objdump -T "$f" | grep -oE 'GLIBC_[0-9.]+' | sort -uV | tail -1; aarch64-linux-gnu-objdump -p "$f" | grep NEEDED
