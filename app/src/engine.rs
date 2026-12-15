//! 60 fps render loop: content -> white balance -> power limit -> drivers.

use crate::hw::{Panel, Strip};
use crate::models::{PanelSettings, PowerSettings, StripSettings};
use crate::power::{estimate, limit, PowerStatus};
use crate::render::{apply_white_balance, render_content, strip_pixels, Frame, STRIP_LEDS};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::thread::{sleep, spawn, JoinHandle};
use std::time::{Duration, Instant};

/// What the engine needs from the application state.
pub trait EngineInputs: Send + Sync {
    fn frame_inputs(&self) -> (PanelSettings, StripSettings, PowerSettings);
    fn publish_power(&self, p: PowerStatus);
}

const FPS_PERIOD: Duration = Duration::from_micros(16_667);
const PUBLISH_EVERY: Duration = Duration::from_secs(1);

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
}

fn tick(
    (ps, ss, pw): &(PanelSettings, StripSettings, PowerSettings),
    t_ms: u64,
    bufs: &mut Buffers,
    panel: &mut dyn Panel,
    strip: &mut dyn Strip,
) -> PowerStatus {
    let Buffers { frame, strip: spx } = bufs;
    if ps.on {
        render_content(&ps.content, t_ms, frame);
        apply_white_balance(frame, ps.white_balance);
    } else {
        frame.px.fill([0; 3]);
    }
    if ss.on {
        strip_pixels(ss, t_ms, spx);
    } else {
        spx.fill([0; 3]);
    }
    let est = estimate(frame, ps.brightness, spx, ss.brightness, pw);
    let scale = limit(&est, pw);
    let pb = scaled(ps.brightness, scale);
    if ps.on && pb > 0 {
        panel.show(frame, pb);
    } else {
        panel.off();
    }
    let sb = scaled(ss.brightness, scale);
    if ss.on && sb > 0 {
        strip.show(spx, sb);
    } else {
        strip.off();
    }
    PowerStatus {
        estimate: est,
        scale,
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
            let mut bufs = Buffers {
                frame: Frame::blank(),
                strip: [[0; 3]; STRIP_LEDS],
            };
            while !flag.load(Relaxed) {
                let now = Instant::now();
                let t_ms = now.duration_since(start).as_millis() as u64;
                let status = tick(
                    &inputs.frame_inputs(),
                    t_ms,
                    &mut bufs,
                    &mut *panel,
                    &mut *strip,
                );
                if last_pub.is_none_or(|p| now.duration_since(p) >= PUBLISH_EVERY) {
                    inputs.publish_power(status);
                    last_pub = Some(now);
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
mod tests {
    use super::*;
    use crate::hw::{FakePanel, FakeStrip, PanelCall, StripCall};
    use crate::models::{Content, Rgb, StripEffect};
    use std::sync::{Mutex, PoisonError};

    struct Inputs {
        cfg: Mutex<(PanelSettings, StripSettings, PowerSettings)>,
        power: Mutex<Option<PowerStatus>>,
    }

    impl Inputs {
        fn new(p: PanelSettings, s: StripSettings, w: PowerSettings) -> Arc<Self> {
            Arc::new(Self {
                cfg: Mutex::new((p, s, w)),
                power: Mutex::new(None),
            })
        }
    }

    impl EngineInputs for Inputs {
        fn frame_inputs(&self) -> (PanelSettings, StripSettings, PowerSettings) {
            self.cfg
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
        }
        fn publish_power(&self, p: PowerStatus) {
            *self.power.lock().unwrap_or_else(PoisonError::into_inner) = Some(p);
        }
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
        assert_eq!(b, 50);
        assert_eq!(f.px[0], [10, 20, 30]);
    }

    #[test]
    fn engine_applies_limit() {
        let pw = PowerSettings::default();
        let ps = PanelSettings {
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
        assert_eq!(b, (100.0 * st.scale).floor() as u8);
        assert!(
            f32::from(b) / 100.0 * 2.0 * pw.full_white_a_per_panel
                <= pw.j1_budget_a - pw.pi_reserve_a + 1e-3
        );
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
}
