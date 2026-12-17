# Hardware contract

What the software assumes about the hardware. The wiring, the pinout, the electrical checks and the printed case are owned by the hub75 case project; see that project's wiring page for the diagram and build steps. This page only lists what the code relies on.

Hardware: Raspberry Pi 4, RGB Matrix Adapter V3.8 (HUB75), two 64x64 HUB75 panels, a TXS0108E level shifter module, a WS2812B FCOB strip and two 40 mm 5 V 4-pin PWM fans.

## Pins

| GPIO | Header pin | Adapter hole | Function | Direction | Level / notes |
|---|---|---|---|---|---|
| (HUB75 set) | n/a | adapter HUB75 | Panels, mapping `regular` | out | 3.3 V, direct to the panels, no shifter |
| 18 | 12 | (HUB75) | Panel OE | out | Owned by the matrix library |
| 21 | 40 | P29 | Strip data | out | 3.3 V, shifted to 5 V; not GPIO 18 |
| 12 | 32 | P26 | Fan 1 PWM | out | 25 kHz, shifted to 5 V; UART5 TX |
| 16 | 36 | P27 | Fan 1 tach | in | Open-collector, 2 pulses/rev, through the shifter |
| 0 | 27 | SDA0 | Fan 2 PWM | out | 25 kHz, shifted to 5 V; UART2 TX |
| 20 | 38 | P28 | Fan 2 tach | in | Open-collector, 2 pulses/rev, through the shifter |
| 26 | 37 | P25 | Shifter OE | out | Must be driven high early in boot |
| 1, 13 | 28, 33 | none | Claimed by UART2 / UART5 | n/a | Leave unconnected |
| 3V3 | 1 | 3V3 | Shifter VCCA | power | 3.3 V only |
| GND | 39 | GND | Common ground | power | |

## Requirements

- Shifter OE (GPIO 26) must be driven high early in boot. A 10 k resistor to GND holds it low until then, so the strip and the fan signals are dead until it is high. The panel library's FM6126A init (all panel types that send an init sequence) writes every parallel chain's colour pins, and GPIO 26 is chain 3's R2 in the `regular` mapping: it is left low. The app masks GPIO 26 out of that init (`pim_set_fm6126_regs` keep bits), so neither startup nor the periodic panel reinit touches it, and holds it high after the matrix is created (bench: `fan::shifter_oe_high`). If it drops, the tach reads 0 (fan fault), the fan PWM floats to full speed and the strip goes dead.
- The fan PWM lines must sit high (100 %) whenever nothing drives them, so the fans run at full speed during boot or after a software failure.
- GPIO 1 and 13 stay unconnected.
- Fan PWM is a 25 kHz 5 V signal through the shifter. The tach is open-collector, 2 pulses per revolution, also through the shifter.
- The matrix library owns the Pi's PWM hardware, so fan PWM is made by UART bytes (250000 baud, one byte = one 25 kHz period, duty in 10 % steps; idle line = high = full speed).

## Fan UARTs

| Fan | UART | Address | TX | Also claims |
|---|---|---|---|---|
| 1 | uart5 | fe201a00 | GPIO 12 | GPIO 13 |
| 2 | uart2 | fe201400 | GPIO 0 | GPIO 1 |

## Panels

Flags: gpio mapping `regular`, rows 64, cols 64, chain 2, slowdown 5 (4 or 3 shows moving blocks and lines on the bench), panel type `FM6126A`, library brightness fixed at 100; the app applies its own output curve (setting `output_curve`: `cie1931` default, `gamma` with `gamma` 1.0-3.0, or `linear`) through an 11-bit lookup table (`app/patches/lut.patch`), with white balance and brightness folded in. Brightness scales the input before the curve, so low settings stay usable. At 100 the panels are fully lit (130 ns LSB, about 120 Hz); longer LSB only lowers refresh. Full white at 100 may exceed the J1 8 A rating: the app needs a current limit before release.

## Brightness tuning

Defaults: slowdown-gpio 5, `--led-pwm-bits=11` (all planes carry the curve output; optional `pwm_dither_bits` sets `--led-pwm-dither-bits`), LSB 130 ns, FM6126A REG12 `0xFFFE`, REG13 `0x0200` (Waveshare uses REG13 `0x0400`). Override on the device without rebuilding in `$PI_MATRIX_DATA/panel-tuning.json` (absent or invalid: defaults, with a log warning), all keys optional:

```json
{"pwm_bits": 11, "pwm_dither_bits": 1, "lsb_ns": 130, "slowdown": 5, "slowdown_data": 2, "slowdown_clock": 3, "reg12": "0xFFFE", "reg13": "0x0400"}
```

Sweep with `pi-matrix-panel-test` (stop the app first: `systemctl stop pi-matrix.service`, restart it afterwards). It shows a pattern for `--seconds` (default 30), starting from the defaults plus the JSON file:

```
pi-matrix-panel-test --pattern white --lsb-ns 200 --pwm-bits 9 --slowdown 5 \
  --slowdown-data 2 --slowdown-clock 3 --reg13 0x0400 --reg12 0xFFFE \
  --brightness 100 --seconds 20 --show-refresh
```

The app's power limiter is applied to the pattern and brightness and the resulting scale is printed; `--no-limit` bypasses it (prints a warning: full white can exceed the 8 A J1 rating). Ctrl-C ends the run cleanly and drives the panel outputs off.

Patterns: `white`, `gray50`, `bars`. Compare by eye or a phone camera at fixed exposure; keep the refresh from `--show-refresh` above about 100 Hz and watch for flicker, ghosting and colour shifts. Write the winner to `panel-tuning.json`.

## Panel recovery

The FM6126A chips cannot be read back, so after a power dip they can stay dark while the app runs. The app re-sends their config every `reinit_interval_s` seconds (default 60, 0 = off, set in `panel-tuning.json`; the `panel_reinit` power setting, default true, HA switch "Panel re-setup" and web Health page, turns the periodic re-send off; the refresh thread does it between frames) and, regardless of that setting, immediately when the `rpi_volt` hwmon alarm (`in0_lcrit_alarm`, needs `CONFIG_SENSORS_RASPBERRYPI_HWMON`) clears. Dips are counted and shown as `undervoltage` in stats (web Health page, HA "Supply dip" sensor); absent hwmon reads as unknown. With that driver built in, the firmware's sticky since-boot `get_throttled` bits 16-19 are cleared every ~2 s, so they only cover the last few seconds (the app uses bits 0 and 2 only). Check by eye that a reinit does not glitch: `pi-matrix-panel-test --reinit-every 2`.

## Strip

46 WS2812B FCOB LEDs (287.5 mm, 23 segments), colour order GRB, data on GPIO 21, DMA channel 10.

## Power limits

- The 5 V supply is 8 A or more, plugged into HAT J1 (rated 8 A).
- Each VH-4 lead is rated 4 A: lead A feeds panel 1 and both fans, lead B feeds panel 2, the strip and the shifter.
- Hence the panel brightness cap of about 50 %.

### Panel current measurements and limiter model

Raw readings were taken on the whole adapter board (both panels plus the Pi) powered from USB-C only, barrel jack unplugged, with the same full white on both panels, linear mode:

| Brightness | 25 % | 50 % | 68 % | 85 % | 100 % |
|---|---|---|---|---|---|
| Total (A) | 1.5 | 2.3 | 2.8 | 3.3 | USB-C supply cut out |

Per panel is about (total - 0.7 A Pi) / 2, so 25 % is 0.4 A, 50 % 0.8 A, 68 % 1.05 A and 85 % 1.3 A. The default curve adds about 10 % margin, extrapolates 100 % and sets a small fixed draw at 0:

| Brightness | 0 (fixed) | 25 % | 50 % | 68 % | 85 % | 100 % (extrapolated) |
|---|---|---|---|---|---|---|
| Per panel (A) | 0.1 | 0.5 | 0.85 | 1.15 | 1.4 | 1.7 |

Adapter board (Seengreat RGB Matrix Adapter Board V3.8) schematic: each panel output P3/P4 is fused by F2/F3 (F-SMD1812-4A) from VM-IN. The Pi 5 V comes from VM-IN through 0R links R8/R9, unfused, so it shares the rail. Inputs are the DC-044 barrel jack and USB-C, ORed through an AO4407.

These are the default `panel_curve` points (settings `power`, editable on the web Health page). For content with mean pixel level m (0..1) at brightness b a panel draws `curve(0) + (curve(b) - curve(0)) * m` for the linear output curve (other curves use the mean light output of the lookup table, relative to the curve's full-white output, and the current at the equivalent linear brightness, so they never estimate higher) (piecewise-linear, clamped at the ends); a panel at brightness 0 is off. The limiter picks the largest brightness b' <= b for which every budget holds: J1 total (both panels + strip - Pi reserve) and each lead (panel A alone; panel B + strip). The brightness scale is b'/b; if even brightness 0 does not fit, the minimum is used. The curve needs 2-16 points with rising brightness (0-100) and non-decreasing amps. Example: with the default curve, two panels full white at 100 with no strip draw about 3.4 A, inside the 5.5 A J1 allowance, so nothing is limited.

`limiter_enabled` (default true; HA switch "Power limiter", web Health page) turns dimming off: the scale is then 1.0, the estimate is still shown, and the engine logs a warning. J1 is rated 8 A and full-bright content can exceed it.

## Safety

- Never take power from the Pi 5 V pin. Only the 3.3 V wire to the shifter's VCCA comes from the Pi.
- Never power the Pi from USB-C while J1 is live.
- Power off before changing any wiring.
