<p align="center">
  <img src="https://raw.githubusercontent.com/metril/ha-pi-matrix/main/custom_components/pi_matrix/brand/logo.png" alt="pi-matrix" width="380">
</p>

# pi-matrix

Raspberry Pi 4 controller for a HUB75 LED matrix case: two chained 64x64 panels (one 128x64 picture), a WS2812B strip and two 5 V PWM fans, controlled from Home Assistant.

Status: hardware bench check passed. The app, OS image and Home Assistant integration are in progress.

- [docs/hardware.md](docs/hardware.md): pins, boot settings and panel flags the software relies on.
- [bench/](bench/): hardware test program (panels, strip, fans).
- [app/](app/): the controller (Rust crate, cross-built for the Pi with Docker).

The case, wiring and 3D-printed parts live in a separate hardware project.

Licence: proprietary, all rights reserved (see LICENSE). Third-party components keep their own licences (THIRD_PARTY.md).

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

The Home Assistant integration moved to [metril/ha-pi-matrix](https://github.com/metril/ha-pi-matrix). HACS users must switch repositories; the steps are in its [README](https://github.com/metril/ha-pi-matrix#readme) (section on migrating from metril/pi-matrix).

## Releases and updates

- `vX.Y.Z` tag: an app release. `.github/workflows/app.yml` builds the aarch64 binaries and uploads a signed bundle (`pi-matrix-app-aarch64.tar.gz` + `.sig`). Units install it on their own in seconds, without a new OS image. The job refuses to publish if `app/MIN_OS` is newer than the newest published `os-v*` release.
- `os-vX.Y.Z` tag: an OS release (`.github/workflows/os.yml`). To ship a new OS: bump `os/VERSION` (CI requires it for any change to `os/`, the helper sources or the recipe), merge to main, wait for main's `os` run, then tag `os-vX.Y.Z` on that commit (the tag must equal `os/VERSION`). No rebuild: the tag gate waits for main's checks, the release promotes main's build for that SHA, re-signs the bundle with the release key and publishes `pi-matrix-rpi4.raucb` (RAUC bundle) and `pi-matrix-rpi4-<version>.img.xz` (card image), not as `latest`. Units on OS 0.7.2 or newer pick it up on their own; OS bundles attached to the v0.1.70 to v0.1.7x app releases still count.
- The app lives in `/data/app/<version>/`; `current` and `previous` symlinks pick the running one and the rollback target. A new version that does not stay healthy rolls back by itself. Details in `os/README.md`.
- If "Install updates nightly" is on, the unit checks GitHub once a night in the 03:00 hour, with a few retries if that fails, and installs: the OS first, then the app. Otherwise it contacts GitHub only when you press "Check for updates" or "Install".
- Bootstrap: units on OS 0.1.x only know the old single update path. Install the first split-era OS by hand once: `rauc install https://github.com/metril/pi-matrix/releases/download/os-v0.2.0/pi-matrix-rpi4.raucb` (the legacy tag), then reboot. After that both channels work.
