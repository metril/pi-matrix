# Living Window: Worlds 2 + random events

This spec extends `design-spec.md` §1. Its palette, gamma, LED lint and motion rules all still apply.

## 0. Shared conventions

**Zones.** These are the zones on the 128x64 canvas:
- **CLK** 0,0,62,18: the Slab clock.
- **TMP** 100,0,28,10: the temperature.
- **CAP** 0,54,52,10: the caption.
- **FUT** 96,0,32,64: the future band, which sits under TMP.
- **SEAM**: x=63/64.

Rules for the zones:
- Inside CLK, TMP and CAP, a world may draw only low-contrast fills (at most 35% of the luminance of the overlay text) and must have no flicker.
- Random events must route around these zones, or pass *behind* the overlay's 1px Void outline.
- Exception: coral, tide, flow and lamp do not dim their base pattern in the zones (a fixed rectangle shows as a blotch, even with no text). The weather overlay instead darkens the background around the text actually drawn: 60% brightness next to each element's box, rounded corners, fading to nothing over 6 px, none for an absent element.
- FUT has a 1px divider at x=95 in Structure #2a3550. FUT renders the *forecast* inputs (wx, wind and haze 3 h ahead) using the world's own grammar.

**Data contract.** Every world reads:
- `sun` (elevation, which gives the sky ramp)
- `wx` (clear, cloudy, rain, snow or storm)
- `wind` (0–40 mph)
- `haze` (0–1)
- `lightsOn` (house lights)
- `future{wx, wind, haze}`

**Shared mappings.** These apply unless a world overrides them:
- **Sky ramp** (`sun`): night #1c2a78→#3a2a7a, dusk #ff7a3d→#e0457b, day #4aa3ff→#bfe3ff. Ramps are OKLab, quantized to 8 bands.
- **Haze** blends the ramp 0–40% toward #8fa0c0, adds ordered-dither "grain" (Bayer 4x4, density = haze·0.3), and lowers the far-layer contrast.
- **lightsOn** adds Window glow #ffc860 accents and makes the warm palette end +10% more saturated.

## 1. Research (what we take)

1. [Karl Sims, Reaction-Diffusion Tutorial](https://www.karlsims.com/rd.html): use Gray-Scott with D_A=1.0, D_B=0.5 and a 3x3 Laplacian. Sliding (f, k) morphs the pattern between spots and stripes, so data can drive the morphology. Directional diffusion gives an orientation we can tie to wind. Used for `coral`.
2. [etoulas/led-matrix](https://github.com/etoulas/led-matrix) and [nerdymark/magic-frame](https://github.com/nerdymark/magic-frame) show plasma, fire and metaballs proven on 64x64 Pi-driven panels. They use summed sines plus *palette cycling* rather than per-pixel colour maths, which is ideal for an 8-band sky ramp. Used for `tide` and `lamp`.
3. [termplasma](https://github.com/TheWingTheWong/termplasma) and [nds-forge](https://github.com/gufranco/nds-forge) use integer, table-driven effects: sine LUTs, 16.16 fixed point, and an inverse-distance table for metaballs. This is the Rust renderer recipe, with no float in the inner loop.
4. [Wikipedia: Truchet tile](https://en.wikipedia.org/wiki/Truchet_tile) and [Ned Batchelder, Truchet images](https://nedbatchelder.com/blog/202208/truchet_images): Smith quarter-arc tiles join into continuous paths, and Carlson's multi-scale tiles let density vary by region. Used for `weave`, where tile size and flip rate carry the data.
5. [Craig Reynolds, Boids](https://www.red3d.com/cwr/boids/): separation, alignment and cohesion. At most 24 agents fit the budget. This drives the bird flock, starling and fish-school events and `murmur`.
6. [Tidbyt Pixlet](https://github.com/tidbyt/pixlet) and the [forum app thread](https://discuss.tidbyt.com/t/share-pixlet-apps/84): on 64x32 displays, the successful ambient apps are a single slow loop with one data hook. This confirms the rule of one focal motion plus one event.
7. [Wikipedia: Demo effect](https://en.wikipedia.org/wiki/Demo_effect): fire and feedback filters. Doom-style heat propagation is used for `lamp` embers when lightsOn.

## 2. New worlds (10)

Five are abstract and five are scenic. Every world has: palette, composition, mapping of each data field, ambient motion, and events. Events use the format **name** mean interval / duration / conditions.

### 2.1 `tide`: Plasma Tide (abstract)

**Palette:** the sky ramp of the moment, plus foam #fff1dc at 30%, rain #6fb4ff and glow #ffc860.

**Composition:** full-bleed summed-sine plasma (4 sines with LUTs). The frame is palette-indexed into the 8 sky bands. FUT shows the same plasma remapped to the future wx ramp, with a 1px seam.

**Data mapping:**
- **sun**: sets the palette.
- **wind**: plasma phase speed 0.05→0.6 rad/s, and spatial frequency ×1→×2.
- **wx = cloudy**: lifts the bands toward Cloud #d6deef.
- **rain/snow**: 1px particles fall through the plasma (rain at 1px/33ms, snow at 1px/200ms with ±1 sway).
- **storm**: the band contrast doubles.
- **haze**: grain.
- **lightsOn**: the bottom 8 rows tint toward glow.

**Ambient motion:** palette cycling, one band per 2–8 s.

**Events:**
- **Swell**: 6 min / 8 s / any. A 1.5× amplitude wave crosses left→right at 16 px/s.
- **Eddy**: 9 min / 12 s / any. A local swirl rotates its region at 0.5 rev/s. It must not be placed in CLK.
- **Glint run**: 12 min / 3 s / sun>10°. A 3px foam streak travels 40 px/s along the crest of one band.
- **Moon pool**: 20 min / 30 s / night, clear. A soft Moon #f0ead0 disc rises 1px/s from the bottom-right (it is slow, so it is Night-OK).

### 2.2 `coral`: Reaction Script (abstract, Gray-Scott)

**Palette:**
- A-field: the sky ramp.
- B-field: #34c27e→#3b82f6 by day, and #e0457b→#ff7a3d at dusk.

**Composition:** the simulation runs at 64x32 and is upscaled 2x, so it is cheap and the pixels are chunky. It takes 8 steps per frame at 30 fps. FUT is a static "seed preview" of the future pattern.

**Data mapping:**
- **wx** selects the (f, k) preset, with a 60 s cross-morph between presets:
  - clear → spots (0.035, 0.065)
  - cloudy → labyrinth (0.029, 0.057)
  - rain → worms (0.078, 0.061)
  - snow → holes (0.039, 0.058)
  - storm → chaos (0.026, 0.051)
- **wind**: diffusion anisotropy along +x, 1.0→1.6, so the stripes lean downwind.
- **haze**: reduces the B saturation and adds grain.
- **lightsOn**: B-field peaks glow #ffc860.

**Ambient motion:** the pattern grows itself, roughly 1 px/s at the front.

**Events:**
- **Bloom seed**: 5 min / 20 s / any. Drop a 3x3 B-seed at a random point outside the zones and watch it spread.
- **Wipe**: 25 min / 6 s / any. A soft eraser bar sweeps at 20 px/s and resets A, so the pattern regrows.
- **Pulse**: 15 min / 10 s / storm. Raise f for 10 s so the pattern breathes. This is not a flash.

### 2.3 `weave`: Truchet Weave (abstract)

**Palette:**
- Arcs: the sky ramp, top colour.
- Ground cells: the bottom colour at 40%.
- Accent path: #ffd23f by day, #f0ead0 at night.

**Composition:**
- Smith quarter-arc tiles of 8 px, on a 16x8 grid, aligned so that no arc crosses the seam mid-glyph.
- Tiles in CLK, TMP and CAP are drawn at 30% so the overlay reads cleanly.
- FUT uses a different tile size per future wx.

**Data mapping:**
- **wind**: flip rate, 1 tile per 4 s at calm up to 3 tiles/s at 40 mph. A flip is a 2-frame turn.
- **wx**: sets tile size and style:
  - clear: 8 px arcs
  - cloudy: 8 px with doubled lines
  - rain: diagonal (classic Truchet) tiles, plus falling drops
  - snow: 4 px multi-scale (Carlson), plus snow particles
  - storm: mixed 4/8/16 px
- **haze**: line brightness drops and grain appears.
- **lightsOn**: closed loops fill with glow at 25%.

**Ambient motion:** a 1px "current" dot travels the connected arc paths at 6 px/s, with 3 dots.

**Events:**
- **Long road**: 8 min / 15 s / any. The longest connected path lights up sequentially at 12 px/s in the accent colour.
- **Cascade**: 12 min / 4 s / wind>10. A diagonal wave of flips runs at 1 tile per 120 ms.
- **Knot**: 20 min / 30 s / any. A 4x2 block rearranges into a closed loop, holds, then dissolves. It is slow, so it is Night-OK.

### 2.4 `flow`: Wind Field (abstract, flow-field particles)

**Palette:**
- Trails: sky ramp bands 4–8.
- Heads: #fff1dc.
- Rain #6fb4ff and snow #d6deef.

**Composition:**
- 300 particles follow a curl-noise field (3D noise, where the z axis is time). Trails fade over 1.5 s.
- FUT holds a separate particle set driven by the future wind and wx.

**Data mapping:**
- **wind**: particle speed 2→30 px/s, and the field bias rotates toward the actual wind bearing if it is available (otherwise +x).
- **wx**:
  - cloudy: particle count ×0.6 and trails desaturate.
  - rain: an extra 120 vertical streaks.
  - snow: heads become 1px flakes that are slow and wobbly.
  - storm: the field scale halves, giving turbulence.
- **haze**: shorter trails and grain.
- **lightsOn**: a warm attractor glows softly in the bottom-left corner, below CAP.

**Ambient motion:** the field itself.

**Events:**
- **Gust front**: 7 min / 5 s / any. A band of ×3 speed sweeps across.
- **Vortex**: 15 min / 20 s / wind<20. The field forms a slow whirlpool at a random point.
- **Lantern**: 25 min / 40 s / night or lightsOn. A single glow mote rides the field at 2 px/s (Night-OK).

### 2.5 `lamp`: Glow Lamp (abstract, metaballs)

**Palette:**
- Blobs: dusk #ff7a3d→#e0457b, or day #4aa3ff→#bfe3ff.
- Background: the night-sky ramp at 40%.
- Embers: the Doom-fire ramp, built from saturated #e0457b→#ffd23f only, so no browns.

**Composition:**
- 5 metaballs rise and fall inside the central column x=20–92, avoiding CLK by staying at y>20 while x<62.
- FUT shows 1–3 blobs. Blob size encodes future wind, and blob colour encodes future wx.

**Data mapping:**
- **sun**: sets the palette.
- **wind**: blob speed 1→6 px/s and the number of blob splits.
- **wx**:
  - cloudy: blobs grey toward Cloud shade #7484a8.
  - rain: small droplet blobs detach downward.
  - snow: blobs freeze to a hexagonal outline for a moment.
  - storm: 7 blobs, faster.
- **haze**: the iso-threshold softens and grain appears.
- **lightsOn**: an ember bed (Doom-fire, 6 rows tall) appears along the bottom-right, x 54–95.

**Ambient motion:** blob convection.

**Events:**
- **Merge**: 6 min / 8 s / any. Two blobs fuse and split.
- **Bubble**: 10 min / 6 s / any. A tiny blob rises the full height at 8 px/s.
- **Settle**: 30 min / 60 s / night. All blobs sink and rest (Night-OK).

### 2.6 `alpine`: Alpine Pass (scenic)

**Palette:**
- Peaks #2a3550 / #8fa0c0, with snowcaps #fff1dc.
- Meadow #34c27e, tram cable #2a3550.
- Cabin glow #ffc860.

**Composition (y bands):**
- Sky 0–30.
- Jagged far peaks 18–40, keeping the peaks below CLK.
- A tram cable runs diagonally from (8,44) to (94,22), and the gondola cabin travels along it.
- Meadow 44–64.
- A chalet sits at x 70–84.

**Data mapping:**
- **sun**: sets the sky and the alpenglow, a pink rim on the peaks when the sun is between 0° and 6°.
- **wind**: the gondola sways ±1 px and the meadow grass flicks.
- **wx**: snow plumes blow off the peaks when snowing; clouds settle into the valleys when cloudy; rain veils; storm darkens the peaks and makes the gondola stop.
- **haze**: the far peaks fade.
- **lightsOn**: the chalet windows glow.

**Ambient motion:** the gondola runs every 4 min, 1 px per 300 ms, only in daytime.

**Events:**
- **Eagle soar**: 9 min / 25 s / day, clear. It circles at 3 px/s with 2 wing frames at 2 Hz.
- **Avalanche puff**: 40 min / 6 s / snow. A white dust plume grows on a far slope.
- **Marmot**: 15 min / 8 s / day, not snow. It pops up from the meadow and looks around.
- **Ibex on the ridge**: 20 min / 30 s / dawn or dusk. A silhouette walks the ridge at 1 px/s (Night-OK).

### 2.7 `rail`: Prairie Line (scenic)

**Palette:**
- Plain #34c27e at dusk-tinted levels.
- Rails #2a3550, telegraph poles #1f5566.
- Train body #3b82f6 with windows #ffc860.
- Grain elevator #8fa0c0.

**Composition:**
- Big sky 0–42.
- Horizon at y 42.
- Rail line at y 50.
- Telegraph poles every 24 px, with the seam behind a pole.
- Grain elevator at x 78.

**Data mapping:**
- **wind**: the wheat rows ripple as a sine travelling at a speed set by the wind, and the wires sag and sway.
- **wx**: anvil cumulus on the horizon when cloudy or storm; a rain curtain when raining; snow erases the rows.
- **haze**: horizon dust.
- **lightsOn**: the farmhouse window and porch light glow.

**Ambient motion:** the wheat ripple and drifting clouds.

**Events:**
- **Freight train**: 12 min / 20 s / any. It crosses at 8 px/s with lit windows at night. Night-OK only at ≤4 px/s.
- **Tumbleweed**: 10 min / 10 s / wind>15. It bounces at 10 px/s.
- **Heat-lightning**: 18 min / 2 s / storm or summer night. A distant cloud glows, 2 pulses at 1.5 Hz.
- **Pheasant flush**: 20 min / 3 s / day. Two birds burst from the field.

### 2.8 `terrace`: Rice Terraces (scenic)

**Palette:**
- Paddies: mirror strips that reflect the sky ramp.
- Bunds #34c27e.
- Mist #d6deef at 40%.
- Hut glow #ffc860.

**Composition:**
- Stepped contour terraces fill y 24–64 as curved strips, 3–5 px tall.
- A hillside hut sits at x 82.
- Sky 0–24.

**Data mapping:**
- **sun**: every paddy reflects the current sky colour, so the world becomes a sky mirror.
- **wind**: ripples in the reflections, shown as 1px horizontal shifts.
- **wx**: rain makes concentric rings on the paddies; cloudy fills the valley with mist bands; snow turns the paddies white; storm brings low cloud.
- **haze**: the mist rises.
- **lightsOn**: the hut lantern glows and reflects in a paddy.

**Ambient motion:** reflections shimmer and mist drifts 1 px per 2 s.

**Events:**
- **Heron lands**: 10 min / 15 s / day, not storm. A heron glides in, stands, then leaves.
- **Dragonfly**: 8 min / 6 s / day, warm, clear. It darts in 3 jerky hops, then hovers.
- **Firefly drift**: 15 min / 40 s / night, clear. 3–6 dim dots pulse at 0.5 Hz (Night-OK).

### 2.9 `marsh`: Boardwalk Marsh (scenic)

**Palette:**
- Reeds #1f5566 / #34c27e.
- Water: the sky ramp, darkened 30%.
- Boardwalk #8fa0c0.
- Lantern #ffc860.

**Composition:**
- A water channel winds through y 38–56.
- Reeds stand in the foreground, x 0–30 and x 70–95.
- The boardwalk vanishes toward a lantern post at x 60.
- Distant treeline at y 30–38.

**Data mapping:**
- **wind**: the reeds bend 0–3 px and cat-tails bob.
- **wx**: rain makes rings; snow gives white reed tips and an iced channel; storm makes the reeds lash; cloudy flattens the reflections.
- **haze**: the treeline fades.
- **lightsOn**: the boardwalk lantern glows and reflects.

**Ambient motion:** reed sway and water shimmer.

**Events:**
- **Duck paddle**: 8 min / 30 s / day. A duck paddles across at 1.5 px/s and leaves a V-wake (Night-OK at night as a silhouette).
- **Frog plop**: 6 min / 2 s / not snow. A ring appears and expands.
- **Geese V**: 20 min / 15 s / day. A boids flock crosses the sky above y 20, behind TMP.
- **Will-o-mist**: 30 min / 45 s / night, haze>0.3. A pale mist bank rolls through (Night-OK).

### 2.10 `aurora`: Taiga Aurora (scenic)

**Palette:**
- Spruce #1f5566.
- Aurora #34c27e→#3b82f6, with an #e0457b fringe.
- Snow ground #d6deef at 50%.
- Lodge #ffc860.

**Composition:**
- A spruce saw-tooth line at y 40–50.
- A frozen lake at y 50–64 that mirrors the aurora.
- The aurora curtain spans y 6–34, wavering behind CLK at 35% luminance.

**Data mapping:**
- **sun**: the aurora appears only below −6°. In daytime the world is a pale winter sky with ice crystals.
- **wind**: curtain fold speed and spruce sway.
- **wx**: clear gives the full aurora; cloudy hides it behind a stepped overcast; snow falls; storm brings blowing snow at 45°.
- **haze**: the aurora's saturation drops.
- **lightsOn**: the lodge windows glow and a chimney smoke column rises.

**Ambient motion:** curtain folds, 1 px per 400 ms.

**Events:**
- **Corona burst**: 20 min / 30 s / night, clear. The curtain brightens to a +25% peak with a slow ramp (Night-OK).
- **Fox trot**: 15 min / 20 s / any, snow ground. A fox trots across at 4 px/s.
- **Moose**: 30 min / 40 s / dawn or dusk. A silhouette walks the lakeshore at 1 px/s.
- **Satellite**: 12 min / 25 s / night, clear. A 1px dot drifts at 4 px/s (Night-OK).

## 3. Random events for the existing 10 worlds

Each entry gives mean interval / duration / conditions. **N** marks an event that is Night-OK.

### skyline
- **Plane with blinking beacon**: 8m / 20s / any except storm. The beacon blinks at 1 Hz. N
- **Window lights on/off**: 4m / 1s / dusk or night.
- **Pigeon flock**: 12m / 8s / day.
- **Helicopter**: 30m / 25s / clear.

### lakeside
- **Fish jump**: 7m / 2s / not snow.
- **Loon glide**: 15m / 40s / day. N
- **Canoe drift**: 25m / 60s / clear, day. N
- **Shooting star reflected in the lake**: 18m / 1s / night, clear.

### coast
- **Ship on the horizon**: 15m / 90s / any. N
- **Gull pair**: 6m / 10s / day.
- **Rogue wave spray on the rocks**: 10m / 3s / wind>15.
- **Seal head bob**: 20m / 12s / day.

### forest
- **Deer crossing**: 20m / 25s / dawn or dusk. N
- **Owl blink**: 12m / 3s / night. Two eye-blinks, slow at 0.5 Hz. N
- **Squirrel run**: 8m / 4s / day.
- **Falling leaf**: 5m / 10s / wind>5.

### desert
- **Hawk circling**: 10m / 30s / day.
- **Dust devil**: 15m / 12s / wind 8–25, day.
- **Coyote silhouette on the mesa**: 25m / 20s / dusk or night. N
- **Shooting star**: 15m / 1s / night, clear.

### snowvillage
- **Sled kid**: 15m / 10s / day, snow ground.
- **Chimney puff surge**: 6m / 5s / lightsOn.
- **Bell-tower bird**: 10m / 8s / day.
- **Window light on/off**: 5m / 1s / night. N

### harbor
- **Ferry crossing**: 12m / 60s / not storm. N
- **Bridge car stream**: 4m / 8s / any.
- **Buoy light** (always-on ambient, not an event): blinks at 0.5 Hz.
- **Cormorant dive**: 15m / 4s / day.

### farm
- **Tractor**: 25m / 40s / day, not rain.
- **Barn cat**: 15m / 6s / any.
- **Crow trio**: 10m / 10s / day.
- **Owl from barn loft**: 30m / 8s / night.

### orbit
- **Meteor streak**: 8m / 1s / any.
- **Satellite pass**: 10m / 20s / any. N
- **Station thruster puff**: 15m / 2s / any.
- **Planet-side lightning flicker**: 20m / 2s / storm. At most 2 pulses at 1.5 Hz.
- **Comet**: 60m / 120s / any. N

### reef
- **Turtle glide**: 15m / 45s / any. N
- **Fish school** (boids): 6m / 12s / day.
- **Bubble column**: 5m / 6s / any.
- **Ray pass**: 20m / 30s / any. N
- **Whale silhouette far above**: 45m / 40s / day.

## 4. Global randomness rules

1. **True randomness.** Every random decision uses the OS CSPRNG, with no seed and no PRNG reseeding. Random decisions include event choice, interval, start position, path, flock size and per-particle jitter.
   - In the mockup: `crypto.getRandomValues(new Uint32Array(n))`, with `U = (x + 1) / 2^32` so that U is never 0.
   - On the device: Rust `rand::rngs::OsRng`, or `getrandom` directly, read into a 4 KiB pool that refills when empty. This is one syscall per roughly 1000 draws, so the cost is negligible.
   - Nothing is precomputed into a loop. Ambient noise fields take their phase offsets from OsRng at world entry, and the time axis is unbounded, so no frame sequence ever repeats.
2. **Poisson scheduling.** Each world keeps one scheduler. After each event ends (or at world entry), it draws the next gap as `Δ = −ln(U) · M_eff`, where:
   - `M_eff` is the harmonic combination of the means of the events whose conditions currently hold.
   - The event is then picked with probability proportional to 1/mean.
   - The gap is clamped to at least 45 s. This gives a refractory period, so two events never land back-to-back.
   - If an event's conditions fail at fire time, it is redrawn, never queued.
3. **Caps.**
   - At most 1 random event per world at a time.
   - At most 2 moving focal points, counting the event plus the world's ambient focal motion.
   - A cool-down per event type of 2× its mean, which stops the same event repeating.
4. **Speed and flash limits.**
   - Luminance pulses ≤3 Hz, with the default at ≤1.5 Hz. No full-frame flashes; a storm flash is ≤+30% luminance with a 150 ms ramp.
   - Sprite frames ≤12 fps.
   - Translation ≤40 px/s, except meteors and shooting stars, which are ≤64 px/s for ≤1 s and fade without strobing.
5. **Zone avoidance.**
   - Spawn points and paths are sampled from the world's event mask, which is the canvas minus CLK, TMP and CAP minus 2 px.
   - Flyers that must cross a zone pass behind the overlay, which keeps its Void outline, and they are dimmed to 50% inside it.
   - No 1-px text-like detail may sit on the seam.
   - FUT gets events only if they are forecast-specific. For example, a future storm earns the heat-lightning event in FUT.
6. **Time-of-day frequency.**
   - When the sun is below −6°, every mean is ×2 (rarer), unless the event is night-native (shooting star, owl, fireflies, satellite).
   - At civil twilight, means are ×0.8, because dawn and dusk are lively.
7. **Night playlist.**
   - Only events marked N (Night-OK) may run. These events translate at ≤4 px/s, change luminance by ≤20% per second, and have no blinking above 1 Hz.
   - Their means are ×3.
   - They are rendered through the red/amber night LUT.
   - Shooting stars are disabled.
8. **Overrides.** Events pause during takeovers, banners and transitions. When a world is re-entered, the scheduler restarts with a fresh draw. It does not resume a stale timer.
9. **Renderer notes.**
   - `struct EventSched { next_at: Instant, active: Option<ActiveEvent>, cooldown: HashMap<EventId, Instant> }`, ticked once per frame.
   - Events are plain data: `{id, mean_s, dur_s, cond: Fn(&Ctx)->bool, night_ok, path: PathGen}`.
   - Use `rand_distr::Exp` or the inline `-ln(U)` formula with `OsRng`. Check the `rand`/`getrandom` major version, because `getrandom` 0.3 renamed its entry point to `getrandom::fill`.
   - The mockup mirrors this logic one-to-one in JS.
