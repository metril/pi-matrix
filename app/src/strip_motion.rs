//! Strip effect `motion`: the picture's colours on the bar, plus movement. Layers: colour,
//! flow (highlights carried along at the speed things cross the picture), pouring (pulses
//! landing under whatever falls), arrivals (bright things appearing low down) and weather. All of it is composed on the LED values, which the
//! strip driver emits linearly. No allocation per frame.

use crate::lw::world::{Sky, Tod};
use crate::lw::MotionHint;
use crate::render::{PANEL_H, PANEL_W, STRIP_LEDS};
use crate::strip_sample::Smoother;
use std::f32::consts::TAU;
use std::time::{Duration, Instant};

/// Spacing of the picture comparisons, s.
const SAMPLE_S: f32 = 0.08;
/// Frames kept: flow is measured over `HIST - 1` samples.
const HIST: usize = 4;
/// Largest sideways shift searched, pixels.
const MAX_SHIFT: i32 = 12;
const DROPS: usize = 64;
/// Largest downward (or upward) movement searched between two samples, rows.
const MAX_FALL: usize = 6;
/// Samples between the two pictures compared for falling movement.
const FALL_LAG: usize = 2;
const COLOUR_TAU_MS: u32 = 150;
/// The flow pattern repeats every this many LEDs (both periods of `crest` divide it).
const CREST_LEN: f32 = 48.0;
/// The clock is wound back by this much before `f32` seconds get coarse.
const REBASE_S: f32 = 1024.0;
/// A rise of the bar's mean brightness this large is a flash.
const FLASH_D: f32 = 0.08;

type Lin = [[f32; 3]; STRIP_LEDS];

#[derive(Clone, Copy, PartialEq, Default)]
enum Kind {
    #[default]
    None,
    Splash,
    Flake,
    Gust,
    Twinkle,
    Pour,
}

#[derive(Clone, Copy, Default)]
struct Drop {
    kind: Kind,
    pos: f32,
    born: f32,
    amp: f32,
    /// LEDs per second (gusts).
    v: f32,
}

/// Small deterministic generator (xorshift32).
struct Prng(u32);

impl Default for Prng {
    fn default() -> Self {
        Prng(0x9e37_79b9)
    }
}

impl Prng {
    /// Uniform in [0, 1).
    fn f(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// Eased strength of each weather layer, 0..1.
#[derive(Clone, Copy, Default)]
struct Weights {
    rain: f32,
    snow: f32,
    sun: f32,
    night: f32,
    fog: f32,
    wind: f32,
    cloud: f32,
}

impl Weights {
    fn of(h: Option<&MotionHint>) -> Weights {
        let mut w = Weights::default();
        let Some(MotionHint {
            sky: Some(sky),
            tod,
            ..
        }) = h
        else {
            return w;
        };
        match sky {
            Sky::Clear | Sky::Partly if *tod == Tod::Night => w.night = 1.0,
            Sky::Clear => w.sun = 1.0,
            Sky::Partly => (w.sun, w.cloud) = (0.8, 0.6),
            Sky::Windy => w.wind = 1.0,
            Sky::Cloudy => w.cloud = 1.0,
            Sky::Fog => w.fog = 1.0,
            Sky::Rain | Sky::Storm => w.rain = 1.0,
            Sky::Downpour => w.rain = 1.6,
            Sky::Hail => w.rain = 1.3,
            Sky::Sleet => (w.rain, w.snow) = (0.6, 0.6),
            Sky::Snow => w.snow = 1.0,
            Sky::Lightning => w.cloud = 0.5,
        }
        w
    }

    fn ease(&mut self, to: Weights, a: f32) {
        for (v, t) in [
            (&mut self.rain, to.rain),
            (&mut self.snow, to.snow),
            (&mut self.sun, to.sun),
            (&mut self.night, to.night),
            (&mut self.fog, to.fog),
            (&mut self.wind, to.wind),
            (&mut self.cloud, to.cloud),
        ] {
            *v += (t - *v) * a;
            if (*v - t).abs() < 0.01 {
                *v = t;
            }
        }
    }
}

/// Caps brightness jumps of the whole bar to three per second, whatever causes them.
#[derive(Default)]
struct FlashGuard {
    low: f32,
    high: f32,
    up: bool,
    at: [f32; 3],
    n: usize,
}

impl FlashGuard {
    /// The factor to apply to a bar of mean brightness `l` at time `t`.
    fn limit(&mut self, t: f32, l: f32) -> f32 {
        if self.up {
            self.high = self.high.max(l);
            if l < self.high - FLASH_D {
                (self.up, self.low) = (false, l);
            }
            return 1.0;
        }
        self.low = self.low.min(l);
        if l <= self.low + FLASH_D {
            return 1.0;
        }
        // `at` holds the last three rises; the oldest is overwritten.
        let oldest = self.at[self.n % 3];
        if self.n >= 3 && t - oldest < 1.0 {
            return (self.low + FLASH_D * 0.5) / l;
        }
        self.at[self.n % 3] = t;
        self.n += 1;
        (self.up, self.high) = (true, l);
        1.0
    }
}

pub struct StripMotion {
    t0: Option<Instant>,
    t: f32,
    /// Like `t` but never wound back, for the noise.
    clock: f64,
    colour: Smoother,
    rng: Prng,
    /// Brightness of the watched rows and `MAX_FALL` either side, `HIST` frames.
    hist: Vec<u8>,
    top: usize,
    bottom: usize,
    /// Per LED: running share of samples that moved down, the strength it earns, and that
    /// strength eased.
    falling: [f32; STRIP_LEDS],
    pour_to: [f32; STRIP_LEDS],
    pour: [f32; STRIP_LEDS],
    hist_t: [f32; HIST],
    /// Frames held, newest at `head`.
    held: usize,
    head: usize,
    rows: (usize, usize),
    changed_t: f32,
    /// Flow in LEDs per second (signed) and how much to trust it (0..1).
    vel: f32,
    conf: f32,
    vel_to: f32,
    conf_to: f32,
    /// Running means of the measurements: velocity, speed and match quality.
    seen: [f32; 3],
    phase: f32,
    /// Direction of the last clear flow; drift and gusts follow it.
    dir: f32,
    /// Distance drifted by fog and cloud bands, LEDs.
    /// `f64`: it grows for as long as the bar runs.
    drift: f64,
    arrive: [f32; STRIP_LEDS],
    /// Brightest colour of each LED's columns, scaled to full.
    tint: Lin,
    /// Column of the brightest open sky, in LEDs.
    sun_at: f32,
    w: Weights,
    alive: f32,
    /// Per kind of drop: how much "rate x time" is left until the next birth.
    due: [f32; 5],
    drops: [Drop; DROPS],
    drop_n: usize,
    slow_mean: f32,
    flash: f32,
    guard: FlashGuard,
}

impl Default for StripMotion {
    fn default() -> Self {
        StripMotion::new(vec![0; HIST * PANEL_W * PANEL_H])
    }
}

impl StripMotion {
    fn new(hist: Vec<u8>) -> Self {
        StripMotion {
            t0: None,
            t: 0.0,
            clock: 0.0,
            colour: Smoother::default(),
            rng: Prng::default(),
            hist,
            top: 0,
            bottom: 0,
            falling: [0.0; STRIP_LEDS],
            pour_to: [0.0; STRIP_LEDS],
            pour: [0.0; STRIP_LEDS],
            hist_t: [0.0; HIST],
            held: 0,
            head: 0,
            rows: (0, 0),
            changed_t: 0.0,
            vel: 0.0,
            conf: 0.0,
            vel_to: 0.0,
            conf_to: 0.0,
            seen: [0.0; 3],
            phase: 0.0,
            dir: 1.0,
            drift: 0.0,
            arrive: [0.0; STRIP_LEDS],
            tint: [[1.0; 3]; STRIP_LEDS],
            sun_at: STRIP_LEDS as f32 / 2.0,
            w: Weights::default(),
            alive: 0.0,
            due: [0.0; 5],
            drops: [Drop::default(); DROPS],
            drop_n: 0,
            slow_mean: -1.0,
            flash: 0.0,
            guard: FlashGuard::default(),
        }
    }
}

fn luma(p: [u8; 3]) -> u8 {
    ((u32::from(p[0]) * 54 + u32::from(p[1]) * 183 + u32::from(p[2]) * 19) >> 8) as u8
}

fn ease(dt: f32, tau: f32) -> f32 {
    1.0 - (-dt / tau).exp()
}

fn gauss(d: f32) -> f32 {
    (-d * d).exp()
}

/// Smooth value noise in [0, 1].
fn noise(x: f64, y: f64) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let at = |dx: i32, dy: i32| {
        let mut h = (xi as i64 as i32)
            .wrapping_add(dx)
            .wrapping_mul(374_761_393) as u32
            ^ (yi as i64 as i32)
                .wrapping_add(dy)
                .wrapping_mul(668_265_263) as u32;
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        (h >> 16) as f32 / 65535.0
    };
    let ease = |v: f32| v * v * (3.0 - 2.0 * v);
    let (u, v) = (ease((x - xi) as f32), ease((y - yi) as f32));
    let lo = at(0, 0) + (at(1, 0) - at(0, 0)) * u;
    let hi = at(0, 1) + (at(1, 1) - at(0, 1)) * u;
    lo + (hi - lo) * v
}

fn mix(c: &mut [f32; 3], to: [f32; 3], w: f32) {
    let w = w.clamp(0.0, 1.0);
    for k in 0..3 {
        c[k] += (to[k] - c[k]) * w;
    }
}

/// Highlight pattern carried by the flow: soft crests at uneven spacing.
fn crest(u: f32) -> f32 {
    let a = (u * TAU / (CREST_LEN / 3.0)).sin().max(0.0);
    let b = (u * TAU / (CREST_LEN / 5.0) + 1.7).sin().max(0.0);
    a.powi(6).max(0.6 * b.powi(10))
}

impl StripMotion {
    /// Forgets the picture and everything in flight; a no-op when already reset.
    pub fn reset(&mut self) {
        if self.t0.is_none() {
            return;
        }
        *self = StripMotion::new(std::mem::take(&mut self.hist));
    }

    /// Current flow, LEDs per second (positive = towards the right).
    pub fn flow(&self) -> f32 {
        self.vel * self.conf
    }

    /// Per LED, how surely water (or anything) is falling above it, 0..1.
    pub fn pouring(&self) -> &[f32; STRIP_LEDS] {
        &self.pour
    }

    /// Animates `bar` (the colours sampled from rows `rows` of `px`) in place.
    pub fn step(
        &mut self,
        now: Instant,
        px: &[[u8; 3]],
        rows: (usize, usize),
        hint: Option<&MotionHint>,
        intensity: u8,
        bar: &mut [[u8; 3]; STRIP_LEDS],
    ) {
        if px.len() < PANEL_W * PANEL_H {
            return;
        }
        let t0 = *self.t0.get_or_insert(now);
        let mut t = now.saturating_duration_since(t0).as_secs_f32();
        if t > REBASE_S {
            self.rebase();
            t -= REBASE_S;
        }
        let dt = (t - self.t).clamp(0.0, 0.25);
        self.t = t;
        self.clock += f64::from(dt);
        self.colour.step(now, COLOUR_TAU_MS, bar);
        let rows = (rows.0.min(PANEL_H - 1), rows.1.clamp(rows.0, PANEL_H - 1));
        if rows != self.rows {
            (self.rows, self.held) = (rows, 0);
            // What the old rows showed says nothing about the new ones.
            self.forget_movement();
        }
        if self.held == 0 || t - self.hist_t[self.head] >= SAMPLE_S - 0.004 {
            self.look(px);
        }
        self.watch_flash(px, hint, dt);
        // Still or paused pictures wind everything down.
        let alive = if t - self.changed_t < 1.5 { 1.0 } else { 0.0 };
        self.alive += (alive - self.alive) * ease(dt, 0.5);
        if (self.alive - alive).abs() < 0.01 {
            self.alive = alive;
        }
        let mut to = Weights::of(hint);
        if alive == 0.0 {
            to = Weights::default();
        }
        self.w.ease(to, ease(dt, 0.45));
        let a = ease(dt, 0.35);
        self.vel += (self.vel_to * alive - self.vel) * a;
        self.conf += (self.conf_to * alive - self.conf) * a;
        if self.conf < 0.02 && self.conf_to * alive == 0.0 {
            (self.vel, self.conf) = (0.0, 0.0);
        }
        if self.conf > 0.3 && self.vel.abs() > 3.0 {
            self.dir = self.vel.signum();
        }
        self.phase = (self.phase + self.vel * dt).rem_euclid(CREST_LEN);
        self.drift += f64::from(self.dir * 4.0 * dt);
        for (p, to) in self.pour.iter_mut().zip(&self.pour_to) {
            *p += (to * alive - *p) * a;
            if *p < 0.02 && *to * alive == 0.0 {
                *p = 0.0;
            }
        }
        for v in &mut self.arrive {
            *v *= (-dt / 0.35).exp();
            if *v < 0.01 {
                *v = 0.0;
            }
        }
        let k = f32::from(intensity.min(100)) / 100.0;
        let wind = hint.map_or(0.0, |h| h.wind);
        self.spawn(dt, k, wind);
        self.compose(k, wind, bar);
    }

    fn rebase(&mut self) {
        self.t0 = self.t0.map(|t| t + Duration::from_secs_f32(REBASE_S));
        let guard = self.guard.at.iter_mut();
        let drops = self.drops.iter_mut().map(|d| &mut d.born);
        let other = [&mut self.t, &mut self.changed_t].into_iter();
        for v in self
            .hist_t
            .iter_mut()
            .chain(guard)
            .chain(drops)
            .chain(other)
        {
            *v -= REBASE_S;
        }
    }

    fn forget_movement(&mut self) {
        (self.vel_to, self.conf_to, self.seen) = (0.0, 0.0, [0.0; 3]);
        (self.falling, self.pour_to) = ([0.0; STRIP_LEDS], [0.0; STRIP_LEDS]);
    }

    /// Takes a new picture sample and reads movement, arrivals and tints off it.
    fn look(&mut self, px: &[[u8; 3]]) {
        let (y0, y1) = self.rows;
        (self.top, self.bottom) = (
            y0.saturating_sub(MAX_FALL),
            (y1 + MAX_FALL).min(PANEL_H - 1),
        );
        let n = (y1 - y0 + 1) * PANEL_W;
        let band = (y0 - self.top) * PANEL_W;
        let prev = self.head;
        self.head = (self.head + 1) % HIST;
        let cur = self.head * PANEL_W * PANEL_H;
        let all = (self.bottom - self.top + 1) * PANEL_W;
        for (d, p) in self.hist[cur..cur + all]
            .iter_mut()
            .zip(&px[self.top * PANEL_W..])
        {
            *d = luma(*p);
        }
        let cur = cur + band;
        self.hist_t[self.head] = self.t;
        self.tints(px);
        if self.held == 0 {
            (self.held, self.changed_t) = (1, self.t);
            return;
        }
        let prev = prev * PANEL_W * PANEL_H + band;
        let (mut touched, mut jumped) = (0usize, 0usize);
        for i in 0..n {
            let d = self.hist[cur + i].abs_diff(self.hist[prev + i]);
            touched += usize::from(d > 5);
            jumped += usize::from(d > 30);
        }
        if touched > 0 {
            self.changed_t = self.t;
        }
        // A cut or a flash is not movement: start over from this frame.
        if jumped * 5 > n * 2 {
            self.held = 1;
            self.forget_movement();
            self.arrive = [0.0; STRIP_LEDS];
            return;
        }
        self.held = (self.held + 1).min(HIST);
        // Arrivals: newly bright pixels in the lower half of the rows.
        let low = (y1 - y0).div_ceil(2);
        for x in 0..PANEL_W {
            let mut rise = 0u8;
            for y in low..=y1 - y0 {
                let i = y * PANEL_W + x;
                let v = self.hist[cur + i];
                if v > 90 {
                    rise = rise.max(v.saturating_sub(self.hist[prev + i]));
                }
            }
            if rise > 45 {
                let led = x * STRIP_LEDS / PANEL_W;
                self.arrive[led] = self.arrive[led].max(f32::from(rise) / 255.0);
            }
        }
        self.watch_fall();
        let (v, q) = self.measure(n);
        for (m, x) in self.seen.iter_mut().zip([v * q, v.abs() * q, q]) {
            *m += (x - *m) * 0.12;
        }
        let [v, speed, q] = self.seen;
        // 1 while every match points the same way, near 0 for swaying or falling things.
        let agree = if speed > 0.01 { v.abs() / speed } else { 0.0 };
        self.conf_to = (q * agree.powi(4) * 1.6).min(1.0);
        self.vel_to = if self.conf_to > 0.05 {
            v.signum() * (speed / q.max(0.01)).clamp(7.0, 34.0)
        } else {
            self.conf_to = 0.0;
            0.0
        };
    }

    /// The sideways shift that best explains what changed since the oldest sample.
    /// Returns LEDs per second and match quality 0..1 (both 0 without a match).
    fn measure(&self, n: usize) -> (f32, f32) {
        let span = self.held - 1;
        let old = (self.head + HIST - span) % HIST;
        let dt = self.t - self.hist_t[old];
        let (cur, old) = (
            &self.hist[self.head * PANEL_W * PANEL_H + (self.rows.0 - self.top) * PANEL_W..][..n],
            &self.hist[old * PANEL_W * PANEL_H + (self.rows.0 - self.top) * PANEL_W..][..n],
        );
        let m = MAX_SHIFT as usize;
        let mut err = [0u32; 2 * MAX_SHIFT as usize + 1];
        let mut moving = 0u32;
        let (cur, old) = (cur.as_chunks::<PANEL_W>().0, old.as_chunks::<PANEL_W>().0);
        for (c, o) in cur.iter().zip(old) {
            for x in m..PANEL_W - m {
                // Static pixels (backdrop, overlay text) get no vote.
                if c[x].abs_diff(o[x]) <= 8 {
                    continue;
                }
                moving += 1;
                for (e, v) in err.iter_mut().zip(&o[x - m..=x + m]) {
                    *e += u32::from(c[x].abs_diff(*v));
                }
            }
        }
        if moving < 24 || dt <= 0.0 {
            return (0.0, 0.0);
        }
        // err[j] compares with the old picture at x - m + j: a shift of m - j to the right.
        let Some((best, &e)) = err.iter().enumerate().min_by_key(|(_, e)| **e) else {
            return (0.0, 0.0);
        };
        let still = err[m].max(1);
        let gain = 1.0 - e as f32 / still as f32;
        if best == m || gain < 0.12 {
            return (0.0, 0.0);
        }
        let mut shift = m as f32 - best as f32;
        if best > 0 && best < 2 * m {
            let (a, b, c) = (err[best - 1] as f32, e as f32, err[best + 1] as f32);
            let den = a - 2.0 * b + c;
            if den > 0.0 {
                shift -= 0.5 * (a - c) / den;
            }
        }
        // Panel pixels to LEDs, doubled so slow water still visibly streams.
        let v = shift / dt * (STRIP_LEDS as f32 / PANEL_W as f32) * 2.0;
        (v, ((gain - 0.08) * 3.0).clamp(0.0, 1.0))
    }

    /// Finds where things are falling: per LED, whether the few columns above it match an
    /// older picture moved down better than left where it was.
    fn watch_fall(&mut self) {
        if self.held <= FALL_LAG {
            return;
        }
        const N: usize = 2 * MAX_FALL + 1;
        let old = (self.head + HIST - FALL_LAG) % HIST;
        let cur = &self.hist[self.head * PANEL_W * PANEL_H..];
        let old = &self.hist[old * PANEL_W * PANEL_H..];
        // Rows with the whole search range inside what was kept.
        let y0 = self.rows.0.max(self.top + MAX_FALL);
        let y1 = self.rows.1.min(self.bottom.saturating_sub(MAX_FALL));
        if y1 < y0 {
            (self.falling, self.pour_to) = ([0.0; STRIP_LEDS], [0.0; STRIP_LEDS]);
            return;
        }
        let mut err = [[0u16; N]; PANEL_W];
        let mut moving = [0u8; PANEL_W];
        // The same for sideways moves: a slanted pattern sliding across also "falls".
        let mut side = [[0u16; N]; PANEL_W];
        for y in y0 - self.top..=y1 - self.top {
            for x in 0..PANEL_W {
                let v = cur[y * PANEL_W + x];
                if v.abs_diff(old[y * PANEL_W + x]) <= 8 {
                    continue;
                }
                moving[x] += 1;
                // err[x][j]: the old picture moved down by j - MAX_FALL rows.
                for (j, e) in err[x].iter_mut().enumerate() {
                    *e += u16::from(v.abs_diff(old[(y + MAX_FALL - j) * PANEL_W + x]));
                }
                for (j, e) in side[x].iter_mut().enumerate() {
                    let from = (x + MAX_FALL).saturating_sub(j).min(PANEL_W - 1);
                    *e += u16::from(v.abs_diff(old[y * PANEL_W + from]));
                }
            }
        }
        // An eighth of a 7-column window must be moving: a few flakes are not a fall.
        let enough = ((y1 - y0 + 1) * 7 / 8).max(6) as u32;
        for i in 0..STRIP_LEDS {
            let mid = (i * 2 + 1) * PANEL_W / (STRIP_LEDS * 2);
            let (xa, xb) = (mid.saturating_sub(3), (mid + 4).min(PANEL_W));
            let mut sum = [0u32; N];
            let mut across = [0u32; N];
            let mut m = 0u32;
            for x in xa..xb {
                m += u32::from(moving[x]);
                for (s, e) in sum.iter_mut().zip(&err[x]) {
                    *s += u32::from(*e);
                }
                for (s, e) in across.iter_mut().zip(&side[x]) {
                    *s += u32::from(*e);
                }
            }
            let mut vote = 0.0;
            if m >= enough {
                let (mut best, mut e) = (MAX_FALL, sum[MAX_FALL]);
                for (j, v) in sum.iter().enumerate() {
                    if *v < e {
                        (best, e) = (j, *v);
                    }
                }
                let gain = 1.0 - e as f32 / sum[MAX_FALL].max(1) as f32;
                across[MAX_FALL] = u32::MAX;
                let sideways = across.iter().min().copied().unwrap_or(0);
                if gain > 0.2 && best != MAX_FALL && e * 10 < sideways.saturating_mul(9) {
                    vote = if best > MAX_FALL { 1.0 } else { -1.0 };
                }
            }
            self.falling[i] += (vote - self.falling[i]) * 0.1;
            self.pour_to[i] = ((self.falling[i] - 0.2) / 0.35).clamp(0.0, 1.0);
        }
    }

    /// Per LED, the brightest colour in the rows; and where the sky is brightest.
    fn tints(&mut self, px: &[[u8; 3]]) {
        let (y0, y1) = self.rows;
        for (i, tint) in self.tint.iter_mut().enumerate() {
            let (xa, xb) = (i * PANEL_W / STRIP_LEDS, (i + 1) * PANEL_W / STRIP_LEDS);
            let mut best = [0u8; 3];
            for y in y0..=y1 {
                for p in &px[y * PANEL_W + xa..y * PANEL_W + xb] {
                    if luma(*p) > luma(best) {
                        best = *p;
                    }
                }
            }
            let mx = best[0].max(best[1]).max(best[2]).max(1);
            *tint = best.map(|v| f32::from(v) / f32::from(mx));
        }
        // Weighted centre of the bright sky, clear of the clock and temperatures.
        let (mut at, mut sum) = (0.0f32, 0.0f32);
        for y in 0..y0.min(38) {
            for x in 0..PANEL_W {
                if y < 32 && !(52..=94).contains(&x) {
                    continue;
                }
                let v = f32::from(luma(px[y * PANEL_W + x])) / 255.0;
                let v = v.powi(8);
                at += v * x as f32;
                sum += v;
            }
        }
        if sum > 0.01 {
            let to = at / sum * STRIP_LEDS as f32 / PANEL_W as f32;
            self.sun_at += (to - self.sun_at) * 0.2;
        }
    }

    /// In a storm, a jump of the whole picture's brightness lights the bar.
    fn watch_flash(&mut self, px: &[[u8; 3]], hint: Option<&MotionHint>, dt: f32) {
        let storm = matches!(hint.and_then(|h| h.sky), Some(Sky::Storm | Sky::Lightning));
        self.flash *= (-dt / 0.12).exp();
        if self.flash < 0.01 {
            self.flash = 0.0;
        }
        // A dissolve or a sliding banner changes the brightness by itself.
        if !storm || hint.is_some_and(|h| !h.settled) {
            self.slow_mean = -1.0;
            return;
        }
        let (mut sum, mut n) = (0u32, 0u32);
        for p in px.iter().step_by(3) {
            sum += u32::from(luma(*p));
            n += 1;
        }
        let mean = sum as f32 / (n.max(1) * 255) as f32;
        if self.slow_mean < 0.0 {
            self.slow_mean = mean;
        }
        // Real lightning against a day sky lifts the whole picture by 2-4 %.
        let rise = mean - self.slow_mean;
        if rise > 0.012 {
            self.flash = self.flash.max((rise / 0.03).clamp(0.6, 1.0));
        }
        self.slow_mean += (mean - self.slow_mean) * ease(dt, 0.3);
    }

    /// An LED picked in proportion to how much is falling on it.
    fn under_fall(&mut self, total: f32) -> f32 {
        let mut left = self.rng.f() * total;
        for (i, p) in self.pour.iter().enumerate() {
            left -= p;
            if left <= 0.0 {
                return i as f32 + 0.2 + 0.6 * self.rng.f();
            }
        }
        STRIP_LEDS as f32 / 2.0
    }

    /// Births due by now, at random intervals of mean `1 / rate` (independent of frame rate).
    fn spawn(&mut self, dt: f32, k: f32, wind: f32) {
        let pace = 0.35 + 0.85 * k;
        let n = STRIP_LEDS as f32;
        let speed = 14.0 + 1.1 * wind;
        let fall: f32 = self.pour.iter().sum();
        for (i, (kind, w, rate)) in [
            (Kind::Splash, self.w.rain, 11.0),
            (Kind::Flake, self.w.snow, 3.6),
            (Kind::Gust, self.w.wind, 1.1 + wind / 25.0),
            (Kind::Twinkle, self.w.night, 1.6),
            (Kind::Pour, fall.min(1.0), 1.6 * fall),
        ]
        .into_iter()
        .enumerate()
        {
            let rate = rate * pace * w;
            if w < 0.05 || k <= 0.0 {
                continue;
            }
            self.due[i] -= rate * dt;
            while self.due[i] <= 0.0 {
                let born = self.t + self.due[i] / rate;
                let pos = match kind {
                    // Gusts start off the upwind end.
                    Kind::Gust => {
                        if self.dir > 0.0 {
                            -2.0
                        } else {
                            n + 1.0
                        }
                    }
                    Kind::Pour => self.under_fall(fall),
                    _ => self.rng.f() * n,
                };
                self.drops[self.drop_n % DROPS] = Drop {
                    kind,
                    pos,
                    born,
                    amp: 0.7 + 0.3 * self.rng.f(),
                    v: self.dir * speed * (0.8 + 0.4 * self.rng.f()),
                };
                self.drop_n += 1;
                self.due[i] += -(1.0 - self.rng.f()).ln();
            }
        }
    }

    /// A sine of wavelength `len` LEDs drifting at `speed` times the drift, seen at LED `x`.
    fn wave(&self, x: f32, speed: f64, len: f64, offset: f32) -> f32 {
        let turns = ((f64::from(x) - speed * self.drift) / len).rem_euclid(1.0);
        (TAU * turns as f32 + offset).sin()
    }

    fn compose(&mut self, k: f32, wind: f32, bar: &mut [[u8; 3]; STRIP_LEDS]) {
        let (t, w) = (self.t, self.w);
        // How much of each movement layer is on.
        // Where there is weather it is the story: falling or swaying things slant the matches.
        let wet = w.rain.max(w.snow).min(1.0);
        let calm = (1.0 - 0.9 * w.fog).min(1.0 - 0.15 * w.sun);
        let flow = self.conf * k.sqrt() * (1.0 - wet) * calm;
        let most = self.pour.iter().fold(0.0f32, |a, b| a.max(*b));
        let lively = (flow
            + most * (1.0 - 0.9 * w.wind)
            + w.rain
            + w.snow
            + 0.5 * w.sun
            + w.night
            + w.fog
            + w.wind)
            .min(1.0);
        // The picture's colour, dimmed where there is something to stand out from it.
        let base = 1.0 - k * (0.12 + 0.2 * lively + 0.25 * wet);
        let deep = 1.0 + 0.9 * k;
        let mut out: Lin = [[0.0; 3]; STRIP_LEDS];
        // Falling water shows less while rain or snow has the bar, and hardly in wind, when
        // swaying things pass for it.
        let dry = (1.0 - 0.7 * wet) * (1.0 - 0.9 * w.wind);
        // Each LED's own colour at full brightness, whitened like foam.
        let foam: Lin = std::array::from_fn(|i| {
            let top = f32::from(bar[i].into_iter().max().unwrap_or(0).max(1));
            let mut c = bar[i].map(|v| (f32::from(v) / top).powf(deep));
            mix(&mut c, [1.0; 3], 0.4);
            c
        });
        for (i, c) in out.iter_mut().enumerate() {
            let x = i as f32;
            // Deepened towards what the panel shows: the LEDs themselves have no gamma.
            let top = f32::from(bar[i].into_iter().max().unwrap_or(0).max(1)) / 255.0;
            let lift = top.powf(deep.sqrt()) / top;
            *c = bar[i].map(|v| (f32::from(v) / 255.0 / top).powf(deep) * top * lift * base);
            if w.cloud > 0.0 {
                let wave = self.wave(x, 1.25, 29.0, 0.0);
                let shade = 1.0 - 0.5 * k * w.cloud * wave.max(0.0);
                *c = c.map(|v| v * shade);
                mix(c, [0.8, 0.85, 0.95], 0.35 * k * w.cloud * (-wave).max(0.0));
            }
            if w.fog > 0.0 {
                let a = self.wave(x, 1.0, 27.0, 0.0);
                let b = self.wave(x, 0.55, 41.0, 2.0);
                let band = ((a + b) * 0.45 + 0.5).clamp(0.0, 1.0);
                let shade = 1.0 - 0.55 * k * w.fog * (1.0 - band);
                *c = c.map(|v| v * shade);
                mix(c, [0.7, 0.76, 0.85], 0.8 * k * w.fog * band * band);
            }
            let pour = self.pour[i] * dry;
            if w.sun > 0.0 {
                // Smooth noise that wanders: no two patches alike, nothing repeats.
                let (at, ck) = (f64::from(x), self.clock);
                let a = noise(at * 0.23 + 0.6 * (ck * 0.31).sin(), ck * 0.8);
                let b = noise(at * 0.47 - ck * 0.5, ck * 1.4 + 9.0);
                let s = ((0.65 * a + 0.35 * b - 0.3) * 2.4).clamp(0.0, 1.0);
                // Under the sun; elsewhere the picture keeps its own colours.
                let near = 0.05 + 0.95 * gauss((x - self.sun_at) / 10.0);
                let sun = k * w.sun * near * (1.0 - flow) * (1.0 - pour);
                // Mostly the picture's own colour brightening, so water stays blue and grass
                // green; blue gets no warm tint at all.
                let top = c[0].max(c[1]).max(c[2]).max(0.01);
                let warm = sun * (1.0 - 2.0 * (c[2] - c[0]) / top).clamp(0.0, 1.0);
                // Never past full on the strongest channel, which would shift the hue.
                let lift = (1.0 + 0.9 * sun * s).min(1.0 / top);
                *c = c.map(|v| v * lift);
                mix(c, [1.0, 0.42, 0.04], 0.2 * warm);
                mix(c, [1.0, 0.8, 0.25], 0.7 * warm * s);
            }
            if pour > 0.0 {
                // A restless froth under the pulses, so it never just blinks.
                let n = noise(f64::from(x) * 0.7, self.clock * 5.0);
                let shade = 1.0 - 0.3 * k * pour * (1.0 - n);
                *c = c.map(|v| v * shade);
                mix(c, foam[i], 0.55 * k * pour * n * n);
            }
            let flow = flow * (1.0 - pour);
            if flow > 0.0 {
                let h = crest(x - self.phase);
                let dip = 1.0 - 0.4 * flow * (1.0 - h);
                *c = c.map(|v| v * dip);
                let mut col = self.tint[i].map(|v| v * v);
                mix(&mut col, [1.0; 3], 0.2);
                mix(c, col, flow * h);
            }
            if self.arrive[i] > 0.0 && wet < 0.5 {
                let mut col = self.tint[i];
                mix(&mut col, [1.0; 3], 0.25);
                mix(c, col, 0.8 * k * self.arrive[i] * self.alive * (1.0 - pour));
            }
        }
        for d in &mut self.drops {
            let age = t - d.born;
            let (life, col) = match d.kind {
                Kind::None => continue,
                Kind::Splash => (0.5, [0.7, 0.88, 1.0]),
                Kind::Flake => (1.6, [0.92, 0.96, 1.0]),
                Kind::Gust => (
                    (STRIP_LEDS as f32 + 14.0) / d.v.abs().max(1.0),
                    [0.8, 0.95, 0.9],
                ),
                Kind::Twinkle => (0.9, [0.7, 0.8, 1.0]),
                Kind::Pour => (0.9, foam[(d.pos.max(0.0) as usize).min(STRIP_LEDS - 1)]),
            };
            if age >= life || age < 0.0 {
                d.kind = Kind::None;
                continue;
            }
            for (i, c) in out.iter_mut().enumerate() {
                let x = i as f32 + 0.5 - d.pos;
                let v = match d.kind {
                    // A hit, then a ring running out to the neighbours.
                    Kind::Splash => {
                        let ring = x.abs() - 11.0 * age;
                        1.15 * (-age / 0.12).exp() * gauss(x / 0.9)
                            + 0.85 * (-age / 0.22).exp() * gauss(ring / 0.8)
                    }
                    // Settles, spreads and melts away.
                    Kind::Flake => {
                        (age / 0.15).min(1.0) * (1.0 - age / life) * gauss(x / (0.7 + 0.6 * age))
                    }
                    Kind::Gust => {
                        // Distance behind the head, along its travel.
                        let back = (d.v * age - x) * d.v.signum();
                        if back < -1.0 {
                            0.0
                        } else {
                            (-back.max(0.0) / (3.0 + wind / 10.0)).exp() * (1.0 + back.min(0.0))
                        }
                    }
                    // Lands, then runs out to both sides and dies.
                    Kind::Pour => {
                        let run = x.abs() - 8.0 * age;
                        (-age / 0.22).exp() * gauss(x / 0.9)
                            + 0.8 * (-age / 0.35).exp() * gauss(run / 1.2)
                    }
                    _ => (age / life * std::f32::consts::PI).sin() * gauss(x / 0.6),
                };
                let dry = if d.kind == Kind::Pour { dry } else { 1.0 };
                mix(c, col, k.sqrt() * d.amp * v * self.alive * dry);
            }
        }
        if self.flash > 0.0 {
            for c in &mut out {
                mix(c, [0.92, 0.95, 1.0], k * self.flash);
            }
        }
        let l = out
            .iter()
            .map(|c| 0.21 * c[0] + 0.72 * c[1] + 0.07 * c[2])
            .sum::<f32>()
            / STRIP_LEDS as f32;
        let g = self.guard.limit(t, l);
        for (d, c) in bar.iter_mut().zip(&out) {
            *d = c.map(|v| (v * g * 255.0).round().clamp(0.0, 255.0) as u8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::world::{Sky, Tod};
    use crate::models::SampleMethod;
    use crate::render::{PANEL_H, PANEL_W};
    use std::time::Duration;

    const ROWS: (usize, usize) = (38, 54);
    type Bar = [[u8; 3]; STRIP_LEDS];

    fn frame(f: impl Fn(usize, usize) -> [u8; 3]) -> Vec<[u8; 3]> {
        (0..PANEL_H * PANEL_W)
            .map(|i| f(i % PANEL_W, i / PANEL_W))
            .collect()
    }

    /// Irregular bright blobs on dark blue, shifted right by `off` pixels.
    fn stripes(off: f32) -> Vec<[u8; 3]> {
        frame(|x, y| {
            let u = (x as f32 - off.floor() + y as f32 / 3.0).rem_euclid(128.0) as usize;
            if (u * u / 7 + u * 3) % 17 < 4 {
                [160, 200, 230]
            } else {
                [10, 40, 90]
            }
        })
    }

    /// Flat grey with one pixel that changes, so the picture counts as alive.
    fn grey(n: usize) -> Vec<[u8; 3]> {
        let mut f = frame(|_, _| [90, 90, 90]);
        f[45 * PANEL_W + 3 + n % 5] = [100, 100, 100];
        f
    }

    fn hint(sky: Sky) -> MotionHint {
        MotionHint {
            sky: Some(sky),
            wind: 8.0,
            tod: Tod::Day,
            settled: true,
        }
    }

    /// Runs `secs` of `fps` frames of `pic(t)`; returns every bar.
    fn run(
        m: &mut StripMotion,
        secs: f32,
        fps: u32,
        intensity: u8,
        hint: Option<MotionHint>,
        pic: impl Fn(f32) -> Vec<[u8; 3]>,
    ) -> Vec<Bar> {
        let t0 = Instant::now();
        (0..(secs * fps as f32) as u32)
            .map(|n| {
                let t = n as f32 / fps as f32;
                let f = pic(t);
                let mut bar = crate::strip_sample::sample(&f, ROWS, SampleMethod::Vivid, 1.0);
                m.step(
                    t0 + Duration::from_secs_f32(t),
                    &f,
                    ROWS,
                    hint.as_ref(),
                    intensity,
                    &mut bar,
                );
                bar
            })
            .collect()
    }

    fn mean(b: &Bar, k: usize) -> f32 {
        b.iter().map(|p| f32::from(p[k])).sum::<f32>() / STRIP_LEDS as f32
    }

    fn luma(b: &Bar) -> f32 {
        0.21 * mean(b, 0) + 0.72 * mean(b, 1) + 0.07 * mean(b, 2)
    }

    #[test]
    fn highlights_move_the_way_the_picture_does() {
        for dir in [1.0f32, -1.0] {
            let mut m = StripMotion::default();
            run(&mut m, 2.0, 60, 75, None, |t| {
                stripes(100.0 + dir * 20.0 * t)
            });
            assert!(m.flow() * dir > 4.0, "{dir}: {}", m.flow());
        }
    }

    #[test]
    fn a_still_picture_settles() {
        let mut m = StripMotion::default();
        let out = run(&mut m, 9.0, 60, 100, Some(hint(Sky::Rain)), |t| {
            stripes(20.0 * t.min(2.0))
        });
        assert!(m.flow().abs() < 0.1, "{}", m.flow());
        let tail = &out[out.len() - 60..];
        assert!(tail.iter().all(|b| *b == tail[0]));
    }

    #[test]
    fn rain_snow_and_sun_look_different() {
        let go = |sky| {
            run(
                &mut StripMotion::default(),
                6.0,
                60,
                75,
                Some(hint(sky)),
                |t| grey((t * 10.0) as usize),
            )
        };
        let (rain, snow, sun) = (go(Sky::Rain), go(Sky::Snow), go(Sky::Clear));
        // Largest one-frame rise of any LED: rain hits, snow lands softly.
        let hit = |v: &[Bar]| {
            v.windows(2)
                .skip(90)
                .flat_map(|w| {
                    (0..STRIP_LEDS).map(move |i| i32::from(w[1][i][1]) - i32::from(w[0][i][1]))
                })
                .max()
                .unwrap_or(0)
        };
        assert!(hit(&rain) > 60, "{}", hit(&rain));
        assert!(hit(&snow) < hit(&rain) / 2, "{} {}", hit(&snow), hit(&rain));
        // Each is lively: some LED moves a lot.
        for v in [&rain, &snow, &sun] {
            let spread = (0..STRIP_LEDS)
                .map(|i| {
                    let g = v[90..].iter().map(|b| b[i][0]);
                    g.clone().max().unwrap_or(0) - g.min().unwrap_or(0)
                })
                .max()
                .unwrap_or(0);
            assert!(
                spread > 50,
                "{spread} {:?}",
                v.iter()
                    .step_by(12)
                    .map(|b| b.iter().map(|p| p[0]).max().unwrap())
                    .collect::<Vec<_>>()
            );
        }
        let warm = |v: &[Bar]| v[90..].iter().map(|b| mean(b, 0) - mean(b, 2)).sum::<f32>();
        assert!(warm(&sun) > 10.0 * 270.0, "{}", warm(&sun));
        assert!(warm(&rain) < 0.0);
    }

    #[test]
    fn flashes_stay_under_three_a_second() {
        let mut m = StripMotion::default();
        let out = run(&mut m, 5.0, 60, 100, Some(hint(Sky::Storm)), |t| {
            if ((t * 10.0) as u32).is_multiple_of(2) {
                frame(|_, _| [255, 255, 255])
            } else {
                frame(|_, _| [5, 5, 5])
            }
        });
        let mut rises = Vec::new();
        let (mut low, mut high, mut up) = (luma(&out[0]), 0.0f32, false);
        for (n, b) in out.iter().enumerate() {
            let l = luma(b);
            if up {
                high = high.max(l);
                if l < high - 25.0 {
                    (up, low) = (false, l);
                }
            } else {
                low = low.min(l);
                if l > low + 25.0 {
                    (up, high) = (true, l);
                    rises.push(n);
                }
            }
        }
        assert!(!rises.is_empty());
        for w in rises.windows(4) {
            assert!(w[3] - w[0] >= 60, "{rises:?}");
        }
    }

    /// Lightning in a bright storm sky lifts the mean of the picture by only a few percent.
    #[test]
    fn a_faint_flash_lights_the_bar() {
        let pic = |t: f32| {
            let v = if (2.0..2.15).contains(&t) { 175 } else { 165 };
            let mut f = frame(|_, _| [v, v, v]);
            f[45 * PANEL_W + 3 + (t * 10.0) as usize % 5] = [100, 100, 100];
            f
        };
        let go = |sky| {
            let out = run(
                &mut StripMotion::default(),
                2.3,
                60,
                75,
                Some(hint(sky)),
                pic,
            );
            let peak = out[120..132].iter().map(luma).fold(0.0, f32::max);
            peak - luma(&out[118])
        };
        assert!(go(Sky::Lightning) > 60.0, "{}", go(Sky::Lightning));
        assert!(go(Sky::Cloudy) < 20.0, "{}", go(Sky::Cloudy));
    }

    #[test]
    fn intensity_zero_is_the_plain_colour() {
        let f = stripes(0.0);
        let plain = crate::strip_sample::sample(&f, ROWS, SampleMethod::Vivid, 1.0);
        let out = run(
            &mut StripMotion::default(),
            2.0,
            60,
            0,
            Some(hint(Sky::Rain)),
            |_| f.clone(),
        );
        for b in &out {
            for (a, p) in b.iter().zip(&plain) {
                assert!(
                    a.iter().zip(p).all(|(a, p)| a.abs_diff(*p) <= 1),
                    "{a:?} {p:?}"
                );
            }
        }
    }

    #[test]
    fn same_input_gives_the_same_bar_at_any_frame_rate() {
        let pic = |t: f32| grey((t * 10.0) as usize);
        let go = |fps| {
            run(
                &mut StripMotion::default(),
                4.0,
                fps,
                75,
                Some(hint(Sky::Snow)),
                pic,
            )
        };
        assert!(go(60) == go(60));
        let (a, b) = (go(60), go(30));
        let d = (0..STRIP_LEDS)
            .map(|i| i32::from(a[200][i][0]).abs_diff(i32::from(b[100][i][0])))
            .max()
            .unwrap_or(0);
        assert!(d < 25, "{d}");
    }

    #[test]
    fn a_long_run_winds_the_clock_back() {
        let mut m = StripMotion::default();
        let f = stripes(0.0);
        let t0 = Instant::now();
        for s in [0, 1020, 1030, 3000] {
            let mut bar = [[50; 3]; STRIP_LEDS];
            m.step(t0 + Duration::from_secs(s), &f, ROWS, None, 75, &mut bar);
        }
        assert!(m.t < 2000.0, "{}", m.t);
    }

    /// Teal water; inside `x` 60..90 a speckled texture moving `rows` pixels per second (down
    /// if positive).
    fn fall(t: f32, rows: f32) -> Vec<[u8; 3]> {
        let off = (t * rows).floor() as i32;
        frame(|x, y| {
            if (60..90).contains(&x) && noise(x as _, (y as i32 - off) as _) > 0.6 {
                [220, 245, 250]
            } else {
                [20, 130, 140]
            }
        })
    }

    #[test]
    fn falling_water_pours_on_the_leds_below_it() {
        let mut m = StripMotion::default();
        let out = run(&mut m, 4.0, 60, 75, None, |t| fall(t, 20.0));
        let p = m.pouring();
        assert!(p[23..31].iter().all(|v| *v > 0.6), "{p:?}");
        assert!(p[..18].iter().chain(&p[36..]).all(|v| *v < 0.1), "{p:?}");
        // Under the water the bar keeps moving, and never goes dark between pulses.
        let under: Vec<u8> = out[120..].iter().map(|b| b[27][1]).collect();
        let (lo, hi) = (under.iter().min().unwrap(), under.iter().max().unwrap());
        assert!(hi - lo > 60 && *lo > 30, "{lo} {hi}");
        // Away from it the bar stays the water's own colour.
        let far = out[out.len() - 1][5];
        assert!(far[1] > far[0] && far[2] > far[0], "{far:?}");
    }

    #[test]
    fn sideways_rising_and_sparse_movement_do_not_pour() {
        let dry = |pic: &dyn Fn(f32) -> Vec<[u8; 3]>| {
            let mut m = StripMotion::default();
            run(&mut m, 3.0, 60, 75, None, pic);
            m.pouring().iter().all(|v| *v < 0.1)
        };
        assert!(dry(&|t| stripes(100.0 + 20.0 * t)), "sideways");
        assert!(dry(&|t| fall(t, -20.0)), "rising");
        let flakes = |t: f32| {
            let off = (t * 12.0) as i32;
            frame(|x, y| {
                let v = (y as i32 - off).rem_euclid(64);
                if x % 23 == 5 && v % 31 < 2 {
                    [240, 240, 250]
                } else {
                    [20, 30, 60]
                }
            })
        };
        assert!(dry(&flakes), "snow");
    }

    #[test]
    fn sun_warms_under_itself_and_leaves_the_rest_its_colour() {
        // A sun high in the middle of the sky over a green field with a swaying speck.
        let pic = |t: f32| {
            let mut f = frame(|x, y| {
                if y < 34 && x.abs_diff(70) < 4 && y.abs_diff(10) < 4 {
                    [255, 240, 120]
                } else if y < 34 {
                    [60, 110, 200]
                } else {
                    [40, 160, 70]
                }
            });
            f[45 * PANEL_W + 3 + (t * 10.0) as usize % 5] = [60, 180, 90];
            f
        };
        let out = run(
            &mut StripMotion::default(),
            8.0,
            60,
            75,
            Some(hint(Sky::Clear)),
            pic,
        );
        for b in &out[120..] {
            for i in (0..10).chain(40..STRIP_LEDS) {
                assert!(b[i][1] > b[i][0], "{i} {:?}", b[i]);
            }
        }
        let red = |i: usize| {
            let v = out[120..].iter().map(|b| b[i][0]);
            (v.clone().min().unwrap(), v.max().unwrap())
        };
        assert!(red(25).1 > red(3).1 + 60, "{:?} {:?}", red(25), red(3));
        assert!(red(25).1 - red(25).0 > 40, "{:?}", red(25));
    }

    #[test]
    fn water_under_the_sun_stays_blue() {
        let pic = |t: f32| {
            let mut f = frame(|_, y| {
                if y < 34 {
                    [200, 220, 240]
                } else {
                    [30, 110, 200]
                }
            });
            f[45 * PANEL_W + 3 + (t * 10.0) as usize % 5] = [50, 130, 220];
            f
        };
        let out = run(
            &mut StripMotion::default(),
            8.0,
            60,
            75,
            Some(hint(Sky::Clear)),
            pic,
        );
        for b in &out[120..] {
            for (i, p) in b.iter().enumerate() {
                assert!(p[2] > p[0], "{i} {p:?}");
            }
        }
    }

    /// A storm world dissolving in from a darker picture is not lightning; a real flash
    /// right after it still is.
    #[test]
    fn a_dissolve_into_a_storm_is_not_lightning() {
        let go = |sky| {
            let mut m = StripMotion::default();
            let t0 = Instant::now();
            (0..180u32)
                .map(|n| {
                    let t = n as f32 / 60.0;
                    let v = if (2.5..2.65).contains(&t) {
                        175
                    } else {
                        60 + (((t - 1.0) * 2.0).clamp(0.0, 1.0) * 105.0) as u8
                    };
                    let mut f = frame(|_, _| [v, v, v]);
                    f[45 * PANEL_W + 3 + (t * 10.0) as usize % 5] = [100, 100, 100];
                    let mut bar = crate::strip_sample::sample(&f, ROWS, SampleMethod::Vivid, 1.0);
                    let mut h = hint(sky);
                    h.settled = !(1.0..1.5).contains(&t);
                    m.step(
                        t0 + Duration::from_secs_f32(t),
                        &f,
                        ROWS,
                        Some(&h),
                        75,
                        &mut bar,
                    );
                    luma(&bar)
                })
                .collect::<Vec<_>>()
        };
        // The same rain either way: only a flash can tell them apart.
        let (storm, rain) = (go(Sky::Storm), go(Sky::Rain));
        for n in 0..148 {
            assert!(
                (storm[n] - rain[n]).abs() < 1.0,
                "{n}: {} {}",
                storm[n],
                rain[n]
            );
        }
        let lit = (150..160).map(|n| storm[n] - rain[n]).fold(0.0, f32::max);
        assert!(lit > 30.0, "{lit}");
    }

    #[test]
    fn a_change_of_rows_forgets_what_the_old_ones_showed() {
        let mut m = StripMotion::default();
        let t0 = Instant::now();
        let go = |m: &mut StripMotion, n: u32, rows| {
            let t = n as f32 / 60.0;
            let mut bar = [[60; 3]; STRIP_LEDS];
            let at = t0 + Duration::from_secs_f32(t);
            m.step(at, &fall(t, 20.0), rows, None, 75, &mut bar);
        };
        for n in 0..180 {
            go(&mut m, n, ROWS);
        }
        assert!(m.pouring().iter().any(|v| *v > 0.5));
        // Three rows at the bottom edge: too few to look for falling in.
        for n in 180..360 {
            go(&mut m, n, (61, 63));
        }
        assert!(m.pouring().iter().all(|v| *v == 0.0), "{:?}", m.pouring());
    }

    #[test]
    fn fog_still_drifts_after_weeks() {
        let mut m = StripMotion {
            drift: 3.0e7,
            ..StripMotion::default()
        };
        let out = run(&mut m, 4.0, 60, 75, Some(hint(Sky::Fog)), |t| {
            grey((t * 10.0) as usize)
        });
        let v = out[120..].iter().map(|b| b[10][1]);
        let spread = v.clone().max().unwrap_or(0) - v.min().unwrap_or(0);
        assert!(spread > 10, "{spread}");
    }

    #[test]
    fn winding_the_clock_back_does_not_make_the_sun_jump() {
        let mut m = StripMotion::default();
        let t0 = Instant::now();
        let mut at = |s: f64| {
            let f = grey((s * 10.0) as usize);
            let mut bar = [[90; 3]; STRIP_LEDS];
            let now = t0 + Duration::from_secs_f64(s);
            m.step(now, &f, ROWS, Some(&hint(Sky::Clear)), 75, &mut bar);
            bar
        };
        at(0.0);
        let bars: Vec<Bar> = (0..360).map(|n| at(1020.0 + f64::from(n) / 60.0)).collect();
        // Around 1024 s (frame 240), well after the sun has eased in.
        let step = bars[180..]
            .windows(2)
            .flat_map(|w| (0..STRIP_LEDS).map(move |i| w[1][i][0].abs_diff(w[0][i][0])))
            .max()
            .unwrap_or(0);
        assert!(step < 20, "{step}");
    }

    #[test]
    fn a_scene_cut_brings_no_burst() {
        let mut m = StripMotion::default();
        let out = run(&mut m, 2.0, 60, 100, None, |t| {
            if t < 1.0 {
                frame(|_, _| [30, 30, 30])
            } else {
                frame(|_, _| [200, 200, 200])
            }
        });
        // After the colour has eased over, the bar is just the dimmed base: no sparkle.
        let last = out[out.len() - 1];
        assert!(last.iter().all(|p| *p == last[0]), "{last:?}");
        assert!(m.flow().abs() < 0.1);
    }
}
