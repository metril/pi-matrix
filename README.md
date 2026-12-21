<p align="center">
  <img src="https://raw.githubusercontent.com/metril/pi-matrix/main/custom_components/pi_matrix/brand/logo.png" alt="pi-matrix" width="380">
</p>

# pi-matrix

Raspberry Pi 4 controller for a HUB75 LED matrix case: two chained 64x64 panels (one 128x64 picture), a WS2812B strip and two 5 V PWM fans, controlled from Home Assistant.

Status: hardware bench check passed. The app, OS image and Home Assistant integration are in progress.

- [docs/hardware.md](docs/hardware.md): pins, boot settings and panel flags the software relies on.
- [bench/](bench/): hardware test program (panels, strip, fans).
- [app/](app/): the controller (Rust crate, cross-built for the Pi with Docker).

The case, wiring and 3D-printed parts live in a separate hardware project.

Licence: GPL-2.0 (the panel library it links, rpi-rgb-led-matrix, is GPL-2.0).

## Web app

Source in `web/` (Preact + TypeScript, esbuild). The built files in `app/assets/web` are committed and embedded in the binary.

```
cd web
npm ci
npm run gen     # regenerate src/schema.d.ts from app/openapi.json
npm run check   # tsc
npm test        # vitest
npm run build   # writes app/assets/web (commit the result)
```

## Security

The API and the Home Assistant integration assume a trusted LAN: traffic is plain HTTP and WebSocket, so the bearer token (and the Mosaic API key, when set from Home Assistant) is readable by anyone who can sniff the network between the unit and Home Assistant. Keep the unit on a network you trust, or isolate it on its own VLAN. There is no TLS. Removing the integration revokes its token on the unit (best effort). Discovery over mDNS is unauthenticated, so Home Assistant never changes the address of a unit it is currently connected to because of a discovery announcement.

Pairing on the LAN is open to denial of service: anyone on the LAN can show a pairing code for 120 s at a time and burn the 20-wrong-codes/hour budget, blocking pairing for up to an hour. Tokens already issued are unaffected. The existing limits stay.

## Home Assistant

The `custom_components/pi_matrix` integration controls a unit from Home Assistant (local push over the Pi's WebSocket).

- Install: HACS > Custom repositories > add this repository as an Integration, then install "pi-matrix".
- Pairing: add the "pi-matrix" integration in Home Assistant (discovered via `_pi-matrix._tcp`, or enter the host) and enter the code shown on the unit.
- Develop: `uv sync --frozen`, `uv run pytest`, `uv run ruff check .`, `uv run mypy`.
- Units that report `settings_patch` in `/capabilities` take partial settings bodies (RFC 7396) and push `lw_settings`, `lw_ride` and `time` events; the integration then sends only the changed fields and does not poll. For older units it falls back to read-modify-write and a 45 s Living Window settings poll.
- Models in `api_models.py` are generated from `app/openapi.json`; regenerate with `scripts/gen-py-models.sh` and commit the result.
- Blueprint: turns the panel and/or strip off when every presence sensor has been off for a delay, and restores them when presence returns (lights that were off stay off). [![Import blueprint](https://my.home-assistant.io/badges/blueprint_import.svg)](https://my.home-assistant.io/create-link/?redirect=blueprint_import&blueprint_url=https%3A%2F%2Fgithub.com%2Fmetril%2Fpi-matrix%2Fblob%2Fmain%2Fblueprints%2Fautomation%2Fpi_matrix%2Fpresence.yaml)
- Releases: the `manifest.json` and `app/Cargo.toml` versions must equal the app release tag without the leading `v`. The integration has two update entities, App and OS.

## Releases and updates

- `vX.Y.Z` tag: the one release stream (HACS offers the newest release, so there are no separate OS releases). `.github/workflows/app.yml` builds the aarch64 binaries and uploads a signed bundle (`pi-matrix-app-aarch64.tar.gz` + `.sig`). Units install it on their own in seconds, without a new OS image.
- The same release carries the OS: `pi-matrix-rpi4-os-<os/VERSION>.raucb` (RAUC bundle), `pi-matrix-rpi4-os-<os/VERSION>.img.xz` (card image) and `os.json` (version and checksums). No rebuild: the tag reuses the artifact of main's `os` run with the same `os/` tree (kept 30 days) after re-signing with the release key, or else the assets of the newest earlier release with that OS version. To ship a new OS: bump `os/VERSION`, merge to main, then tag `vX.Y.Z`. Units offer the OS update when the newest release carries a newer OS bundle. There are no `os-v*` tags anymore (older ones still work as a fallback).
- The app lives in `/data/app/<version>/`; `current` and `previous` symlinks pick the running one and the rollback target. A new version that does not stay healthy rolls back by itself. Details in `os/README.md`.
- The unit checks hourly and, if "Install updates nightly" is on, installs at 03:xx: the app first, then the OS.
- Bootstrap: units on OS 0.1.x only know the old single update path. Install the first split-era OS by hand once: `rauc install https://github.com/metril/pi-matrix/releases/download/os-v0.2.0/pi-matrix-rpi4.raucb` (the legacy tag), then reboot. After that both channels work.
