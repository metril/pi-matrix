# Buildroot builder. Build with --build-arg UID/GID so output files belong to the caller.
FROM public.ecr.aws/docker/library/debian:bookworm@sha256:b67460dbc208490b4a9bc304fbf64bdbba683ac535343686e2fe5639eeffd9e6

RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential bc bison flex libssl-dev libncurses-dev libelf-dev cpio rsync unzip \
      wget curl file git python3 python3-setuptools perl patch gawk xz-utils bzip2 gzip tar \
      ccache locales ca-certificates swig libgnutls28-dev device-tree-compiler \
    && sed -i 's/^# *en_US.UTF-8/en_US.UTF-8/' /etc/locale.gen && locale-gen \
    && rm -r /var/lib/apt/lists/*
ENV LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8

ARG BUILDROOT_VERSION=2025.02.20
ARG BUILDROOT_SHA256=fa79fa606387b3d485a6cfd30eb2302b2cc30775ffb668f2a1269ff4c9674b6b
RUN curl -fsSL -o /tmp/br.tar.xz "https://buildroot.org/downloads/buildroot-${BUILDROOT_VERSION}.tar.xz" \
    && echo "${BUILDROOT_SHA256}  /tmp/br.tar.xz" | sha256sum -c - \
    && mkdir /buildroot && tar -xJf /tmp/br.tar.xz -C /buildroot --strip-components=1 \
    && rm /tmp/br.tar.xz

# Newer GPU firmware than Buildroot's pin (Apr 2024), which shows only the rainbow screen on newer Pi 4 boards.
# Tag 1.20260915; keep in sync with board/patches/rpi-firmware/rpi-firmware.hash.
ARG RPI_FIRMWARE_COMMIT=6f0881cba8bea8ec24956a5718714730e9936ec5
RUN sed -i "s/^RPI_FIRMWARE_VERSION = .*/RPI_FIRMWARE_VERSION = ${RPI_FIRMWARE_COMMIT}/" /buildroot/package/rpi-firmware/rpi-firmware.mk \
    && grep -q "^RPI_FIRMWARE_VERSION = ${RPI_FIRMWARE_COMMIT}\$" /buildroot/package/rpi-firmware/rpi-firmware.mk

ARG UID=1000
ARG GID=1000
RUN groupadd -g "$GID" builder && useradd -m -u "$UID" -g "$GID" builder
USER builder
WORKDIR /buildroot
