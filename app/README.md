# pi-matrix app

Rust controller for a Raspberry Pi 4 driving two HUB75 panels, a WS2812 strip and two fans.
Two binaries: `pi-matrix-fans` (fan PWM/tach, serves `$PI_MATRIX_RUN/fans.sock`) and
`pi-matrix` (settings, render engine, HTTP API on port 8080). Both run as root.

## Build

    docker build --target out -o dist .

Produces a complete install bundle in `dist/`: aarch64 `pi-matrix` and `pi-matrix-fans`, `install.sh` and `systemd/` (clippy with `--features hw` runs in the build).
Host check without hardware: `cargo nextest run`.

## Install

Copy the `dist/` contents to the Pi, then `sudo ./install.sh`.
It installs to `/usr/local/bin`, installs the units, creates `/var/lib/pi-matrix` (mode 0700), and enables and
(re)starts both services (fans first). Re-running is safe.

## Environment

| Variable | Default | Meaning |
|---|---|---|
| `PI_MATRIX_DATA` | `/var/lib/pi-matrix` | settings and tokens |
| `PI_MATRIX_RUN` | `/run/pi-matrix` | runtime dir holding `fans.sock` |

## API

`/api/v1`, OpenAPI in `openapi.json`. `GET /health` is open. To pair: `POST /pair/start` shows a
6-digit code on the panels (valid 120 s), then `POST /pair` with that code returns a bearer token
used for all other endpoints.

Pairing is limited to 20 wrong codes per hour across all clients. Anyone on the LAN can use up this
budget and block new pairing until it recovers (existing tokens keep working); keep the device on a
trusted network.
