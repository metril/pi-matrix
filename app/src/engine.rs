//! 60 fps render loop: content -> white balance -> power limit -> drivers.

use crate::display::Drawable;
use crate::hw::PanelOutput;
use crate::hw::{Panel, Strip};
use crate::library::PageKind;
use crate::lw::{Director, LwInputs, LwOut, LwStatus, Wall};
use crate::models::{PanelSettings, PowerSettings, SampleRegion, StripEffect, StripSettings};
use crate::pages::{draw_media, render_page, LocalTime, MediaSource, RenderCtx};
use crate::power::{assess_out, PowerStatus};
use crate::render::{render_content, strip_pixels, Frame, PANEL_H, PANEL_W, STRIP_LEDS};
use crate::strip_motion::StripMotion;
use crate::strip_sample::Smoother;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::thread::{sleep, spawn, JoinHandle};
use std::time::{Duration, Instant};

/// What the engine needs from the application state.
pub trait EngineInputs: Send + Sync {
    fn frame_inputs(&self) -> FrameInputs;
    fn publish_power(&self, p: PowerStatus);
    /// Living Window status, about once a second while the Director runs.
    fn publish_lw(&self, _s: &LwStatus) {}
    /// Called at most 10 times a second with the frame as drawn (before white balance).
    fn publish_frame(&self, f: &Frame);
    /// Decoded media for pages and notifications; memory only.
    fn media(&self) -> &dyn MediaSource;
    /// Period for re-sending the panel chip config; None = never.
    fn reinit_interval(&self) -> Option<Duration> {
        None
    }
    /// True once per out-of-band reinit request (e.g. under-voltage ended).
    fn take_reinit(&self) -> bool {
        false
    }
}

/// One frame's worth of decisions.
#[derive(Clone, Debug)]
pub struct FrameInputs {
    pub panel: PanelSettings,
    pub shown: Drawable,
    /// Start of the shown item; animation time is measured from here.
    pub t0: Instant,
    pub strip: StripSettings,
    pub power: PowerSettings,
    /// Set only while Living Window is enabled or a test card is active.
    pub lw: Option<Arc<LwInputs>>,
}

/// Draws `d` into `out`; media not yet decoded draws nothing.
pub fn render_drawable(d: &Drawable, t_ms: u64, ctx: &RenderCtx, out: &mut Frame) {
    match d {
        Drawable::Content(c) => render_content(c, t_ms, out),
        Drawable::Page(k) => render_page(k, ctx, t_ms, out),
        // Drawn by the engine-owned Director; without inputs there is nothing to show.
        Drawable::Lw(_) => out.px.fill([0; 3]),
        Drawable::Notification(n) => match (&n.image, &n.text) {
            (Some(img), _) => {
                out.px.fill([0; 3]);
                if let Some(m) = ctx.media.get(img) {
                    draw_media(&m, t_ms, (0, 0, PANEL_W as u32, PANEL_H as u32), false, out);
                }
            }
            (None, text) => render_page(
                &PageKind::Text {
                    text: text.clone().unwrap_or_default(),
                    color: n.color,
                    icon: n.icon.clone(),
                },
                ctx,
                t_ms,
                out,
            ),
        },
    }
}

const FPS_PERIOD: Duration = Duration::from_micros(16_667);
const PUBLISH_EVERY: Duration = Duration::from_secs(1);
const FRAME_PUBLISH_EVERY: Duration = Duration::from_millis(100);

pub struct Engine;

pub struct EngineHandle {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// Brightness after the power scale; always rounded down so the budget holds.
fn scaled(b: u8, scale: f32) -> u8 {
    (f32::from(b) * scale).floor() as u8
}

struct Buffers {
    frame: Frame,
    strip: [[u8; 3]; STRIP_LEDS],
    /// Living Window renderer; exists only while an lw drawable is shown.
    lw: Option<Director>,
    fx: StripFx,
}

/// Strip effect state: each is reset while it is not in use.
#[derive(Default)]
struct StripFx {
    /// `scene`, while it copies the display.
    smoother: Smoother,
    /// `motion`, same.
    motion: StripMotion,
}

/// Rows effect `motion` watches behind a weather world (clear of the caption).
const MOTION_WEATHER_ROWS: (usize, usize) = (38, 54);
/// Rows it samples outside Living Window with region `auto`: the bottom 8 rows are too few to
/// see anything move.
const MOTION_AUTO_ROWS: (usize, usize) = (PANEL_H - 32, PANEL_H - 1);

/// Fills `spx` for this frame and returns the strip brightness before the limiter.
///
/// `scene` and `motion`: Living Window designed strips (data scenes, night, alerts) pass
/// through; copies of the display (LW sampled scenes and all other content) are sampled, then
/// smoothed or animated.
#[allow(clippy::too_many_arguments)]
fn strip_layer(
    ss: &StripSettings,
    panel_on: bool,
    lw_out: Option<&LwOut>,
    frame: &Frame,
    now: Instant,
    start: Instant,
    spx: &mut [[u8; 3]; STRIP_LEDS],
    fx: &mut StripFx,
) -> u8 {
    let moving = ss.on && ss.effect == StripEffect::Motion;
    let follows = moving || (ss.on && ss.effect == StripEffect::Scene);
    let mut strip_b = ss.brightness;
    let lw_k = |o: &LwOut| {
        (f32::from(ss.brightness) * SCENE_STRIP_K * o.brightness_scale.clamp(0.0, 1.0)).floor()
            as u8
    };
    let sample = |rows: (usize, usize)| {
        crate::strip_sample::sample(&frame.px, rows, ss.sample_method, ss.saturation)
    };
    // Rows of a sampled frame, with the weather hint.
    let mut sampled = None;
    match (lw_out, follows) {
        (Some(o), true) if o.strip_rows.is_some() => {
            let hint = o.motion.filter(|_| moving);
            let rows = if hint.is_some() && ss.sample_region == SampleRegion::Auto {
                MOTION_WEATHER_ROWS
            } else {
                region_rows(ss.sample_region, o.strip_rows)
            };
            *spx = sample(rows);
            if let Some(pal) = &o.strip_palette {
                crate::strip_sample::snap(spx, pal);
            }
            strip_b = lw_k(o);
            sampled = Some((rows, hint));
        }
        (Some(o), true) if o.strip.is_some() => {
            *spx = o.strip.unwrap_or([[0; 3]; STRIP_LEDS]);
            strip_b = lw_k(o);
        }
        // Panel off: nothing to follow, so the strip is dark.
        (None, true) if !panel_on => spx.fill([0; 3]),
        (None, true) => {
            let rows = if moving && ss.sample_region == SampleRegion::Auto {
                MOTION_AUTO_ROWS
            } else {
                region_rows(ss.sample_region, None)
            };
            *spx = sample(rows);
            strip_b = (f32::from(ss.brightness) * SCENE_STRIP_K).floor() as u8;
            sampled = Some((rows, None));
        }
        _ if ss.on => strip_pixels(
            ss,
            now.saturating_duration_since(start).as_millis() as u64,
            spx,
        ),
        _ => spx.fill([0; 3]),
    }
    match sampled {
        Some((rows, hint)) if moving => {
            fx.motion.step(
                now,
                &frame.px,
                rows,
                hint.as_ref(),
                ss.motion_intensity,
                spx,
            );
            fx.smoother.reset();
        }
        Some(_) => {
            fx.smoother.step(now, ss.smoothing_ms, spx);
            fx.motion.reset();
        }
        None => {
            fx.smoother.reset();
            fx.motion.reset();
        }
    }
    strip_b
}

/// Rows the `scene` strip samples; `auto` is the scene's own band, else the bottom 8 rows.
fn region_rows(r: SampleRegion, scene: Option<(usize, usize)>) -> (usize, usize) {
    match r {
        SampleRegion::Auto => scene.unwrap_or((PANEL_H - 8, PANEL_H - 1)),
        SampleRegion::Bottom => (PANEL_H - 8, PANEL_H - 1),
        SampleRegion::LowerThird => (PANEL_H - 21, PANEL_H - 1),
        SampleRegion::Full => (0, PANEL_H - 1),
    }
}

/// Strip brightness factor for the `scene` effect (Living Window and sampled content alike),
/// relative to the strip's brightness setting and before the limiter.
const SCENE_STRIP_K: f32 = 0.6;

fn utc_now_s() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64())
}

#[allow(clippy::too_many_arguments)]
fn tick(
    fi: &FrameInputs,
    now: Instant,
    start: Instant,
    media: &dyn MediaSource,
    want_preview: bool,
    bufs: &mut Buffers,
    panel: &mut dyn Panel,
    strip: &mut dyn Strip,
) -> (PowerStatus, Option<Frame>) {
    let Buffers {
        frame,
        strip: spx,
        lw,
        fx,
    } = bufs;
    let (ps, ss, pw) = (&fi.panel, &fi.strip, &fi.power);
    let t_ms = now.saturating_duration_since(fi.t0).as_millis() as u64;
    let mut lw_out: Option<LwOut> = None;
    if !matches!(fi.shown, Drawable::Lw(_)) {
        *lw = None;
    }
    if ps.on {
        let ctx = RenderCtx {
            media,
            now: LocalTime::now(),
        };
        match (&fi.shown, &fi.lw) {
            (Drawable::Lw(mode), Some(inp)) => {
                let wall = Wall {
                    utc_s: utc_now_s(),
                    local: ctx.now,
                };
                lw_out = Some(
                    lw.get_or_insert_with(|| {
                        // not under test: the flag is process-global and parity needs sync init
                        #[cfg(not(test))]
                        crate::lw::world::ASYNC_INIT
                            .store(true, std::sync::atomic::Ordering::Relaxed);
                        Director::new()
                    })
                    .render(now, wall, inp, mode, frame),
                );
            }
            _ => render_drawable(&fi.shown, t_ms, &ctx, frame),
        }
    } else {
        frame.px.fill([0; 3]);
    }
    let preview = want_preview.then(|| frame.clone());
    let strip_b = strip_layer(ss, ps.on, lw_out.as_ref(), frame, now, start, spx, fx);
    // White balance is folded into the panel's output table, so `frame` stays unbalanced.
    let mut out = PanelOutput {
        // The Living Window scale only dims, and is applied before the limiter.
        brightness: if ps.on {
            ps.hw_brightness_f()
                * lw_out
                    .as_ref()
                    .map_or(1.0, |o| o.brightness_scale.clamp(0.0, 1.0))
        } else {
            0.0
        },
        curve: ps.output_curve,
        gamma: ps.gamma,
        wb: ps.white_balance,
    };
    let status = assess_out(frame, &out, spx, strip_b, pw);
    let scale = status.scale;
    note_limiter(pw.limiter_enabled);
    out.brightness *= scale;
    if ps.on && out.brightness > 0.0 {
        panel.show(frame, &out);
    } else {
        panel.off();
    }
    let sb = scaled(strip_b, scale);
    if ss.on && sb > 0 {
        strip.show(spx, sb);
    } else {
        strip.off();
    }
    (status, preview)
}

static LIMITER_ON: AtomicBool = AtomicBool::new(true);

/// Log once whenever the limiter is switched off or back on.
fn note_limiter(enabled: bool) {
    if LIMITER_ON.swap(enabled, Relaxed) != enabled {
        if enabled {
            eprintln!("power: limiter enabled");
        } else {
            eprintln!(
                "power: WARNING limiter disabled; full-bright content can exceed the 8 A J1 rating"
            );
        }
    }
}

impl Engine {
    pub fn spawn(
        inputs: Arc<dyn EngineInputs>,
        panel: Box<dyn Panel>,
        strip: Box<dyn Strip>,
    ) -> EngineHandle {
        Self::spawn_with(inputs, panel, strip, FPS_PERIOD)
    }

    pub fn spawn_with(
        inputs: Arc<dyn EngineInputs>,
        mut panel: Box<dyn Panel>,
        mut strip: Box<dyn Strip>,
        period: Duration,
    ) -> EngineHandle {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = spawn(move || {
            let start = Instant::now();
            let mut next = start;
            let mut last_pub: Option<Instant> = None;
            let mut last_frame: Option<Instant> = None;
            let mut bufs = Buffers {
                frame: Frame::blank(),
                strip: [[0; 3]; STRIP_LEDS],
                lw: None,
                fx: StripFx::default(),
            };
            let mut last_lw_pub: Option<Instant> = None;
            let mut next_reinit = start;
            while !flag.load(Relaxed) {
                let now = Instant::now();
                let mut reinit = inputs.take_reinit();
                if let Some(iv) = inputs.reinit_interval() {
                    if now >= next_reinit + iv {
                        reinit = true;
                    }
                    if reinit {
                        next_reinit = now;
                    }
                }
                if reinit {
                    panel.reinit();
                }
                let want = last_frame.is_none_or(|p| now.duration_since(p) >= FRAME_PUBLISH_EVERY);
                let (status, preview) = tick(
                    &inputs.frame_inputs(),
                    now,
                    start,
                    inputs.media(),
                    want,
                    &mut bufs,
                    &mut *panel,
                    &mut *strip,
                );
                crate::watchdog::frame_shown();
                if let Some(f) = preview {
                    inputs.publish_frame(&f);
                    last_frame = Some(now);
                }
                if last_pub.is_none_or(|p| now.duration_since(p) >= PUBLISH_EVERY) {
                    inputs.publish_power(status);
                    last_pub = Some(now);
                }
                if let Some(d) = &mut bufs.lw {
                    let moved = d.take_moved();
                    if moved || last_lw_pub.is_none_or(|p| now.duration_since(p) >= PUBLISH_EVERY) {
                        inputs.publish_lw(&d.status());
                        last_lw_pub = Some(now);
                    }
                }
                next += period;
                match next.checked_duration_since(Instant::now()) {
                    Some(d) => sleep(d),
                    None => next = Instant::now(),
                }
            }
            panel.off();
            strip.off();
        });
        EngineHandle {
            stop,
            thread: Some(thread),
        }
    }
}

impl EngineHandle {
    /// Blank both outputs and join the thread. Idempotent.
    pub fn stop(&mut self) {
        self.stop.store(true, Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for EngineHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
#[path = "engine_render.rs"]
mod render_tool;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hw::{FakePanel, FakeStrip, PanelCall, StripCall};
    use crate::library::PageKind;
    use crate::models::{Content, Rgb, StripEffect};
    use std::sync::{Mutex, PoisonError};

    struct NoMedia;
    impl MediaSource for NoMedia {
        fn get(&self, _: &str) -> Option<Arc<crate::media::Decoded>> {
            None
        }
    }

    struct Inputs {
        cfg: Mutex<(PanelSettings, StripSettings, PowerSettings)>,
        shown: Mutex<Option<Drawable>>,
        t0: Instant,
        frame: Mutex<Option<Frame>>,
        power: Mutex<Option<PowerStatus>>,
        reinit_ms: std::sync::atomic::AtomicU64,
        reinit_now: AtomicBool,
    }

    impl Inputs {
        fn new(p: PanelSettings, s: StripSettings, w: PowerSettings) -> Arc<Self> {
            Arc::new(Self {
                cfg: Mutex::new((p, s, w)),
                shown: Mutex::new(None),
                t0: Instant::now(),
                frame: Mutex::new(None),
                power: Mutex::new(None),
                reinit_ms: 0.into(),
                reinit_now: AtomicBool::new(false),
            })
        }
    }

    impl EngineInputs for Inputs {
        fn frame_inputs(&self) -> FrameInputs {
            let (panel, strip, power) = self
                .cfg
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone();
            let shown = (self.shown.lock().unwrap_or_else(PoisonError::into_inner))
                .clone()
                .unwrap_or_else(|| Drawable::Content(panel.content.clone()));
            FrameInputs {
                panel,
                shown,
                t0: self.t0,
                strip,
                power,
                lw: None,
            }
        }
        fn publish_frame(&self, f: &Frame) {
            *self.frame.lock().unwrap_or_else(PoisonError::into_inner) = Some(f.clone());
        }
        fn media(&self) -> &dyn MediaSource {
            &NoMedia
        }
        fn publish_power(&self, p: PowerStatus) {
            *self.power.lock().unwrap_or_else(PoisonError::into_inner) = Some(p);
        }
        fn reinit_interval(&self) -> Option<Duration> {
            match self.reinit_ms.load(Relaxed) {
                0 => None,
                ms => Some(Duration::from_millis(ms)),
            }
        }
        fn take_reinit(&self) -> bool {
            self.reinit_now.swap(false, Relaxed)
        }
    }

    #[test]
    fn reinit_is_periodic_on_request_and_off_by_default() {
        let inp = Inputs::new(
            PanelSettings::default(),
            StripSettings::default(),
            PowerSettings::default(),
        );
        let (mut h, p, _s) = run(&inp);
        sleep(Duration::from_millis(100));
        assert_eq!(p.reinits(), 0);
        inp.reinit_now.store(true, Relaxed);
        sleep(Duration::from_millis(100));
        assert_eq!(p.reinits(), 1);
        inp.reinit_ms.store(30, Relaxed);
        sleep(Duration::from_millis(300));
        assert!(p.reinits() >= 4, "{}", p.reinits());
        h.stop();
    }

    fn white() -> Content {
        Content::Solid {
            color: Rgb {
                r: 255,
                g: 255,
                b: 255,
            },
        }
    }

    #[test]
    fn motion_passes_designed_strips_and_goes_dark_with_the_panel() {
        let ss = StripSettings {
            on: true,
            effect: StripEffect::Motion,
            ..StripSettings::default()
        };
        let mut frame = Frame::blank();
        frame.px.fill([0, 90, 200]);
        let mut spx = [[0; 3]; STRIP_LEDS];
        let mut fx = StripFx::default();
        let t = Instant::now();
        let mut pattern = [[0; 3]; STRIP_LEDS];
        pattern[3] = [255, 0, 0];
        // Night, alerts and data scenes: a designed strip, no sampling rows.
        let lw = LwOut {
            strip: Some(pattern),
            brightness_scale: 1.0,
            strip_rows: None,
            strip_palette: None,
            motion: None,
        };
        let b = strip_layer(&ss, true, Some(&lw), &frame, t, t, &mut spx, &mut fx);
        assert_eq!(spx, pattern);
        assert_eq!(b, 76);
        strip_layer(&ss, false, None, &frame, t, t, &mut spx, &mut fx);
        assert_eq!(spx, [[0; 3]; STRIP_LEDS]);
        // Content is sampled, with the same brightness factor as `scene`.
        let b = strip_layer(&ss, true, None, &frame, t, t, &mut spx, &mut fx);
        assert_eq!(b, 76);
        assert!(spx.iter().all(|p| p[2] > p[0]), "{spx:?}");
    }

    fn run(inp: &Arc<Inputs>) -> (EngineHandle, FakePanel, FakeStrip) {
        let (p, s) = (FakePanel::new(), FakeStrip::new());
        let h = Engine::spawn_with(
            inp.clone(),
            Box::new(p.clone()),
            Box::new(s.clone()),
            Duration::from_millis(5),
        );
        (h, p, s)
    }

    fn wait_for(mut f: impl FnMut() -> bool) {
        let t = Instant::now();
        while !f() {
            assert!(t.elapsed() < Duration::from_millis(800), "timed out");
            sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn engine_shows_content() {
        let ps = PanelSettings {
            brightness: 50,
            brightness_cap: 100,
            content: Content::Solid {
                color: Rgb {
                    r: 10,
                    g: 20,
                    b: 30,
                },
            },
            ..Default::default()
        };
        let inp = Inputs::new(ps, StripSettings::default(), PowerSettings::default());
        let (mut h, p, _) = run(&inp);
        wait_for(|| matches!(p.last(), Some(PanelCall::Show(..))));
        h.stop();
        // stop blanked; check via a fresh run instead of the last call
        assert_eq!(p.last(), Some(PanelCall::Off));
        let (mut h, p, _) = run(&inp);
        wait_for(|| matches!(p.last(), Some(PanelCall::Show(..))));
        let Some(PanelCall::Show(f, b)) = p.last() else {
            h.stop();
            panic!("no show");
        };
        h.stop();
        assert_eq!(b.brightness, 50.0);
        assert_eq!(f.px[0], [10, 20, 30]);
    }

    #[test]
    fn panel_gets_capped_brightness() {
        let ps = PanelSettings {
            brightness: 100,
            brightness_cap: 40,
            output_curve: crate::curve::OutputCurve::Linear,
            content: white(),
            ..Default::default()
        };
        let pw = PowerSettings::default();
        let inp = Inputs::new(ps, StripSettings::default(), pw.clone());
        let (mut h, p, _) = run(&inp);
        wait_for(|| {
            inp.power
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .is_some()
        });
        wait_for(|| matches!(p.last(), Some(PanelCall::Show(..))));
        let st = inp
            .power
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .expect("published");
        let Some(PanelCall::Show(f, b)) = p.last() else {
            h.stop();
            panic!("no show");
        };
        h.stop();
        let ss = StripSettings::default();
        let mut spx = [[0u8; 3]; STRIP_LEDS];
        spx.fill([0; 3]);
        let want = crate::power::estimate(&f, 40, &spx, ss.brightness, &pw);
        assert_eq!(st.estimate, want);
        assert_eq!(b.brightness, 40.0 * st.scale);
        assert!(b.brightness <= 40.0);
    }

    #[test]
    fn engine_applies_limit() {
        let pw = PowerSettings {
            j1_budget_a: 4.5,
            ..PowerSettings::default()
        };
        let ps = PanelSettings {
            brightness_cap: 100,
            output_curve: crate::curve::OutputCurve::Linear,
            content: white(),
            ..Default::default()
        };
        let inp = Inputs::new(ps, StripSettings::default(), pw.clone());
        let (mut h, p, _) = run(&inp);
        wait_for(|| {
            inp.power
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .is_some()
        });
        wait_for(|| matches!(p.last(), Some(PanelCall::Show(..))));
        let st = inp
            .power
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let Some(PanelCall::Show(_, b)) = p.last() else {
            h.stop();
            panic!("no show");
        };
        h.stop();
        let st = st.expect("published");
        assert!(st.scale < 1.0);
        assert_eq!(b.brightness, 100.0 * st.scale);
        assert!(
            2.0 * crate::power::curve_a(&pw.panel_curve, b.brightness)
                <= pw.j1_budget_a - pw.pi_reserve_a + 1e-3
        );
    }

    #[test]
    fn stop_blanks_both_outputs() {
        let inp = Inputs::new(
            PanelSettings {
                content: white(),
                ..Default::default()
            },
            StripSettings::default(),
            PowerSettings::default(),
        );
        let (mut h, p, s) = run(&inp);
        wait_for(|| matches!(p.last(), Some(PanelCall::Show(..))));
        h.stop();
        assert_eq!(p.last(), Some(PanelCall::Off));
        assert_eq!(s.last(), Some(StripCall::Off));
    }

    #[test]
    fn panel_off_setting_blanks() {
        let ps = PanelSettings {
            on: false,
            content: white(),
            ..Default::default()
        };
        let inp = Inputs::new(ps, StripSettings::default(), PowerSettings::default());
        let (mut h, p, s) = run(&inp);
        wait_for(|| p.last().is_some() && s.last().is_some());
        sleep(Duration::from_millis(20));
        assert_eq!(p.last(), Some(PanelCall::Off));
        assert_eq!(s.last(), Some(StripCall::Off));
        h.stop();
    }

    #[test]
    fn strip_shows_when_on() {
        let ss = StripSettings {
            on: true,
            brightness: 200,
            effect: StripEffect::Solid,
            ..Default::default()
        };
        let inp = Inputs::new(PanelSettings::default(), ss, PowerSettings::default());
        let (mut h, _, s) = run(&inp);
        wait_for(|| matches!(s.last(), Some(StripCall::Show(..))));
        let Some(StripCall::Show(px, b)) = s.last() else {
            h.stop();
            panic!("no show");
        };
        h.stop();
        assert_eq!(px[0], [255; 3]);
        assert_eq!(b, 200);
    }

    #[test]
    fn stop_blanks_both() {
        let ps = PanelSettings {
            content: white(),
            ..Default::default()
        };
        let ss = StripSettings {
            on: true,
            ..Default::default()
        };
        let inp = Inputs::new(ps, ss, PowerSettings::default());
        let (mut h, p, s) = run(&inp);
        wait_for(|| {
            matches!(p.last(), Some(PanelCall::Show(..)))
                && matches!(s.last(), Some(StripCall::Show(..)))
        });
        h.stop();
        assert_eq!(p.last(), Some(PanelCall::Off));
        assert_eq!(s.last(), Some(StripCall::Off));
    }

    #[test]
    fn drop_stops() {
        let inp = Inputs::new(
            PanelSettings::default(),
            StripSettings::default(),
            PowerSettings::default(),
        );
        let (h, p, _) = run(&inp);
        wait_for(|| p.last().is_some());
        drop(h);
        assert_eq!(p.last(), Some(PanelCall::Off));
    }

    #[test]
    fn engine_renders_page_content() {
        let inp = Inputs::new(
            PanelSettings::default(),
            StripSettings::default(),
            PowerSettings::default(),
        );
        *inp.shown.lock().unwrap() = Some(Drawable::Page(PageKind::Text {
            text: "Hi".into(),
            color: Rgb { r: 255, g: 0, b: 0 },
            icon: None,
        }));
        let (mut h, p, _) = run(&inp);
        wait_for(|| matches!(p.last(), Some(PanelCall::Show(..))));
        let Some(PanelCall::Show(f, _)) = p.last() else {
            h.stop();
            panic!("no show");
        };
        h.stop();
        assert!(f.px.iter().any(|px| px[0] > 0 && px[1] == 0));
        assert!(f.px.contains(&[0; 3]));
    }

    #[test]
    fn preview_frame_matches_shown() {
        let ps = PanelSettings {
            content: white(),
            white_balance: [0.5, 0.5, 0.5],
            ..Default::default()
        };
        let inp = Inputs::new(ps, StripSettings::default(), PowerSettings::default());
        let (mut h, _, _) = run(&inp);
        wait_for(|| inp.frame.lock().unwrap().is_some());
        h.stop();
        let mut want = Frame::blank();
        render_content(&white(), 0, &mut want);
        assert_eq!(inp.frame.lock().unwrap().clone(), Some(want));
    }

    #[test]
    fn white_balance_goes_to_output_not_frame() {
        let ps = PanelSettings {
            content: white(),
            white_balance: [0.5, 0.5, 0.5],
            ..Default::default()
        };
        let inp = Inputs::new(ps, StripSettings::default(), PowerSettings::default());
        let (mut h, p, _) = run(&inp);
        wait_for(|| matches!(p.last(), Some(PanelCall::Show(..))));
        let Some(PanelCall::Show(f, o)) = p.last() else {
            h.stop();
            panic!("no show");
        };
        h.stop();
        assert_eq!(f.px[0], [255; 3]);
        assert_eq!(o.wb, [0.5; 3]);
        assert_eq!(o.curve, crate::curve::OutputCurve::Cie1931);
    }

    #[test]
    fn strip_time_independent_of_item_start() {
        let ss = StripSettings {
            on: true,
            effect: StripEffect::Rainbow,
            ..Default::default()
        };
        let start = Instant::now();
        let now = start + Duration::from_millis(1500);
        let mut got = [[[0u8; 3]; STRIP_LEDS]; 2];
        for (k, t0) in [start, now].into_iter().enumerate() {
            let fi = FrameInputs {
                panel: PanelSettings::default(),
                shown: Drawable::Content(Content::Blank),
                t0,
                strip: ss.clone(),
                power: PowerSettings::default(),
                lw: None,
            };
            let mut bufs = Buffers {
                frame: Frame::blank(),
                strip: [[0; 3]; STRIP_LEDS],
                lw: None,
                fx: StripFx::default(),
            };
            tick(
                &fi,
                now,
                start,
                &NoMedia,
                false,
                &mut bufs,
                &mut FakePanel::new(),
                &mut FakeStrip::new(),
            );
            got[k] = bufs.strip;
        }
        assert_eq!(got[0], got[1]);
        let mut want = [[0u8; 3]; STRIP_LEDS];
        strip_pixels(&ss, 1500, &mut want);
        assert_eq!(got[0], want);
    }

    fn lw_inputs(pct: u8) -> Arc<LwInputs> {
        let mut settings = crate::models::LwSettings::default();
        settings.night.brightness_pct = pct;
        Arc::new(LwInputs {
            settings,
            data: Arc::default(),
            rev: 1,
            time: crate::lw::TimeStatus {
                synced: true,
                ..Default::default()
            },
            control: None,
            paused: false,
            paused_until: None,
            show_until: None,
        })
    }

    fn tick_once(fi: &FrameInputs) -> (FakePanel, FakeStrip, PowerStatus, Frame) {
        let (mut p, mut s) = (FakePanel::new(), FakeStrip::new());
        let mut bufs = Buffers {
            frame: Frame::blank(),
            strip: [[0; 3]; STRIP_LEDS],
            lw: None,
            fx: StripFx::default(),
        };
        let now = Instant::now();
        let (st, _) = tick(fi, now, now, &NoMedia, false, &mut bufs, &mut p, &mut s);
        (p, s, st, bufs.frame)
    }

    fn lw_fi(shown: Drawable, lw: Option<Arc<LwInputs>>, strip: StripSettings) -> FrameInputs {
        FrameInputs {
            panel: PanelSettings {
                brightness: 100,
                brightness_cap: 100,
                output_curve: crate::curve::OutputCurve::Linear,
                ..Default::default()
            },
            shown,
            t0: Instant::now(),
            strip,
            power: PowerSettings {
                limiter_enabled: false,
                ..PowerSettings::default()
            },
            lw,
        }
    }

    #[test]
    fn lw_none_output_is_unchanged() {
        let ss = StripSettings {
            on: true,
            brightness: 100,
            effect: StripEffect::Scene,
            ..Default::default()
        };
        let d = Drawable::Content(white());
        // White content: the sampled strip is white at the scene factor; inputs on a non-lw
        // drawable change nothing.
        let (p1, s1, ..) = tick_once(&lw_fi(d.clone(), None, ss.clone()));
        let (p2, s2, ..) = tick_once(&lw_fi(d, Some(lw_inputs(15)), ss));
        assert_eq!(p1.last(), p2.last());
        assert_eq!(s1.last(), s2.last());
        let Some(StripCall::Show(c, b)) = s1.last() else {
            panic!("no show")
        };
        assert_eq!((c[0], b), ([255; 3], 60));
    }

    #[test]
    fn scene_strip_is_dark_with_panel_off() {
        let ss = StripSettings {
            on: true,
            effect: StripEffect::Scene,
            ..Default::default()
        };
        let mut fi = lw_fi(Drawable::Content(white()), None, ss);
        fi.panel.on = false;
        let (_, s, ..) = tick_once(&fi);
        assert!(matches!(s.last(), Some(StripCall::Show(c, _)) if c.iter().all(|x| *x == [0; 3])));
    }

    #[test]
    fn night_scale_reaches_panel_and_strip_follows() {
        let ss = StripSettings {
            on: true,
            brightness: 200,
            effect: StripEffect::Scene,
            ..Default::default()
        };
        let mode = Drawable::Lw(crate::lw::LwMode::Playlist(crate::lw::LwPlaylist::Night));
        let (p, s, ..) = tick_once(&lw_fi(mode, Some(lw_inputs(20)), ss));
        let Some(PanelCall::Show(_, o)) = p.last() else {
            panic!("no show")
        };
        assert!((o.brightness - 20.0).abs() < 1e-3, "{}", o.brightness);
        // Night keeps the strip dark.
        assert!(matches!(s.last(), Some(StripCall::Show(c, _)) if c.iter().all(|x| *x == [0; 3])));
    }

    #[test]
    fn lw_scale_is_before_limiter_and_never_boosts() {
        let mode = Drawable::Lw(crate::lw::LwMode::Playlist(crate::lw::LwPlaylist::Home));
        let mut fi = lw_fi(mode, Some(lw_inputs(15)), StripSettings::default());
        fi.power = PowerSettings {
            j1_budget_a: 2.0,
            ..PowerSettings::default()
        };
        let (p, _, st, _) = tick_once(&fi);
        assert!(st.scale < 1.0, "limiter should bind");
        let Some(PanelCall::Show(_, o)) = p.last() else {
            panic!("no show")
        };
        assert!(o.brightness <= 100.0 * st.scale + 1e-3);
        // Night at 100% still never exceeds the user's brightness.
        let mode = Drawable::Lw(crate::lw::LwMode::Playlist(crate::lw::LwPlaylist::Night));
        let (p, ..) = tick_once(&lw_fi(mode, Some(lw_inputs(100)), StripSettings::default()));
        let Some(PanelCall::Show(_, o)) = p.last() else {
            panic!("no show")
        };
        assert!(o.brightness <= 100.0);
    }

    #[test]
    fn scene_strip_mirrors_non_lw_frame() {
        let ss = StripSettings {
            on: true,
            effect: StripEffect::Scene,
            color: crate::models::Rgb { r: 0, g: 0, b: 0 },
            ..Default::default()
        };
        let red = Content::Solid {
            color: crate::models::Rgb { r: 200, g: 0, b: 0 },
        };
        let (_, s, ..) = tick_once(&lw_fi(Drawable::Content(red), None, ss));
        let Some(StripCall::Show(c, _)) = s.last() else {
            panic!("no show")
        };
        assert!(c.iter().all(|p| *p == [200, 0, 0]), "{:?}", c[0]);
    }

    #[test]
    fn designed_lw_strip_bypasses_smoothing() {
        let ss = StripSettings {
            on: true,
            effect: StripEffect::Scene,
            smoothing_ms: 2000,
            ..Default::default()
        };
        let (mut p, mut s) = (FakePanel::new(), FakeStrip::new());
        let mut bufs = Buffers {
            frame: Frame::blank(),
            strip: [[0; 3]; STRIP_LEDS],
            lw: None,
            fx: StripFx::default(),
        };
        let now = Instant::now();
        let white = lw_fi(Drawable::Content(white()), None, ss.clone());
        tick(&white, now, now, &NoMedia, false, &mut bufs, &mut p, &mut s);
        // Night is a designed (dark) strip: it must not drag the white tail along.
        let night = Drawable::Lw(crate::lw::LwMode::Playlist(crate::lw::LwPlaylist::Night));
        let night = lw_fi(night, Some(lw_inputs(20)), ss);
        let later = now + Duration::from_millis(33);
        tick(
            &night, later, now, &NoMedia, false, &mut bufs, &mut p, &mut s,
        );
        assert!(matches!(s.last(), Some(StripCall::Show(c, _)) if c.iter().all(|x| *x == [0; 3])));
    }

    #[test]
    fn region_rows_resolves() {
        assert_eq!(region_rows(SampleRegion::Auto, Some((38, 44))), (38, 44));
        assert_eq!(region_rows(SampleRegion::Auto, None), (56, 63));
        assert_eq!(region_rows(SampleRegion::Full, Some((38, 44))), (0, 63));
    }
}
