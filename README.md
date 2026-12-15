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

Pairing on the LAN is open to denial of service: anyone on the LAN can show a pairing code for 120 s at a time and burn the 20-wrong-codes/hour budget, blocking pairing for up to an hour. Tokens already issued are unaffected. The existing limits stay.

## Home Assistant

The `custom_components/pi_matrix` integration controls a unit from Home Assistant (local push over the Pi's WebSocket).

- Install: HACS > Custom repositories > add this repository as an Integration, then install "pi-matrix".
- Pairing: start pairing on the unit, then add the "pi-matrix" integration in Home Assistant (discovered via `_pi-matrix._tcp`) and enter the code shown.
- Develop: `uv sync --frozen`, `uv run pytest`, `uv run ruff check .`.
- Models in `api_models.py` are generated from `app/openapi.json`; regenerate with `scripts/gen-py-models.sh` and commit the result.
- Releases: the `manifest.json` version must equal the release tag without the leading `v`.
