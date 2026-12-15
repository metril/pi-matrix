# pi-matrix bench test

Small Rust program to check the Pi 4 hardware (two 64x64 HUB75 panels, 46 WS2812B LEDs, two UART-PWM fans) before the real app exists. GPL-2.0 (it links the panel library).

**Do the meter checks first** (OE about 3.3 V, supply rails, no fan signal wired straight to a Pi pin) as described in the Software and wiring sections of the case wiring page. Boot settings from the design spec must be in `config.txt` (uart5, uart2, the three `gpio=...=op,dh` lines, audio off).

## Build

```
docker build --target out -o dist .
```

Gives `dist/pi-matrix-bench` (aarch64, glibc 2.38 at most, both C libraries linked in). `cargo test` runs the pure logic on the host without the C libraries.

## Copy and run

```
scp dist/pi-matrix-bench <user>@<pi>:
sudo ./pi-matrix-bench check
```

Panels, strip and `all` need root; `check` and the fan commands need only the dialout and gpio groups. Extra `--led-*` flags go to the panel library. Brightness defaults to 100 (`BENCH_BRIGHTNESS_MAX=1..100` lowers the cap). Output is linear; `BENCH_CIE=1` restores the CIE1931 curve. Ctrl-C or SIGTERM blanks panels and strip and leaves both fans at 100 %.

## Order

1. `check`: PASS/FAIL for both UART paths, GPIO chip, isolated core 3, `snd_bcm2835` absent, throttle flags.
2. `panels`: R, G, B, white, then "1" and "2" with up arrows (one per 64x64 half, arrows must point up, 1 on the left), border, gradient, 15 s moving pattern. Look for: right colours, correct order of the two panels, no flicker, no ghosting or missing rows. Prints achieved fps.
3. `strip`: R, G, B, a walking pixel, rainbow. Look for: all 46 LEDs, colours right, no flicker or first-LED glitches.
4. `fan 1 30`, then `fan 2 30`: the held fan slows and its RPM follows, the other stays at full speed.
5. `fans`: does the above automatically (100 % then 30 %) and prints PASS if only the held fan dropped by a clear margin.
6. `all --minutes 30`: moving panels, strip rainbow and both fans stepping 30 to 100 %. Logs every 5 s (fps min/avg, RPM, temperature, clock, throttle flags) and ends with PASS/FAIL and reasons. Flicker is not measured: watch the panels and strip by eye.

Stopping the program must send both fans to full speed. Check this by ear after Ctrl-C, after `kill`, and after `kill -9` (the UART queue holds about 160 ms, then the line idles high).
