# pi-matrix app

Rust controller for a Raspberry Pi 4 driving two HUB75 panels, a WS2812 strip and two fans.
Two binaries: `pi-matrix-fans` (fan PWM/tach, serves `$PI_MATRIX_RUN/fans.sock`) and
`pi-matrix` (settings, render engine, HTTP API on port 80). Both run as root.
The Living Window worlds and the drawing code they use are the library crate in `worlds/` (workspace member).

## Build

    docker build --target out -o dist .

Produces a complete install bundle in `dist/`: aarch64 `pi-matrix` and `pi-matrix-fans`, `install.sh` and `systemd/` (clippy with `--features hw` runs in the build).
Host check without hardware: `cargo nextest run --workspace`.

## Install

Copy the `dist/` contents to the Pi, then `sudo ./install.sh`.
It installs to `/usr/local/bin`, installs the units, creates `/var/lib/pi-matrix` (mode 0700), and enables and
(re)starts both services (fans first). Re-running is safe.

## Environment

| Variable | Default | Meaning |
|---|---|---|
| `PI_MATRIX_DATA` | `/var/lib/pi-matrix` | settings and tokens |
| `PI_MATRIX_RUN` | `/run/pi-matrix` | runtime dir holding `fans.sock` |
| `PI_MATRIX_PORT` | `80` | HTTP listener (API, web UI, setup page and captive redirect) |
| `PI_MATRIX_OS_STATE` | `/var/lib/pi-matrix-os` | OS setup state (country, hostname, localtime, ssh keys) |
| `PI_MATRIX_OS_RUN` | `/run/pi-matrix-os` | holds `setup-ap.json` while the setup hotspot is up |

## API

`/api/v1`, OpenAPI in `openapi.json`. `GET /health` is open. To pair: `POST /pair/start` shows a
6-digit code on the panels (valid 120 s), then `POST /pair` with that code returns a bearer token
used for all other endpoints.

Pairing is limited to 20 wrong codes per hour across all clients. Anyone on the LAN can use up this
budget and block new pairing until it recovers (existing tokens keep working); keep the device on a
trusted network.

## Setup

The app watches that file with inotify. While `setup-ap.json` exists, the panels show the hotspot name, password and a 6-digit setup code
(unless a pairing code is live). `GET /setup` (open) serves a small form that posts to
`POST /api/v1/setup`, which accepts Wi-Fi, country, hostname and time zone with a bearer token or
the setup code. Replies 202; the change is applied half a second later. 5 wrong codes make a new
code; 20 wrong codes per hour across all clients answer 429. In setup mode every unknown non-`/api`
path redirects (302) to `/setup` for captive portal detection.

`PUT`/`DELETE /api/v1/system/ssh-key` (token required) install or remove the SSH authorized keys.

`GET /api/v1/system/network` lists the Ethernet and Wi-Fi connections and which is in use. Changes
are pushed on `/events` (`network`, also in `full`): the app listens to NetworkManager's D-Bus
signals and reads the state once per burst, so nothing polls.
`PUT /api/v1/system/network/primary` (`{"primary":"wifi"}`, token required) chooses the primary; it
needs OS 0.7.6 (409 before that). A failed change restores the previous choice. There is no
internet check: NetworkManager's is always off (an `internet_check` field from older clients is
ignored). See `os/README.md`.

Note: on Ethernet there is no setup mode and the form has no token; `POST /api/v1/setup` then needs
a bearer token. The setup page itself is served without one. This is accepted for now.

## Web page

Served at `/` (pairing first, then Control, Pages, Playlists, Media, Notify, System). Source is in `web/`; `npm run build` there rewrites the committed `app/assets/web`. Uploads over 4 MiB are rejected in the browser before sending.

The world picker's thumbnails (`assets/thumbs`, one PNG sprite per style) are drawn by the app's renderer. After adding, removing, reordering or redrawing worlds, run in `app/` and commit the result:

    cargo run --release --features sim --bin lw-sim -- thumbs
