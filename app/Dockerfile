# Cross-build for Raspberry Pi 4 (aarch64, glibc of Debian trixie).
#   docker build --target out -o dist .
FROM --platform=linux/amd64 public.ecr.aws/docker/library/debian:trixie@sha256:db311a288aef4e4e0a3c2c1de9a948150774c7a16ac449fc117c899faff8902c AS build
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates curl git make gcc libc6-dev gcc-aarch64-linux-gnu g++-aarch64-linux-gnu libc6-dev-arm64-cross \
    && rm -rf /var/lib/apt/lists/*
ENV RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo PATH=/opt/cargo/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain 1.92.0 \
    --target aarch64-unknown-linux-gnu

# Pinned C libraries, built as static archives.
ARG MATRIX_REV=6d137a4abea24dbb543844462862b508938670f7
ARG WS281X_REV=1ecd80b800cbd2664e1781ce616b06762fee677a
COPY patches /patches
RUN set -e; \
    fetch() { git init -q "$3" && git -C "$3" fetch -q --depth 1 "$1" "$2" && git -C "$3" checkout -q FETCH_HEAD; }; \
    fetch https://github.com/hzeller/rpi-rgb-led-matrix "$MATRIX_REV" /src/matrix; \
    fetch https://github.com/jgarff/rpi_ws281x "$WS281X_REV" /src/ws281x; \
    git -C /src/matrix apply /patches/fm6126-regs.patch /patches/lut.patch; \
    mkdir -p /libs; \
    make -C /src/matrix/lib librgbmatrix.a CC=aarch64-linux-gnu-gcc CXX=aarch64-linux-gnu-g++ AR=aarch64-linux-gnu-ar -j"$(nproc)"; \
    cp /src/matrix/lib/librgbmatrix.a /libs/; \
    cp -r /src/matrix/include /libs/include; \
    cd /src/ws281x; \
    for f in ws2811 pwm pcm dma rpihw mailbox; do aarch64-linux-gnu-gcc -O2 -c $f.c -o $f.o; done; \
    aarch64-linux-gnu-ar rcs /libs/libws2811.a ws2811.o pwm.o pcm.o dma.o rpihw.o mailbox.o

WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo .cargo
COPY src src
# the worlds, their kit and the style crates (.dockerignore drops mockups and converter)
COPY worlds worlds
COPY assets assets
COPY install.sh ./
COPY systemd systemd
ENV PIM_LIB_DIR=/libs
RUN rustup component add clippy \
    && cargo clippy --workspace --locked --features hw --release --target aarch64-unknown-linux-gnu -- -D warnings
RUN cargo build --release --locked --features hw --target aarch64-unknown-linux-gnu \
    && mkdir /out && for b in pi-matrix pi-matrix-fans pi-matrix-helper pi-matrix-panel-test; do cp target/aarch64-unknown-linux-gnu/release/$b /out/; done \
    && cp -r install.sh systemd /out/ \
    && sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1 > /out/VERSION \
    && aarch64-linux-gnu-objdump -T /out/pi-matrix /out/pi-matrix-fans /out/pi-matrix-helper /out/pi-matrix-panel-test | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -1 | tee /out/MAX_GLIBC

FROM scratch AS out
COPY --from=build /out/ /
