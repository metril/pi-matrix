# pi-matrix redesign: "Living Window" design spec

**Concept.** The panel is a window onto a small pixel-art world: a sky, a horizon and a house skyline. Data changes that world rather than sitting on top of it. Every Home scene shares one persistent **World layer** (sky, sun or moon, weather, haze, skyline), so moving between scenes swaps only the foreground. That shared layer is what makes the system read as one coherent piece. Takeover scenes (laundry, ride, music, photo) are "rooms" with their own art, built from the same palette and fonts.

## 0. Prior art worth stealing
1. **Offline-prepared art at exact target sizes.** Crop, reduce, sharpen and palette-optimize each asset (24x22 hero, 12x12 forecast) instead of downscaling at runtime. https://github.com/Tiki-Teak/mount-vernon-tidbyt-weather
2. **Weather as an overlay layer** (rain, drizzle, storm, snow, frost), composited over any app. Layer order is background effect, then content, then overlay. https://github.com/Blueforcer/awtrix3/blob/main/docs/api.md
3. **Digits change through an in-world action.** Mario bumps a digit, Doom-fire burns it out and reignites it. It also uses temperature-mapped strip colors and 16-color GIF quantization, on the same 128x64 two-panel HUB75 format. https://github.com/jamesmrobinson/AnimatedPixelClock
4. **Per-channel gamma (about 2.2) plus tone mapping and temporal dithering in a fragment shader.** This keeps dark ramps alive on HUB75. https://github.com/bitslip6/rpi-gpu-hub75-matrix
5. **Selectable dither (none, ordered, diffuse) for album art.** Ordered dither gives the deliberate pixel-art look. https://github.com/creator-desk/divoom-64-cli
6. **Box scaling, a sharpen pass and a 1:1 crop before quantizing covers.** https://pyrosoft.pro/software/spotify-for-pixoo-64
7. **Held keyframes, a blinking colon and a Marquee for long text.** https://github.com/tidbyt/pixlet
8. **Frosted acrylic diffuser.** If you add one, 1px details blur, so keep 2px strokes on hero elements. https://hardwarehackathon.com/led-matrix

## 1. Visual system

**Grid.** Canvas is 128x64 with the panel seam at x=64. Base unit is 4px; the outer margin is 2px for full-bleed scenes and 4px for text. Standard regions:
- *Sky*: 0,0,128,46. *Ground/caption band*: 0,46,128,18, with text baseline at y=61.
- *Diptych*: L 0,0,64,64 and R 64,0,64,64. Use it for dual content and never put a glyph across x=63/64.
- *Hero slot*: 15px numerals at y=4.

**Palette.** Values are authored in sRGB; the renderer applies gamma.
| Role | Hex | Note |
|---|---|---|
| Void | #000000 | Off LEDs are the background. Mosaic's #0b0c0e maps to true black. |
| Structure | #2a3550 | Dimmest allowed tone. Anything darker vanishes after gamma. |
| Skyline | #1f5566 | Teal silhouette, not grey (grey reads muddy). |
| Text | #fff1dc | Warm white. Pure #ffffff is harsh and blue on these LEDs. |
| Text-2 | #8fa0c0 | |
| Accent | #3b82f6 | Mosaic accent |
| OK | #34c27e | |
| Warn | #e0a23a | |
| Danger | #ef5350 | |
| Sun | #ffd23f | |
| Dusk | #ff7a3d → #e0457b | |
| Day sky | #4aa3ff → #bfe3ff | |
| Night sky | #1c2a78 → #3a2a7a | |
| Cloud | #d6deef, shade #7484a8 | |
| Rain | #6fb4ff | |
| Moon | #f0ead0 | |
| Window glow | #ffc860 | |

Palette rules:
- No browns or olives; every mid-tone must be saturated.
- Gradients interpolate in OKLab and are quantized to 6–10 bands, so they look stepped rather than banded mush.
- Gamma: use a 2.2 per-channel LUT and set brightness at the driver, not by scaling RGB (scaling RGB crushes the darks).
- A lint rule rejects any colour whose max channel is below 0x30.

**Night palette** (applied automatically at 15% brightness): red and amber only, built from pure channels because mixed colours collapse at low PWM.
- Numerals #ff4a10, secondary #a02000, moon #ffb070, stars #ff6a20.
- Minimum channel value is 0x60.
- No blue: it reads harsh in a dark room and costs melatonin.

**Fonts.** All three are custom bitmap fonts, proportional, with 1px tracking.
- **Mote, 3x5** (5px caps, uppercase and digits): labels, units, forecasts.
- **Glyph, 5x7** (7px, mixed case with descenders to 9px): titles and event names.
- **Slab, 15px numerals** (9 wide, 2px strokes): every hero number. It has a built-in bevel (top row +15% lightness, bottom row −20%), an optional 1px Void outline when drawn over art, and a "glow" variant (outer 1px ring at 35% alpha) for night.
- A 2x Slab (30px) is used only for the night clock.

**Motion rules.**
- The engine runs at 60 fps, but pixel art animates at 8–12 fps (sprite frames). Only particles, shaders and tweens run at 60.
- Integer pixel positions only. Slow drift steps 1px every N ms; no sub-pixel anti-aliasing.
- Easing: ease-out-cubic, 300 ms in and 200 ms out.
- Number changes use an odometer roll, 220 ms per digit, staggered 40 ms.
- Idle "breathing": glows and progress rings modulate ±8% on a 6 s sine. Static text never breathes.
- At most two moving focal points per scene. The World layer counts as one.
- No flashing faster than 3 Hz, ever.

**Transitions.**
- *Within Home*: the World persists. The foreground does a 4x4 Bayer-dither dissolve (500 ms).
- *Into a takeover*: block-resolve (16px → 8 → 4 → 1 blocks, 900 ms).
- *Overlay banner*: slides down 12px (250 ms), holds, then slides up.
- *Night entry*: 3 s palette crossfade to the night LUT.

## 2. Scene catalog

### S1 Weather-Sky ("Window") — Home (anchor)
**Layout**
- Sky 0,0,128,46.
- Skyline 0,46,128,18: houses and trees; windows glow when indoor lights are on.
- Time: Slab, x4 y4.
- Temperature: Slab, right-aligned to x124, y4, coloured on a ramp from blue (≤0°) through text colour (20°) to dusk (≥30°).
- Hi/lo: Mote at x~96 y22.
- Forecast caption: Mote at x4 y57 in the ground band, e.g. `RAIN 3PM · H21 L12`.

**Data mapping**
- Sky gradient comes from sun elevation, using 5 keys (night, blue hour, golden, day, dusk) and OKLab lerp.
- Sun or moon: x is the fraction of the way from rise to set, mapped to 6..121. y is elevation, from the horizon (y=46) to the zenith (y=8). The sun has a 2-ring glow; the moon shows its real phase.
- Cloud cover sets the number of clouds (0–5 sprites, 3 sizes). Clouds drift with the wind at 1px per 600 ms.
- Precipitation rate sets rain particles per second, and wind sets their slant (0–30°). Snow becomes sine-wobble flakes; thunderstorms add a 2-frame lightning bolt and a sky flash (≤1 per 8 s).
- **The future lives on the right.** The x=96–127 band renders the weather 3 hours ahead. A rain curtain on the right horizon means rain is coming.
- PM2.5 haze: a dithered tint over the horizon band, at 0% below 12, 25% yellow at 12–35, and 50% orange above 35.

```
 7:42                     18°
            *  sun        H21 L12
   ~~cloud~~         ////rain
 _/\_/\_[#]_/\/\__[#]__/\__/\_
 RAIN 3PM
```

### S2 Almanac — Home
Uses the shared sky with a new foreground: a dotted arc (1-on/2-off, Structure colour) from x6 to x121, peaking at today's maximum elevation. The sun sits on the arc and the arc it has already travelled is drawn in Sun colour.
- Sunrise and sunset times: Mote at x4 and x124, y57.
- Day length: Mote, centred, `11H02 +1M`.
- Moon: a 16x16 disc at x106 y4 with the real terminator shader, plus illumination % in Mote underneath.

### S3 Calendar ("Ticket") — Home; also P1 overlay 10 minutes before an event
**Left 0,0,44,64**: a tear-off page sprite with ring binding. The weekday is in Mote, the date in Slab, and the page tears away at midnight.

**Right 48,4,76,56**
- Event title: Glyph, up to 2 lines. Longer titles marquee at 20 px/s with a 1.5 s pause.
- Countdown: Slab, `42M`, or `2:15` for longer waits.
- Countdown bar: 1px high at y58, draining.

**Urgency colour**
- More than 1 h away: Accent.
- 15 minutes or less: Warn, breathing.
- Now: OK.

If nothing is on in the next 24 h, show the next day with an event in Text-2.

### S4 Washer ("Porthole") — Laundry
**Left 0,0,64,64**: a washer front sprite. The porthole is r=20 centred at (32,34), with a progress ring of 32 segments at r=23. The ring fills Accent and turns OK on the last segment.

Inside the drum, water level, clothes sprites and bubbles rotate. Rotation speed comes from a power proxy, since the phase sensor always reads unknown:
- < 50 W: slow tumble.
- High power, or progress > 85%: spin, with a radial motion-blur ring.

**Right 66,4,58,56**
- `WASH`: Mote.
- Remaining time: Slab, `0:42`.
- `DONE 8:15`: Glyph.

When the cycle finishes, the door swings open, a sparkle burst plays, and the scene stays green until the door contact fires or 30 minutes pass.

### S5 Dryer ("Tumble") — Laundry
The same chassis in a warm palette. Inside the drum, a heat-shimmer shader runs over an orange gradient, and clothes lift and drop under gravity.

Vibration is the dryer's only signal, so there is no percentage. The ring becomes an **indeterminate comet** orbiting the drum, and the right side shows elapsed time.

**Washer and dryer both running**: diptych, washer on the left panel and dryer on the right, each a 48px porthole with its time in Slab underneath.

### S6 Printer ("Build Plate") — Home insert while printing
**Layout**
- Gantry line at y10. The nozzle sprite traverses x with a hot glow.
- Object silhouette 40x40 at x8 y14. Use the printer thumbnail as a mask if available, otherwise a generic vase. It is revealed bottom-up by progress, and the current layer row flashes Dusk.

**Right rail 70–124**
- ETA: Slab.
- `L142/310`: Mote.
- `N215 B60`: Mote.
- Progress %: Glyph, in Accent.

### S7 Vacuum ("Trail") — Home insert while running
**Layout**
- Floor 0,0,88,64: Structure-coloured floor.
- Robot sprite: 6x6.
- Trail: a lighter floor tone (#3c4a6e) left along a boustrophedon path, with coverage equal to progress, or the real map if one is exposed.

**Rail**
- Battery: 5 segments.
- Area: Slab, `m²`.
- Status: Mote, `CLEANING` or `DOCKING`.

When docking, it draws a dotted path to the dock icon.

### S8 Energy ("Flow") — Home
**Nodes** (16px icons, y20): GRID at x8, HOUSE at x56, UPS/RACK at x104.

Pixel conduits run between the nodes, and particles flow along them. Density and speed scale with watts (log scale); each particle is a 2px head with a 1px tail.
- House W: Slab, centred under the house.
- UPS: Mote, `87% 312W`.

**Load colour**: OK below 400 W, Warn below 1.5 kW, Danger above.

**On battery**: the grid conduit goes Structure-dark and particles reverse to flow UPS → house in Warn. This also triggers a P0 alert.

**Bottom 0,52,128,12**: a 24 h house-power area chart, gradient-filled, with now at the right edge.

### S9 Air card — Home, conditional (PM2.5 ≥ 12 or Airmega boost)
Uses the World with haze. Adds PM2.5 in Slab, the category word in Glyph (`MODERATE`), and an Airmega fan icon spinning at its fan speed. Colour follows a ramp from OK through Warn to Danger.

### S10 Sentinel (house state) — only when something is abnormal
- **P0 takeover**: alarm triggered, leak, or UPS on battery. Full Danger field with an icon 32x32 at x4 y16, the message in Glyph, and an elapsed timer in Slab. Pulses at 1 Hz. Shows even in Night, at 40% brightness.
- **P1 banner**: garage open more than 10 minutes, or a window open while HVAC runs. A 128x12 banner at y0 with a 10x10 icon and Glyph text, in Warn. Shows for 8 s every 60 s over any scene.
- **Home digest card** (6 s per cycle): a row of icons for every open item, e.g. garage half-open sprite with `23M`, window icons with room initials.

### S11 Now Playing ("Vinyl") — inserted while playing
**Left**: album art at 56x56, position 4,4. A record (r=26) peeks out from behind it, x40–64, and spins at a visible 33 rpm via a groove-rotation shader.

**Right 66,6,58,52**
- Title: Glyph, with marquee.
- Artist: Mote.
- Progress: 1px line at y56 with a 2px playhead.

**The whole scene recolours to the album's palette**: text uses its brightest swatch and the playhead its most saturated swatch.

**Art treatment**
1. 1:1 crop.
2. Area-average down to 56.
3. Unsharp mask.
4. OKLab k-means to 16 colours.
5. Saturation +15% and an S-curve.
6. 4x4 Bayer dither at 0.35 strength.
7. Snap near-black to Void.
8. A 1px outline in the darkest swatch.

### S12 Gallery (Mosaic tile) — Home; a new photo is shown next
**Layout**: full-bleed 128x64 with a 2:1 crop, face- or saliency-centred, falling back to centre.

**Treatment**
1. Area-average downscale.
2. Fixed 32-colour "Living Window" master palette, so photos match the system. A setting allows an adaptive 24-colour palette instead.
3. Ordered dither.
4. Lift shadows to at least the Structure level so they don't go black and blotchy.

**Entrance**: block-resolve, referencing Mosaic, then a slow Ken Burns drift of 1px per 2 s if the crop has slack.

**Caption**: optional, Mote, bottom-right, with an auto-contrast pill.

### S13 Ride HUD ("Synthwave") — Ride
**Layout**
- Perspective grid road, vanishing point (64,22). Scroll speed scales with speed.
- Horizon "mountains": the last 60 s of power drawn as bars.
- Watts: Slab, x4 y30. Colour follows the power-zone ramp, Z1 Text-2 through Z2 Accent, Z3 OK, Z4 Warn, to Z5 Danger.
- RPM: Slab, right-aligned, with a cadence ring that ticks each rev.
- Ride time: Glyph, top centre.
- Speed: Mote, bottom.

**On end**: a 20 s summary card (avg W, kJ, duration, max W) before the playlist returns to Home.

### S14 Night Clock — Night
- Time: 2x Slab in the night palette, centred.
- Moon: 12px, top-right.
- Tomorrow: a weather icon 8x8 plus the high temperature in Mote, bottom-left.
- Stars: 6, twinkling at most one per 10 s.

Nothing else moves. The colon is steady (no blink).

## 3. Playlists and priority
**Home**, about 2 min per loop:
1. Weather-Sky 20 s
2. Almanac 10 s
3. Calendar 12 s
4. Energy 12 s
5. Gallery 20 s
6. Conditional cards, 8–12 s each: Air, Printer, Vacuum, house digest

Now Playing, when active, is inserted after Weather-Sky and after Energy (15 s each).

**Laundry**: Washer, Dryer or the split view for 30 s, then Weather-Sky 10 s, repeating. The done state holds until the door opens or 30 minutes pass.

**Night** (21:30–07:00, skipped while in bed): Night Clock only. P1 alerts become a corner icon only; P0 still takes over.

**Ride**: Ride HUD only, with nothing interrupting except P0.

| Priority | Kind | Behaviour |
|---|---|---|
| P0 | Alarm, leak, UPS on battery | Takeover, preempts everything |
| P1 | Garage, window+HVAC, event in 10 min, laundry done | Banner |
| P2 | Context playlists (Laundry, Ride, Night) | Replace Home |
| P3 | New Mosaic photo, music start | Insert as next scene |

## 4. LED strip (46 LEDs)
**Global rules**
- Strip brightness is 0.6x the panel's.
- Colours are sampled from the panel through an x→LED map: 128/46, about 2.8 px per LED.

**Per scene**
| Scene | Strip behaviour |
|---|---|
| Weather-Sky, Almanac | The strip continues the sky: the horizon row is sampled and averaged per LED. Lightning flashes the strip. |
| Washer, Dryer, Printer | Fill left→right with progress in the scene colour (Accent, Dusk or Dusk). Done plays 3 OK chases, then OK breathes. |
| Energy | Comets travel along the strip at a speed ∝ watts, in the load colour. |
| Calendar | Dim Accent; at ≤ 15 minutes it breathes Warn. |
| Vacuum | A scanner dot. |
| Air card | The haze tint. |
| Now Playing | A gradient of 3 album swatches, drifting slowly. |
| Gallery | Ambilight from the photo's bottom row. |
| Ride | The zone colour, with a brightness pulse per pedal rev. |
| P0 | Whole strip Danger at 1 Hz. |
| P1 | The 6 end LEDs in Warn. |
| Night | Off, or a single amber LED at 5% when a P1 is active. |

## 5. Renderer requirements (prioritized)
**Must**
1. Layer compositor: z-order, alpha, add/screen/multiply blending, and a **persistent World layer** shared across scenes.
2. Bitmap font engine (atlas + metrics, proportional) supporting outline, shadow, gradient fill and glow. Ship Mote, Glyph and Slab.
3. Sprite atlas with Aseprite JSON import: frame tags, per-frame durations and palette swap.
4. Colour pipeline: OKLab gradients with band quantization, a per-channel gamma LUT, brightness at the driver, the night palette remap, and the minimum-level lint.
5. Particle system (rain, snow, bubbles, sparks, polyline flow), with emitter parameters bound to entities.
6. Data binding with tweens: odometer digits, eased lerps, value→colour ramps.
7. Scheduler for P0–P3 (takeover, banner, insert) and transitions (Bayer dissolve, block-resolve, slide, palette crossfade).
8. Image pipeline: fetch → crop (saliency or face, falling back to centre) → area-average → k-means or fixed palette → Bayer/Floyd–Steinberg dither → cache. It serves album art, Mosaic and the printer thumbnail.
9. Mosaic webhook endpoint that hands the image URL to the pipeline.
10. Offline simulator that renders any scene plus a mock state to a GIF/PNG at 8x zoom. This is the design loop.

**Should**
11. Shader hooks: sky, moon terminator, heat shimmer, record grooves, haze, perspective grid.
12. Ring, arc and dotted-path primitives; sparkline and area-chart widget; marquee.
13. Strip mapper (panel region → LEDs) plus strip effects (chase, comet, scanner, breathe).
14. Sun and moon ephemeris computed locally from lat/lon, so the sky doesn't depend on HA update timing.

**Nice**
15. Live-reload assets.
16. In-world digit transitions (e.g. a raindrop knocks a digit out).
17. Seasonal skyline variants (snow on the roofs, holiday lights).
