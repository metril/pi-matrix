# Living Window: renderer handoff spec (pi-matrix)

**Sources:**
- `SPEC_A`: [living-window-design.md](living-window-design.md). Palette, fonts, scenes S1–S14, playlists, P0–P3, strip.
- `SPEC_B`: [living-window-worlds-2.md](living-window-worlds-2.md). The 10 new worlds, events, randomness rules.
- `REF`: [app/lw-ref/matrix-sim.js](../../app/lw-ref/matrix-sim.js). Source of truth for pixels; it wins where it disagrees with the specs, except for the decisions in §0.

## 0. Goal, non-goals, overriding decisions

**Goal.** Replace the 9x15 text pages with the Living Window:
- a persistent World layer with 20 worlds
- the 14 scenes from SPEC_A
- playlists Home, Laundry, Night and Ride
- P0–P3 interrupts
- a strip driven by the active scene
- a RAM-only image pipeline
- per-unit clock settings with NTP status
- one structured data contract pushed by HA

It renders at 60 fps on the Pi 4 with the 11-bit CIE1931 LUT shipped in v0.1.15.

**Non-goals.**
- No GPU or shader runtime; SPEC_A's "shaders" are CPU functions.
- No Aseprite import until a scene needs it; REF's string-row sprites are enough.
- No live asset reload.
- No "demo" event rate on the device; it exists only in REF.
- No grid/solar flow.
- No PTP hardware timestamping; the Pi 4 has none. Software PTP (§7) shipped in v0.1.47 with OS os-v0.4.0.
- User pages, playlists and notifications keep working unchanged.

**Decisions that override SPEC_A and SPEC_B.**
- **D1, colour.** The gamma LUT is done (v0.1.15 `output_curve` cie1931, 11-bit). Colours are authored in sRGB. The pipeline ends in this order:
  1. Lint lift: 0x30, or 0x60 in Night.
  2. The OKLab floor, L ≥ 0.22, for lit pixels. True black stays black. Pixels with any channel above 150 skip the floor (REF `floorPass`). The Night clock is exempt (`nofloor`).
- **D2, seam.** The seam between the two panels is physically visible. No Mote or Glyph run may straddle x=63/64, and marquee clips stay within one panel. Slab may cross the seam only where REF does it (hero clock and temperature).
- **D3, clock.** Clock settings and time sync are in §7.
- **D4, washer and dryer.** Driven by real HA data; see §4.
- **D5, air and energy.** Real entities; see §10. There is no grid/solar flow.
- **D6, images.** Images never touch the SD card. See §6, which includes ephemeral page media.
- **D7, randomness.** All randomness comes from the OS CSPRNG (`getrandom::fill`, already used in `api/auth.rs`) through a 4 KiB pool.
  - Event gaps are Poisson-distributed, at least 45 s apart, one event at a time.
  - At night, mean gaps double, except for night-native events.
  - The Night playlist allows only N events, with means ×3.
- **D8, rotation.** A setting with four modes; the default is fixed `skyline` until the user picks.

## 1. Architecture changes (repo map)

| Area | File(s) | Change |
|---|---|---|
| New renderer | `app/src/lw/` (new): `mod.rs` (Director), `gfx/{canvas,color,font,fonts_data,sprite,dither,prim,particles,tween}.rs`, `world/{mod,shared,<20 worlds>}.rs`, `events.rs`, `rotation.rs`, `scenes/*.rs`, `sched.rs`, `strip.rs`, `ephem.rs`, `data.rs` (contract and derivations), `image.rs`, `rng.rs`, `testcards.rs` | All new. Pure code; the only I/O is the fetch worker in `image.rs`. The worlds live in the `app/worlds/` crate (`pi-matrix-worlds`); `events.rs`, `rng.rs`, `m.rs` and `gfx/{canvas,color,particles,tween}.rs` in `app/worlds/kit/`. All are re-exported under `lw`; the lint, floor and tone passes stay in `app/src/lw/gfx/color.rs`. |
| Engine | `engine.rs` | `Buffers` gains `lw: Option<lw::Director>`, owned by the render thread (no locks in the hot path). `render_drawable` gets a `Drawable::Lw(LwMode)` arm that calls `director.render(now, wall_clock, &LwInputs, &mut Frame) -> LwOut { strip: Option<[[u8;3];46]>, brightness_scale: f32 }`. `brightness_scale` (Night 15%, REF's 0.65) multiplies `out.brightness` before the power limiter. Never scale RGB. |
| Resolver | `display.rs` | `Content::Playlist{id}` with `lw-auto\|lw-home\|lw-laundry\|lw-night\|lw-ride` resolves to `Drawable::Lw`. Notifications still preempt. While Lw is active, a non-urgent text notification renders as a P1 banner, or as a corner icon in Night. |
| Inputs | `engine.rs` `FrameInputs` | Add `lw: Arc<LwInputs>` (data snapshot, settings, revision). It is cloned per frame as a cheap Arc clone. |
| State | `state.rs` | `Mutex<Arc<LwData>>`, RAM only. Add a 1 Hz chrony/adjtimex poll to the existing poll thread. Allow temporary media in pages. Stop persisting `patch_data`-only changes (§6). |
| Models / settings | `models.rs`, `settings.rs` | `Settings.living_window: LwSettings` with `#[serde(default)]`, plus a `migrate_value` default. Add `StripEffect::Scene`. |
| API | `api/mod.rs`, new `api/lw.rs` | Endpoints in §5. `/capabilities` gets `api_version: 2` and `living_window: true`. Regenerate `openapi.json`, `web/src/schema.d.ts` (the HA integration in metril/ha-pi-matrix regenerates its models from `openapi.json`). |
| Strip | `render.rs` `strip_pixels` | User effects are unchanged. `StripEffect::Scene` uses the Director's strip. |
| Bins | `app/src/bin/lw-sim.rs` (new, no `hw` feature) | Offline simulator (§11 M1). |
| OS | defconfig plus rootfs overlay preset | chrony replaces systemd-timesyncd (§7). |
| Reference | `app/lw-ref/matrix-sim.js` (vendored REF), `render.mjs`, `scenarios.json`, `fixtures/*.png` | Parity harness (§12). |
| HA | In metril/ha-pi-matrix (`custom_components/pi_matrix/`): new `living_window.py`; changes to `config_flow.py` (options step), `select.py`, `binary_sensor.py`, `sensor.py`, `switch.py`, `button.py`, `services.py`, `services.yaml`, `strings.json` | §10. |

**Dependencies.**
- New: `ureq` 3 with `rustls` and `webpki-roots`, used blocking on a worker thread. It must pass `cargo deny`.
- Already present and reused: `getrandom` 0.3, `image`, `sha2`.

## 2. Rendering core (`lw/gfx`)

**Canvas.**
- 128x64 `[u8;3]` with a clip rect.
- Port REF's primitives one-to-one: `px` with alpha, `addpx`, `rect`, `hl`, `vl`, `line`, `disc`, `ring`, `arc`, `sprite`, `vgrad`, `polyFill`, `blockResolve`, `dissolve`, `moonDisc`, `halo`.
- Positions are integers. f32 is for maths only, rounded exactly as REF rounds.
- Port REF's `hsh`, `wnoise` and `noise3` in f64 so static geometry matches.

**Frame order** (fixed, as in REF `worldFrame` and `renderFrame`):
1. World draw.
2. futBlend: the world re-rendered with the future state into a second canvas, columns 88..127 only, using a Bayer ramp `r=(x-88)/16`.
3. The active random event, clipped to x<95, through REF's zone-aware `ep` helpers.
4. Scene foreground and overlay (CLK, TMP, CAP) with a 1px Void outline (coral, tide, flow and lamp: no caption backing).
5. P1 banner.
6. Transition mix.
7. Night amber LUT.
8. Sync dot.
9. Lint lift.
10. Floor.

Worlds take a `Viewport{x0,x1}` so futBlend renders only 40 columns. The future world keeps its own state (REF `c.st._fut`).

**Colour (`color.rs`).**
- `toLab`, `fromLab`, `mixLab`, `grad(stops,t,bands)`.
- The `P` palette and the 32 `MASTER` colours, as `const`.
- `floorColor`, exactly as REF: shrink chroma ×0.8, at most 10 iterations. Memoize it in a per-Director `HashMap<u32,u32>`.
- Runtime floor is a setting, `living_window.floor{day=0.50, night=0.22, chroma_boost=1.6}`, tuned on the panel (which sits behind a light diffuser; in daylight anything below about sRGB 100 reads as off). The lift scales chroma by min(L_new/L_old, chroma_boost). REF parity keeps 0.22 and boost 1.0.
- Adaptive floor (`floor.adaptive`, default off; `lux_low` 3, `lux_high` 25, `0 < lux_low < lux_high <= 100000`). With a fresh `ambient{lux}` block (RAM only, TTL 600 s, from an optional HA illuminance sensor), the day/night weight is `w = clamp((ln lux − ln lux_low)/(ln lux_high − ln lux_low), 0, 1)` and is smoothed with a 120 s time-constant EMA (dt clamped to 5 s; initialised from the time-of-day weight when it becomes active, so no jump; lux <= 0 gives 0) and replaces the time-of-day weight; lm and boost mix by `w` as before. The Night scene still forces the night values. With adaptive off, or lux missing or stale, behaviour is the time-of-day weighting unchanged.

**Fonts.**
- Generate `fonts_data.rs` once with a node script (`app/lw-ref/gen-fonts.mjs`) from REF's `MOTE_SRC`, `GLYPH_SRC` and `buildSlab()`, and commit the result.
- API: `measure(font,str,scale)` and `text(font,str,x,y,col,TextOpts{align,outline,glow,glow_color,bevel,scale})`.
  - 1px tracking.
  - Slab bevel: +15% top, −20% bottom.
  - Glow ring at 35%.
- Seam guard:
  - Under `cfg(any(test, feature="sim"))`, `text()` records Mote and Glyph straddles into a `SeamLog`.
  - In release, `place_label()` picks a candidate x that avoids the seam (REF Energy: `[centre, 63-w, 65]`).
  - `marquee(..)` asserts its window stays within one panel. It scrolls at 20 px/s with a 1.5 s pause.

**Sprites.** REF string-row sprites with a palette map, flip and alpha. Animate at 8–12 fps, driven by `t`.

**Particles.** Fixed-capacity SoA pools: rain, snow, bubbles, sparks, flow (300 + 120), and boids (≤24). No allocation per frame.

**Tweens.**
- Ease-out-cubic: 300 ms in, 200 ms out.
- Odometer digits: 220 ms per digit, staggered 40 ms. Shipped only for the clock in the weather scene's overlay (Slab digits). Night and the test cards change digits instantly.
- `breath(t)`: ±8% over 6 s.
- Value→colour ramps: `tempColor`, `pmCol`, the power-zone ramp.

**Dither.** Bayer 4x4 (REF `BAY`) for dissolves, futBlend, haze grain and images. Floyd–Steinberg is used only in the image pipeline.

**Transitions.** All ported from REF:
- dissolve, 500 ms
- blockResolve, 16→8→4→1 blocks over 900 ms
- banner slide, 12 px in 250 ms
- crossfade into Night, 3 s

**Budget.**
- p99 render time ≤6 ms per frame on the Pi 4, for every scene including futBlend.
- No allocation in `render`.
- Image work never runs on the render thread.
- Expose `lw.render_us{avg,p99}` in `/state`.

## 3. World engine, events, rotation

**World trait.**
```rust
trait World { fn id(&self)->WorldId; fn init(rng)->State;
  fn draw(&self, st:&mut State, q:&WorldCtx, vp:Viewport, cv:&mut Canvas);
  fn events(&self)->&'static [EventDef]; fn strip(&self, cv:&Canvas)->[[u8;3];46] /* default sampleRows(38,44) */ }
```
`WorldCtx = { el_deg, tod: day|dusk|night, wx: clear|cloudy|rain|snow|storm, sky (twelve scenes, §5), wind_mph, haze 0..1, lights_on, future:{wx,wind,haze}, sun_xy, moon{phase,xy}, season, t, dt }`

**The 20 worlds**, one file each, ported from REF `worlds[id]`. `init` sets ambient phase offsets from the RNG.
- REF `WORLD_IDS1`: skyline, lakeside, coast, forest, desert, snowvillage, harbor, farm, orbit, reef.
- REF `WORLD_IDS2`: tide, coral, weave, flow, lamp, alpine, rail, terrace, marsh, aurora.

**Twelve skies.** `Sky` is `clear|partly|windy|cloudy|fog|rain|downpour|hail|sleet|snow|lightning|storm`. A world says whether it draws all twelve (`World::all_skies`, default no; the 20 worlds below do not and ignore the sky). For one that does, `wx` is the sky reduced to five states (partly, windy → clear; fog → cloudy; downpour, hail → rain; sleet → snow; lightning → storm), and it gets no +3 h band. A missing sky is filled from `wx` (clear with wind ≥ 20 mph is windy). A world may also cap the brightness floor for its frame (`World::floor_cap`, 0..1, default 1; the app uses the lower of the two), so a space scene can keep true black.

**Future band.**
- `future` defaults to the current weather.
- futBlend runs only when `future.wx != wx` (REF `wnorm`: `fx` is null when they match).
- Blend over x 88..104, fully future from x 104.
- Draw `+3H` in Mote, colour Text-2, only when the future differs.

**Events (`events.rs`).**
- `EventDef{id, mean_s, dur_s, night_ok, night_native, no_night, cond, start, draw}`. Port REF `EVD`, `evTick`, `evFire`, `evGap`, `evMean` and `evOk` exactly, without the `demo` branch.
- Gap = `max(45, -ln(U)/Σ(1/mean_eff))`. If no event is eligible, retry after 60 s.
- Choose by weight 1/mean. Exclude the last event and any event still cooling down (cool-down = 2×mean).
- Never queue events.
- Pause during takeovers, banners and transitions. Re-entering a world starts a fresh scheduler.
- Night playlist: `night_ok` events only, means ×3, drawn through the amber LUT.
- `U = (x+1)/2^32`.

**RNG.**
- `trait Rand { fn u32(&mut self)->u32 }`.
- `OsPool`: 1024 u32 values refilled by `getrandom::fill`. This is the only implementation in the device binary.
- `Seq`: a scripted sequence, available only under `cfg(any(test, feature="sim"))`.
- A test asserts that non-test builds use `OsPool`.

**Rotation (`rotation.rs`).** Setting `lw.rotation.mode`:
- `fixed`: uses `fixed_world`, default `skyline`.
- `daily_shuffle`: one world per local day, drawn from a shuffled bag over `pool`.
- `season`: lists for winter, spring, summer and autumn. Seasons follow meteorological months, with the hemisphere taken from the latitude. Shuffle daily within the list.
- `random_loop`: a new world at every Home loop, never the same one twice in a row. `worlds_in_a_row` (1-20, default 1) makes a Weather turn show that many different worlds, each for Weather's Home loop duration. A new-photo or print insert comes in between two of them. Changing the number alone draws no new world.

The bag lives in RAM only. By itself the world changes at the Home loop boundary (and inside a Weather turn of several worlds), with a 500 ms full-frame dissolve.

**Manual steps** work in every mode, also while paused (the new world stays paused; a loop boundary, date change or rotation settings edit under a pause changes nothing, and night, laundry, ride or a `show` returns to the held scene).
- Previous returns through a history of 32; Next then goes forward again before drawing. A new draw or a rotation settings change forgets what was stepped back from. With nothing to return to, either takes another world of the list.
- A step gives the world Weather's full duration, and brings Weather up if something else shows. In a turn of several worlds it takes the place of the showing one.
- `fixed` steps through `pool` in order and returns to `fixed_world` at the next loop. Daily and seasonal modes keep a stepped world for the rest of the day.
- In every mode, a list with no other world steps through all worlds; the next loop returns to the list.

### 3.x Converted worlds

Besides the 20 `classic` worlds, written in Rust, there are worlds converted from JS mockups. They draw all twelve skies, have no +3 h band, and are listed by the API with their `style`.

- `app/worlds/kit` (`pi-matrix-worlds-kit`): drawing code, the `World` trait and `rt.rs`, the runtime of the converted code.
- `app/worlds/styles/<style>`: one crate per style, generated. Never edit its `src/`.
- `app/worlds` (`pi-matrix-worlds`): the registry (`WORLD_IDS`, `WORLD_META`, `make_world`) and the classic worlds.
- `app/worlds/mockups`, `app/worlds/convert`: the sources and the converter.

The app builds a converted world on a second thread when it is first asked for (`World::prepare`), from the current time of day, sky and wind. Until it is ready the old world keeps moving, with its events held, and the dissolve starts when the new one is in. Coming from another scene, that scene stays on screen. After 3 s the new world is mounted anyway and draws a plain sky until it is built; at app start, with nothing to keep, it does so at once. The last world asked for wins. The default rotation pool and the season defaults hold classic worlds only, so a converted world runs only when it is picked. An older app version rejects a saved setting that names a world it does not know.

How to add a style: see "Adding a style" in `app/worlds/convert/README.md`.

## 4. Scenes and data inputs

Each scene implements `Scene`: `draw(&mut st, &SceneCtx, &mut Canvas)`, `strip()`, and the flags `nofloor`, `lint` and `bright`. Port the REF `scenes.<name>` bodies; SPEC_A §2 is commentary only.

| Scene | REF | Inputs | Notes |
|---|---|---|---|
| S1 Weather-Sky | `weather` + `drawOverlay` | weather, ephem, `air.outdoor_pm25`→haze, `lights_on`, clock | Caption: the first change of `wx` in the next 12 h (`RAIN 3PM`), otherwise the sky drawn: `CLEAR`, `PARTLY CLOUDY`, `WINDY`, `CLOUDY`, `FOG`, `RAIN NOW`, `DOWNPOUR`, `HAIL NOW`, `SLEET NOW`, `SNOW NOW`, `LIGHTNING`, `STORM NOW` (with the hysteresis of §5; a hail shower in a storm is named only in worlds that draw it). Forecast words are the same without `NOW`, and `PARTLY` for partly cloudy. Hi/lo from today. |
| S2 Almanac | `almanac` | ephem | Day-length delta computed locally. |
| S3 Calendar | `calendar` | `calendar.events[≤3]` | Countdown and urgency computed on the device. A P1 banner at T−10 min. Marquee window x 66..125. |
| S4 Washer | `washer`, `washState`, `timeline`, `indeterminate` | washer block | State machine below. |
| S5 Dryer / split | `dryer`, `dryerSplit`, `typicalBar` | `dryer{running, since}` | Elapsed time against a typical 60 min (setting). |
| S6 Printer | `printer` | printer block (optional) | Only while printing. HA maps generic printing, paused, finished and error states. |
| S7 Vacuum | `vacuum` | vacuum block (optional) | A brief missing blip falls back to the status sensor. |
| S8 Energy | `energy` (circuit bar, sparkline, UPS row) | energy block | On battery: P0 plus the REF outage mode. Sparkline = RAM ring of 48 half-hour means of `house_w`, optionally seeded by `energy.history_48`. |
| S9 Air | `air` | air block | Conditional: indoor ≥12, outdoor ≥35, or fan speed 3. Speed = `ceil(pct/33.4)` clamped to 1..3. |
| S10 Sentinel | `sentinel`, `banner`, `bigIcon` | house block, `energy.on_battery_any` | Priorities in §9. |
| S11 Now Playing | `nowplaying` | media block, image slot `now_playing` | Recolour from adaptive swatches. |
| S12 Gallery | `gallery` (`MASTER`, `kmeansPal`, `quantPhoto`) | image slot `gallery` | Palette (`fixed`/`adaptive`) and dither (`bayer`/`fs`) are settings (§6). No captions. Fed by the Mosaic display client (`app/src/lw/mosaic.rs`): the panel joins the group over a WebSocket; the webhook (§13 A1) is not built. A 20 s slot after Energy while a photo under 12 h old exists; a new photo is a P3 insert. |
| S13 Ride | `ride` | ride block | HUD with a 64-sample power history. Zones by %FTP (`ftp_w` setting, default 200): <55, <75, <90, <105, ≥105. 20 s summary card at the end, with the estimated FTP (best 20 min average × 0.95) for rides of 20 min or more; `ride.est_ftp_w` is in `/lw/state` and an HA sensor. |
| S14 Night | `night` (`bright 0.65`, `lint 0x60`, `nofloor`) | moon from ephem, tomorrow's weather, clock | Colon always steady. |

**Washer state machine** (`lw/scenes/washer.rs`, fed raw values).

States:
- `Idle`.
- `Detecting`: program is `"detecting..."`. Show:
  - Glyph `Detecting`
  - Slab `floor(elapsed_s/60)` with `MIN IN`
  - `LOCKS IN ~12M`
  - the indeterminate bar
- `Running{program}`: the program has locked and `total_min` is present.
- `Done`.

Rules:
- **Playhead.** `p = clamp(elapsed_min/total_min, 0, 1)`, made monotonic: `p_shown = max(prev, p)`.
- **Reset** when the state returns to Detecting or Idle, or when `elapsed_s` drops by more than 300 s.
- **Remaining.** `time_remaining_min` if present, otherwise `total − elapsed`. When it is ≤0 and the cycle isn't done, show `<1` + `MIN LEFT` / `FINISHING`. Never show 0.
- **Finish time** = now + remaining, in the clock format.
- **Segments** come from `washer_programs.rs` (§13 A2). An unknown program gets one segment named after the program, scaled to `total_min`.
- **Done**: see §13 A3.
- **Dryer:** `running` plus `since` (from HA `last_changed`).
- **Names.** No separate washer or dryer name sanitizing step. Program text goes through the shared display-safe text path.

## 5. Data contract and API

**Recommendation: HA pushes, the unit derives.**
- HA already holds the unit's bearer token, so the unit needs no HA token.
- Pushes are event-driven, within ~1 s.
- HA stays a thin forwarder (role→entity mapping, normalization). Stateful logic lives in tested Rust.
- **Ephemeris on the unit:** sun and moon (`ephem.rs`, NOAA/Meeus, ±1 min) from `lw.site{lat,lon}`. HA sets the site once from `hass.config`.
- **Weather from HA:** HA's weather entity, current plus hourly via `weather.get_forecasts`, so the unit needs no API keys or internet access.
- **Derived on the unit:**
  - `wx` from the condition
  - `future` = the forecast hour nearest now+3 h
  - `haze` from outdoor PM2.5

**Endpoints.** Bearer auth, JSON, utoipa, nothing persisted unless noted.

| Method / path | Purpose |
|---|---|
| `PUT /lw/state` | Full snapshot. HA sends it on connect, on a `boot_id` change (new on every start of the app), and every 15 min. |
| `PATCH /lw/state` | Merge per block: a present block replaces the stored one; `null` clears it. Returns `{rev}`. |
| `GET /lw/state` | The raw blocks plus `derived`: wx, future, haze, ephem, washer state, active P0/P1, world and scene, block ages. |
| `PUT /lw/images/{slot}` | Raw image bytes, ≤4 MiB. Slots: `now_playing`, `gallery`, `printer`. RAM only. |
| `POST /lw/images/{slot}/fetch` | `{url, focus?:{x,y}}`. The unit fetches the image (§6). |
| `POST /hooks/mosaic` | Mosaic's cycle webhook. Bearer auth: Mosaic sends `Authorization: Bearer <token>` as a custom header (§13 A1). |
| `GET /lw/time` | Sync status (§7), also mirrored in `/state.time`. |
| `GET/PUT /lw/settings` | `LwSettings`. Persisted in `settings.json`; the only SD write. |
| `GET /lw/catalog` | Worlds, scenes, events, test cards, playlists. |
| `POST /lw/control` | `{action: next_scene \| show{scene, world?, state_override?, hold_s} \| trigger_event{id} \| pause_events{on, minutes?} (deprecated alias of `POST /display/pause`) \| test_card{id, hold_s} \| release}`. |
| `POST /display/pause` | `{on, minutes?}` (1-1440; omit for no limit). Pauses the whole display: playlists hold their page, the Living Window holds its scene and world and starts no events. Notifications still show, then the held item returns, still paused. `POST /display/step` still moves one item and keeps the pause. Its `target: auto` moves the world while the Weather scene shows one, else the scene; `scene` and `world` say which. All answer 409 while an alert takes over. `DisplayStatus` carries `paused` and `paused_until` (unix s, absent for an open pause, never in the past). `LwStatus.events_paused_until` is deprecated and mirrors `paused_until`. RAM only: a restart clears it. |

`/state` adds `boot_id`, `lw:{rev, scene, world, playlist, render_us}` and `time`.

**Snapshot.** Every block is optional. Times are RFC 3339. Strings are ≤64 characters and lists ≤8 items. Block TTLs: weather 3 h, air 30 min, energy 5 min, ride 10 s, everything else 24 h.

```json
{
 "site": {"lat": 41.76, "lon": -72.6},
 "lights_on": true, "night_force": false,
 "weather": {"condition": "rainy", "temp_c": 12.4, "wind_mph": 9, "wind_bearing": 220,
   "precip_mm_h": 2.4, "visibility_km": 16,
   "today": {"hi_c": 17, "lo_c": 9}, "tomorrow": {"condition": "sunny", "hi_c": 14},
   "hourly": [{"t": "...", "condition": "cloudy", "temp_c": 13, "wind_mph": 7, "precip_prob": 40}]},
 "air": {"indoor_pm25": 8, "outdoor_pm25": 14, "fan_pct": 66, "preset": "Smart", "filter_pct": 23},
 "energy": {"house_w": 1247, "circuits": [{"key": "s1", "label": "S1", "w": 542}],
   "ups": [{"name": "SH", "charge_pct": 100, "load_pct": 0, "runtime_min": 24, "on_battery": false}],
   "on_battery_any": false, "history_48": []},
 "washer": {"state": "running", "program": "detecting...", "elapsed_s": 410,
   "time_remaining_min": null, "total_min": null},
 "dryer": {"running": true, "since": "..."},
 "calendar": {"events": [{"title": "Dentist", "start": "...", "end": "...", "all_day": false}]},
 "media": {"state": "playing", "title": "...", "artist": "...", "duration_s": 241,
   "position_s": 37, "position_at": "...", "art_rev": 3},
 "house": {"alarm": "disarmed", "leaks": [{"label": "Washer", "wet": false}],
   "garage": [{"label": "Garage", "open": true, "since": "..."}],
   "windows": [{"label": "Bedroom", "initial": "B", "open": true}], "hvac_running": true},
 "printer": {"state": "printing", "progress_pct": 62, "eta_s": 2700, "layer": 142, "layers": 310, "nozzle_c": 215, "bed_c": 60},
 "vacuum": {"state": "cleaning", "battery_pct": 80, "area_m2": 23},
 "ride": {"active": true, "watts": 212, "cadence_rpm": 88, "speed_kph": 31, "elapsed_s": 1820}
}
```

**Derivations.**

| HA condition | wx |
|---|---|
| sunny, clear-night, windy* | clear |
| partlycloudy, cloudy, fog (fog also adds 0.3 haze) | cloudy |
| rainy, pouring, hail | rain |
| snowy, snowy-rainy | snow |
| lightning, lightning-rainy, exceptional | storm |

`precip_mm_h` (current rain rate) and `visibility_km` are optional; `unknown` and `unavailable` read as absent.

| HA condition | sky |
|---|---|
| sunny, clear-night | clear |
| partlycloudy | partly |
| cloudy | cloudy |
| windy, windy-variant | windy |
| fog | fog at visibility ≤ 1.0 km or unknown (stays up to 1.5 km), otherwise cloudy |
| rainy | rain; downpour at ≥ 7.6 mm/h (stays down to 6.0) |
| pouring / hail / snowy / snowy-rainy | downpour / hail / snow / sleet |
| lightning | lightning when `precip_mm_h` is known to be 0, otherwise storm |
| lightning-rainy, exceptional | storm |

- **Windy:** wind ≥ 20 mph also turns clear, partly or cloudy into windy; it ends below 16 mph.
- **Hail shower:** while the sky is storm, a 45–75 s hail shower comes on average every 25 minutes of storm. A display pause freezes it. The pushed data and `/lw/state` stay storm; only the sky a world is given changes.
- `derived.sky` carries the sky (null when unknown).

- **Haze:** 0 below 12 µg/m³, then rises linearly to 0.5 at 35 µg/m³ and 1.0 at 75 µg/m³.
- **tod** from sun elevation: day above 6°, dusk −6°..6°, night below −6°.

## 6. Image pipeline (RAM only)

`lw/image.rs` runs one worker thread fed by a bounded channel of depth 2. A newer job for the same slot supersedes the queued one.

1. **Fetch.** http or https, 10 s timeout, at most 3 redirects, ≤4 MiB, `image/*` only. Optional `lw.images.allowed_hosts`.
2. **Decode.** Decode in memory with `media::limits()`, first frame only.
3. **Crop.**
   - Gallery: 2:1, at `focus` if given, otherwise at the max gradient-energy window, otherwise centred.
   - Album art: 1:1, centred.
4. **Downscale.** Integer-area downscale to 128x64 (gallery) or 56x56 (art).
5. **Treatment.**
   - Art: SPEC_A S11 steps 3–8.
   - Gallery: palette mode `fixed` uses `MASTER`. Mode `adaptive` uses OKLab k-means with K=24, k-means++ seeded from `OsPool`, and recolours the strip and caption. Dither with Bayer at 0.35 (or FS, by setting), and lift shadows to the Structure level.
6. **Output.** `Arc<Indexed{w,h,px,pal,swatches}>`.

**Cache.**
- LRU of 8 entries, keyed by `sha256(bytes)` + treatment.
- **Nothing touches disk:** no temp files, no `MediaStore::add`.
- Test: run the pipeline with `PI_MATRIX_DATA` set read-only and assert that no files are created.

**Ephemeral page media.**
- `put_page` accepts temporary media.
- `Page` gains `ephemeral: bool`. If the media is missing, the page draws blank and reports `media_missing`.
- `PageData` patches go to RAM only. `library.json` is flushed only when the structural revision changes: track `struct_rev` separately from `data_rev`. Calls to `set_page_data` must cause no periodic SD writes.
- This fixes the "one 1.9 KB write" seen during the test-card session.

## 7. Clock and time sync

**Settings (`lw.clock`).** `h12` (default true), `seconds` (false), `lead0` (false), `colon: steady|blink` (steady; blink is 1 Hz at 50% duty).

**Rendering** follows REF `drawClock`:
- AM/PM in Mote at the top-right of the Slab digits; seconds at the bottom-right.
- Night forces the colon steady.
- A 2x2 amber dot (`#8a5a00`) at (1,1) on every scene while `synced=false`. It is drawn before lint and the floor.

**Sync with chrony.**
- Packages: `BR2_PACKAGE_CHRONY=y`, `BR2_PACKAGE_JQ=y`; remove systemd-timesyncd.
- `/etc/chrony.conf` contains:
  - `sourcedir /run/chrony.d`
  - `makestep 1 3`
  - no `driftfile` and no `dumpdir`, so nothing is written to the SD card
- At boot `chrony-sources` writes `/run/chrony.d/pi-matrix.sources` from `living_window.time`: `server <h> iburst prefer` per `primary` (max 4), `server <h> iburst` per `backup` (max 8). If the settings file or `time` is absent it seeds primary `time1.google.com` and backups `time2..4.google.com`. If no valid server remains (empty lists or only invalid hosts) it also uses the seed, because without an RTC the unit must never boot with no sources. The app writes the same file and follows the same rule.
- The NM dispatcher `20-chrony-dhcp` adds DHCP NTP servers as backups in `/run/chrony.d/dhcp-<iface>.sources` unless `dhcp_backups` is false (default true). The app rewrites these files and runs `chronyc reload sources` on change.
- **Defaults are seeded once, then user config wins.** Clearing every server falls back to the seed. `unconfigured` means chrony reports no reachable sources; the amber dot shows.

**Status.**
- `synced` comes from `libc::adjtimex` (STA_UNSYNC clear and maxerror < 1 s), checked at 1 Hz.
- Details come from `chronyc -c tracking` and `chronyc -c sources`, every 30 s with a 2 s timeout.

```json
GET /lw/time -> {"synced": true, "source": "ntp|ptp|none", "state": "ok|unsynced|unconfigured",
  "server": "...", "stratum": 3, "offset_ms": 0.4, "root_dispersion_ms": 2.1, "last_update_s": 64,
  "ptp": {"enabled": false, "state": null}}
```

**Software PTP** (optional, off by default).
- Setting: `lw.time.ptp{enabled, interface: "eth0", domain: 0}`.
- When enabled, run `ptp4l -S -s -i eth0` and switch chronyd to `-x`, so only one process disciplines the clock.
- Status from `pmc`.
- Expect roughly 10–100 µs accuracy, which is invisible on a 1 s clock. It is offered only because the user asked. Disabled on Wi-Fi.

## 8. Strip

`StripEffect::Scene`:
- The Director returns 46 colours from the scene's `strip()`, ported from REF: `sampleRows(38,44)` for worlds; fill, chase and breathe for the washer; comets for Energy.
- **Night:** off, except one amber LED at 5% while a P1 alert is active.
- **P0:** the whole strip in Danger, pulsing at 1 Hz.
- **P1:** the 6 end LEDs in Warn.
- Strip brightness = 0.6 × panel brightness, after `brightness_scale`, and still subject to the power limiter.
- Never flash faster than 3 Hz.

## 9. Scheduler and interrupts (`lw/sched.rs`)

**`lw-auto` playlist choice (P2).**
- Priority order: Ride (`ride.active`) > Laundry (washer not Idle, dryer running, or a done-hold) > Night (window, default 21:30–07:00, or `night_force`) > Home.
- In the Night window, laundry done shows as a P1 corner icon.
- Pinning `lw-<name>` disables P2 switching. P0 still preempts.

**Loops** (SPEC_A §3).
- **Home:** Weather 20 s, Almanac 10 s, Calendar 12 s, Energy 12 s, Gallery 20 s, then conditional cards at 8–12 s each. Now Playing is inserted after Weather and after Energy, 15 s each time.
- **Laundry:** washer, dryer or split for 30 s, then Weather for 10 s.
- **Night:** the Night clock only.
- **Ride:** the HUD only, plus a 20 s summary at the end.

**Interrupts.**
- **P0:** alarm triggered, any leak sensor wet, or `on_battery_any`. Takes over in every playlist (Night at 40% brightness) with a 1 Hz pulse.
- **P1:** garage open more than 10 min, a window open while `hvac_running`, an event within 10 min, or laundry done. Shows as an 8 s banner every 60 s. Night shows a corner icon only; Ride shows nothing.
- **P3:** a new gallery image or music starting. Inserted as the next Home scene.

**Transitions.** Dissolve within Home, block-resolve into takeovers, slide for banners, crossfade into Night. Events pause during all of them.

## 10. Settings and HA integration

**`LwSettings`** (persisted):
- `enabled`
- `site{lat,lon}`
- `clock{h12,seconds,lead0,colon}`
- `time{primary[≤4], backup[≤8], dhcp_backups=true}`: seeded time1 / time2–4.google.com (see §7)
- `temp_unit: auto|c|f` (default auto: follows HA's unit system, re-pushed on change; `/lw/state` carries `units{temp}`)
- `rotation{mode,fixed_world,pool[],seasons{},worlds_in_a_row}`: modes fixed (default, `skyline`), daily_shuffle, pool, seasons. Each list holds at most as many ids as there are known worlds. Omitted from settings.json while default; `GET/PUT /lw/settings` always return it. Rotation progress is RAM-only.
- `night{enabled=true,start,end,brightness_pct=15}`: `enabled=false` never enters Night on its own; an explicit night force still works. Exposed as a web toggle and an HA switch.
- `gallery{palette: fixed|adaptive, dither: bayer|fs}`: since v0.1.35 it also holds the photo look (presets `natural` and others), tone map, tone curve, fine-tuning, feature downscale and blue-noise dither. The Natural look uses the Hable tone curve (v0.1.43). Photo look presets and the Living Window gap controls arrived in v0.1.42.
- `images{allowed_hosts[]}`
- `mosaic{base_url, group_id, endpoint_id="pi-matrix", api_key}`: no default; the client runs only while Living Window is enabled and base_url, group_id and api_key are all set. `api_key` is write-only (GET returns `has_api_key`; a blank key on a PUT keeps it, `clear_api_key` forgets it). `gallery{palette, dither}` and `images{allowed_hosts<=8}` complete the set. The unit fetches images only from the Mosaic host and `allowed_hosts`, over https unless the host is on the LAN, pinning the resolved address, with at most 3 re-checked redirects, 10 s and 4 MiB. Validated as an http(s) URL. Editable via `PUT /lw/settings`, the web UI settings page and the HA options flow. Never hard-code or document a real address.
- `dryer_typical_min=60`
- `ride{ftp_w=200}`: an HA number and a web Ride section. The estimated FTP is read-only.

**HA changes.**
- **Device layout.** From v0.1.41 the Living Window entities sit on their own HA child device of the unit. It needs HA 2026.9 or later, and existing entities are migrated in place. New Living Window entity ids carry the `<unit> living window` prefix; ids that already exist keep their name. Niche photo entities are off by default, and the options flow is a menu.
- **`living_window.py`** (new, modelled on `info_pages.py`):
  - An options-flow step with entity selectors per role; nothing hard-coded.
  - `async_track_state_change_event`, normalize, debounce 1 s per block, then `PATCH /lw/state`.
  - Full `PUT` on setup, on a `boot_id` change, and every 15 min.
  - `weather.get_forecasts` (hourly and daily) on change and every 30 min; `calendar.get_events` (24 h window) every 5 min.
  - When `entity_picture` changes, fetch the art with the existing `services._fetch_image` and `PUT /lw/images/now_playing`.
- **select:**
  - The playlist select lists the built-in `lw-*` playlists too (`GET /playlists` returns them with `builtin: true`).
  - New selects: world (a fixed world, or `rotation`), temperature unit (auto/c/f), media player (from the options-flow list), rotation mode, gallery palette, colon mode.
  - Media players: the options flow takes one or more in priority order; the first one playing wins. Nothing hard-coded.
- **switch:** enabled, night mode, 12h, seconds, leading zero.
- **binary_sensor:** `time_synced`.
- **sensor:** `clock_offset_ms`, `time_source`, `lw_scene`, `lw_world`, ride estimated FTP.
- **button:** pause/resume events (scene stepping is the main device's previous/next buttons).
- **service:** `lw_control`.
- **No HA entities for `output_curve` or `gamma`;** they are set once on the unit.

**Role map for this install**, used as the setup checklist:

| Role | Entity |
|---|---|
| washer.state | `sensor.washer_state` (enum: off, idle, starting, running, paused, user_paused, ending, finished) |
| washer.program | `sensor.washer_program` |
| washer.elapsed_s | `sensor.washer_elapsed_time` (s) |
| washer.time_remaining_min | `sensor.washer_time_remaining` |
| washer.total_min | `sensor.washer_total_duration` |
| dryer.running | `input_boolean.dryer_running` (`last_changed` → `since`) |
| air.indoor_pm25 | `sensor.smartmi_air_purifier_pm2_5` |
| air.outdoor_pm25 | the outdoor air-quality integration's PM2.5 sensor (picked in the options flow; its ID contains a location, so never commit it) |
| air.fan | `fan.airmega_400s` (`percentage`, `preset_mode`; has no PM2.5) |
| energy.house_w | `sensor.house_power_w` |
| energy.circuits | servers_1/2, desktop_1/2, apc, tv `*_electric_consumption_w`; appliances = `sensor.total_appliance_power_usage` |
| energy.ups | the 5 NUT units (battery %, load %, status OL/OB) |
| energy.on_battery_any | `binary_sensor.ups_on_battery_any` |
| house.alarm | `alarm_control_panel.alarmo` |
| house.garage | `cover.ratgdo32disco_door` |
| house.windows | members of `binary_sensor.hvac_guard_openings` |
| house.leaks | `binary_sensor.washer_leak_detector` and the sink leak sensors |
| weather | `weather.pirateweather` (current temp, wind, cloud cover); `weather.khfd_daynight` (NWS) as the hourly forecast fallback |
| calendar | the user's personal Google calendar entity and `calendar.family` (picked in the options flow; never commit the personal entity ID, because it contains an email address) |
| printer | `sensor.a1mini_*` (offline at audit; units unverified) |
| vacuum | `vacuum.roborock_s7_maxv`, `sensor.s7_maxv_*` |
| media | the user picks the media_player(s) |
| ride | `sensor.merach_s29_bridge_bike_*`, `input_datetime.bike_workout_started` |

**Tests** in `tests/test_living_window.py`:
- Cover normalization, debounce, the full push on reboot, and forecast mapping.
- Extend `tests/fake_pi.py` with the `/lw/*` routes.
- They must stay fast under `pytest -n auto`, with no real timers.

## 11. Phased delivery

Each milestone shipped on its own. Living Window stays behind `lw.enabled=false` by default.

- **M1: offline simulator and core. Shipped, v0.1.16.**
  - `lw/gfx`, fonts, colour (lint + floor), `rng.rs`, the skyline world, S1 overlay, S14 Night, S4 Washer (all states via injected data), the Fonts scene.
  - `lw-sim render --scene … --world … [--sky …] --state s.json --t 5 --zoom 8 [--look raw|led] [--gif] --out x.png`, plus `lw-sim sheet`.
  - The parity harness (§12).
  - No runtime change.
- **M2: on the panel. Shipped, v0.1.16.**
  - The Director in the engine, built-in playlists, `/lw/state`, `/lw/settings`, `/lw/control` and `/lw/catalog`.
  - Ephemeris, clock settings, chrony with the sync dot and `/lw/time`.
  - Home with Weather and Almanac, plus Night. `StripEffect::Scene`.
  - HA: forwarder for weather, site and lights, plus the playlist select.
- **M3: shipped, v0.1.17 and v0.1.18.** All 20 worlds, futBlend, events, rotation (pool and seasons in the web UI and HA options), and `lw-sim bench`.
- **M4: shipped, v0.1.19 to v0.1.28.** Washer, Dryer, Laundry, Energy, Air, Calendar, Sentinel (P0/P1), P2 auto-switching, and the HA forwarder for these blocks. Later in the range: floor spread, an adaptive floor from an HA illuminance sensor, and an Energy legend ordered by watts.
- **M5: shipped, v0.1.30 to v0.1.43.** RAM image pipeline, Gallery, the Mosaic client, Now Playing with album art, ephemeral page media, RAM-only `PageData`. Also i18n glyphs (v0.1.33), photo tuning and looks (v0.1.35 to v0.1.43), and the web reorganisation (v0.1.38 to v0.1.40).
- **M6: shipped, v0.1.44 to v0.1.46.**
  - v0.1.44: Printer and Vacuum scenes.
  - v0.1.45: Ride with its summary card, FTP setting and estimate.
  - v0.1.46: odometer digit roll (weather overlay clock only), night mode switch, HA child device, unit-prefixed new entity ids.
  - v0.1.47 (with os-v0.4.0): software PTP client, off by default. chrony keeps the clock until a grandmaster is stable for 20 s, takes it back after 60 s without one, with a 5 min hold doubling to 1 h. Domain 0, UDPv4 by default; interface auto (first wired port; eth0 or end0).

Each milestone bumps `Cargo.toml` and ships through the signed updater. chrony arrived with the M2 OS image.

## Deviations from this spec

- The Natural photo look uses the Hable tone curve.
- The Living Window HA device is a child device (min HA 2026.9), migrated in place.
- New Living Window entity ids get the `<unit> living window` prefix.
- A night mode on/off setting, switch and web toggle were added.
- Ride has an `ftp_w` setting and an estimated FTP.
- The odometer roll applies only to the weather overlay clock. Night and the test cards stay instant.
- Washer and dryer name sanitizing was dropped.
- PTP: ptp4l starts in monitor mode (free_running) and takes the clock only after the 20 s gate; status is in /lw/time `ptp`, an HA switch and time-source sensor, and the web Time servers fold.
- The Mosaic webhook (§13 A1) was not built; the panel joins the group over a WebSocket instead.

## 12. Verification

**Rust tests.** nextest, parallel, no sleeps, with `now` injected.
- Unit tests:
  - OKLab round-trip; `floorColor` against REF golden values; lint; Bayer
  - font metrics; the seam guard (every scene × state × 3 values of `t`, with an empty `SeamLog`)
  - the washer state machine
  - wx/haze/future mapping; ephemeris (±1 min against NOAA)
  - Poisson gaps ≥45 s, cool-downs and Night filtering over 10⁵ draws with `Seq`
  - rotation bags; P0–P3 arbitration; snapshot validation and TTLs
  - the zero-SD-write image test

**Parity with REF.**
- `app/lw-ref/render.mjs` loads the vendored REF with a stub `window` and a stubbed `crypto.getRandomValues` fed from the same `Seq`.
- For each scenario in `scenarios.json` it calls `PM._render` and writes PNG fixtures (framebuffer after lint and floor) plus the strip as JSON.
- The fixtures are committed, and CI regenerates them and fails on any diff.
- Rust comparison:
  - Deterministic scenes (Fonts, Night, Washer, Energy, Calendar, Air, overlay): exact match, except up to 0.5% of pixels may differ by ΔE_OK ≤0.01.
  - Worlds and events: mean ΔE_OK ≤0.02, and at least 97% of pixels within 0.05.
- `lw-sim sheet --diff` produces heatmaps of the differences.

**Performance.** `lw-sim bench` on the host as a regression guard, plus `/state.lw.render_us` on the device. Target: ≤6 ms p99.

**On-panel test cards** (`POST /lw/control {"action":"test_card","id":…,"hold_s":120}`):
- **Hold each card on the panel and ask the user its question while it is showing**, not after restoring.
- Message the user's design session (`Pi-matrix views redesign`) before starting, so it can relay the questions, or ask them directly.
- Record the answers in the PR. If an answer fails, that becomes a tuning task before the milestone can close.

| Phase | Card | Question |
|---|---|---|
| M2 | seam: Mote, Glyph and a marquee next to x=63/64 | "Is any letter split across the panel gap? Does the scrolling text stay on one panel?" |
| M2 | floor: rows at L 0.18…0.30, plus a black row | "Which rows can you see from your usual distance? Does the black row stay fully off?" |
| M2 | palette | "Is Text warm white rather than blue? Are Structure navy and Skyline teal clearly different? Does anything look brown or muddy?" |
| M2 | sky: day, dusk and night ramps | "How many bands can you count in each? Any visible flicker?" |
| M2 | fonts | "Can you read the small labels from across the room? Which characters look ambiguous?" |
| M2 | clock: each format option, then the unsynced dot | "Is this the format you want? Can you see the amber dot in the top-left?" |
| M2 | night, at 15% with the room dark | "Readable from bed? Too bright? Any blue?" |
| M2 | strip-map: a bright column sweeping across | "Does the lit strip LED stay under the bright column?" |
| M5 | text_i18n: CJK, Hangul, Greek, Cyrillic, accents, symbols and colour emoji (3 pages) | "Is every glyph legible and none cut off at the seam? Do long lines scroll inside one panel?" |
| M3 | each world × time of day × weather, plus a forecast-differs case | "Does the right edge read as 'weather coming'? Is any motion jittery or flashy?" |
| M3 | storm flash | "Is the lightning comfortable?" |
| M4 | washer states, dryer, split | "Do the timeline and minutes match the washer?" |
| M4 | energy, P0 and P1 samples | "Is the alert obvious but not alarming at night?" |
| M5 | gallery fixed vs adaptive on 3 photos; album art | "Which palette mode do you prefer? Are the shadows blotchy?" |

## 13. Answers to earlier open questions (from code and HA audit; confirm with the user only if they're wrong)

**A1. Mosaic webhook** (screensaver repo `app/services/sync_manager.py` `_trigger_webhooks`).
- On trigger `image_cycle`, Mosaic POSTs JSON to a configurable URL.
- Payload fields are selectable per webhook: `group_id`, `event_type`, `timestamp`, `current_images` (a list of relative image paths, one per connected endpoint), `cycle_number`, `settings`, `browser_count`.
- Mosaic supports **custom headers**, so set `Authorization: Bearer <unit token>` and use normal auth. This replaces the secret-path idea.
- Its optional HMAC (`X-Webhook-Signature: sha256=` over `json.dumps(payload, sort_keys=True)` with Python's default separators) isn't needed. If you ever verify it, re-serialize exactly as Python does rather than hashing the raw bytes.
- Image URL = `{mosaic.base_url}/api/image/{quote(path)}`. Mosaic can resize server-side (`?width=128&height=64&mode=…`), which cuts fetch size.
- Use `current_images[0]`, or the one for a configured endpoint.
- Whether the base URL is http or https is unknown, so support both. The user supplies the base URL; never guess it.

**A2. Washer programs** (ha_washdata, GE dial top-loader).
- `sensor.washer_program` values: `Autosoak 15`, `Autosoak 30`, `Cottons Heavy`, `Cottons Light`, `Cottons Medium`, plus `off` and `detecting...`.
- Known motor-on main-wash lengths: Heavy ~12 min, Medium ~9, Light ~6.
- Autosoak 30 = wash 3, soak 12, wash 3, soak 12, then a full Cottons Heavy (~70 min total).
- Autosoak 15 = wash 3, soak 12, then Cottons Heavy (~55 min).
- Rinse and spin minutes are unknown. Use REF `PROG` (RINSE ~10, SPIN ~8) and scale every table to `total_min`, so the playhead stays right even when the step boundaries are approximate.

**A3. Washer end.**
- `sensor.washer_state` goes `ending` → `finished` → `off`/`idle`; treat `finished` as Done.
- There is no washer door contact; `binary_sensor.washer_leak_detector` is a leak sensor, not a door.
- Done holds for 30 min, or until `washer_state` leaves finished/off for a new cycle (Detecting).
- `time_remaining` can read 0 about 3 min before the end, hence `<1` / `FINISHING`.

### Critical files
`app/src/engine.rs`, `app/src/display.rs`, `app/src/state.rs`, `app/src/api/mod.rs`, `info_pages.py` in metril/ha-pi-matrix.

**A4. HA value normalization (checked against live HA).**
- Treat `unknown` and `unavailable` as null everywhere. When the washer is off, its sensors read program `off`, elapsed `0`, and remaining/total `unknown`.
- Outdoor PM2.5 may have no `unit_of_measurement`, so normalization must not require one.
- Leak sensors are several `binary_sensor`s, one per location; the role map takes a list.
- The media player is chosen in the options-flow picker; there is no default.
