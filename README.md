# pi-matrix

Raspberry Pi 4 controller for a HUB75 LED matrix case: two chained 64x64 panels (one 128x64 picture), a WS2812B strip and two 5 V PWM fans, controlled from Home Assistant.

Status: hardware bench check passed. The app, OS image and Home Assistant integration are in progress.

- [docs/hardware.md](docs/hardware.md): pins, boot settings and panel flags the software relies on.
- [bench/](bench/): hardware test program (panels, strip, fans).
- [app/](app/): the controller (Rust crate, cross-built for the Pi with Docker).

The case, wiring and 3D-printed parts live in a separate hardware project.

Licence: GPL-2.0 (the panel library it links, rpi-rgb-led-matrix, is GPL-2.0).
