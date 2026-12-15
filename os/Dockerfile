# Buildroot builder. Build with --build-arg UID/GID so output files belong to the caller.
FROM debian:bookworm

RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential bc bison flex libssl-dev libncurses-dev libelf-dev cpio rsync unzip \
      wget curl file git python3 python3-setuptools perl patch gawk xz-utils bzip2 gzip tar \
      ccache locales ca-certificates swig libgnutls28-dev \
    && sed -i 's/^# *en_US.UTF-8/en_US.UTF-8/' /etc/locale.gen && locale-gen \
    && rm -r /var/lib/apt/lists/*
ENV LANG=en_US.UTF-8 LC_ALL=en_US.UTF-8

ARG BUILDROOT_VERSION=2025.02.20
ARG BUILDROOT_SHA256=fa79fa606387b3d485a6cfd30eb2302b2cc30775ffb668f2a1269ff4c9674b6b
RUN curl -fsSL -o /tmp/br.tar.xz "https://buildroot.org/downloads/buildroot-${BUILDROOT_VERSION}.tar.xz" \
    && echo "${BUILDROOT_SHA256}  /tmp/br.tar.xz" | sha256sum -c - \
    && mkdir /buildroot && tar -xJf /tmp/br.tar.xz -C /buildroot --strip-components=1 \
    && rm /tmp/br.tar.xz

ARG UID=1000
ARG GID=1000
RUN groupadd -g "$GID" builder && useradd -m -u "$UID" -g "$GID" builder
USER builder
WORKDIR /buildroot
