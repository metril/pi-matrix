//! Random-event scheduler (REF L1194-1235: `evCtx`, `evMean`, `evOk`, `evGap`, `evFire`, `evTick`).
//! The `ev` stream (`Rand::u`) feeds the scheduler, every event start and the world inits.

use super::m;
use super::rng::{r_e, r_r, Rand};
use super::world::{Sky, Tod, World, WorldCtx, WorldOpts, Wx};
use std::any::Any;

/// REF `evCtx`: what an event definition may look at.
#[derive(Clone, Copy, Debug)]
pub struct EvQ {
    pub tod: Tod,
    pub day: bool,
    pub dusk: bool,
    pub night: bool,
    pub wx: Wx,
    pub wind: f64,
    pub haze: f64,
    pub lights: bool,
    /// Rain or storm.
    pub rain: bool,
    pub snow: bool,
    pub storm: bool,
    pub clear: bool,
    pub t: f64,
    pub dt: f64,
    /// `wind / 40`.
    pub wf: f64,
    /// REF `c.s.nightPlaylist`.
    pub np: bool,
    /// The scene by name, for worlds that draw all twelve.
    pub sky: Sky,
}

impl EvQ {
    /// `dt` of 0 falls back to 0.05 (REF `c.dt || 0.05`).
    pub fn new(o: &WorldOpts, t: f64, dt: f64, np: bool) -> Self {
        EvQ {
            tod: o.tod,
            day: o.tod == Tod::Day,
            dusk: o.tod == Tod::Dusk,
            night: o.tod == Tod::Night,
            wx: o.wx,
            wind: o.wind,
            haze: o.haze,
            lights: o.lights,
            rain: o.wx == Wx::Rain || o.wx == Wx::Storm,
            snow: o.wx == Wx::Snow,
            storm: o.wx == Wx::Storm,
            clear: o.wx == Wx::Clear,
            t,
            dt: if dt == 0.0 { 0.05 } else { dt },
            wf: o.wind / 40.0,
            np,
            sky: o.sky,
        }
    }
}

/// One entry of a world's event list: mean seconds between occurrences, duration, flags.
/// `night` = allowed in the night playlist (and listed as "N" in REF), `nat` = night-native
/// (exempt from the x2 night mean).
#[derive(Clone, Copy)]
pub struct EvDef {
    pub id: &'static str,
    pub mean: f64,
    pub dur: f64,
    pub night: bool,
    pub nat: bool,
    pub ok: Option<fn(&EvQ) -> bool>,
}

impl EvDef {
    pub const fn new(id: &'static str, mean: f64, dur: f64) -> Self {
        EvDef {
            id,
            mean,
            dur,
            night: false,
            nat: false,
            ok: None,
        }
    }
    pub const fn night(mut self) -> Self {
        self.night = true;
        self
    }
    /// Night-native (implies night-capable).
    pub const fn nat(mut self) -> Self {
        self.night = true;
        self.nat = true;
        self
    }
    pub const fn ok(mut self, f: fn(&EvQ) -> bool) -> Self {
        self.ok = Some(f);
        self
    }
}

/// A running event (REF `S.act`). Event-specific fields live in `ext`.
pub struct Act {
    pub id: &'static str,
    pub t0: f64,
    /// Seconds since start.
    pub tt: f64,
    /// Progress 0..1.
    pub p: f64,
    pub dur: f64,
    /// Set by `ev_start` to cancel the event.
    pub skip: bool,
    pub demo: bool,
    /// REF `e.dir` (`dir_of` sets it to +1/-1).
    pub dir: f64,
    pub x: f64,
    pub y: f64,
    pub ext: Box<dyn Any + Send>,
}

impl Act {
    pub fn new(d: &EvDef, t0: f64, demo: bool) -> Self {
        Act {
            id: d.id,
            t0,
            tt: 0.0,
            p: 0.0,
            dur: if demo { f64::min(d.dur, 10.0) } else { d.dur },
            skip: false,
            demo,
            dir: 1.0,
            x: 0.0,
            y: 0.0,
            ext: Box::new(()),
        }
    }
    pub fn set_ext<T: Any + Send>(&mut self, v: T) {
        self.ext = Box::new(v);
    }
    /// Panics if the event stored a different type (a bug in the world).
    pub fn ext<T: Any>(&self) -> &T {
        self.ext.downcast_ref().expect("event ext type")
    }
    pub fn ext_mut<T: Any>(&mut self) -> &mut T {
        self.ext.downcast_mut().expect("event ext type")
    }
}

/// REF `c.st.ev`.
pub struct EvState {
    pub act: Option<Act>,
    cd: Vec<(&'static str, f64)>,
    last: Option<&'static str>,
    trg: Option<u64>,
    fid: Option<String>,
    /// Absolute time of the next event.
    pub next: f64,
}

impl EvState {
    pub fn active_id(&self) -> Option<&'static str> {
        self.act.as_ref().map(|a| a.id)
    }
    /// Forget the last forced event so the same id fires again.
    pub fn rearm_force(&mut self) {
        self.fid = None;
    }
    /// Delay the next event and the running one by `secs`.
    pub fn shift(&mut self, secs: f64) {
        self.next += secs;
        if let Some(a) = self.act.as_mut() {
            a.t0 += secs;
        }
    }
    fn cooling(&self, id: &str, t: f64) -> bool {
        self.cd.iter().any(|(i, c)| *i == id && *c > t)
    }
}

/// REF `evMean`.
pub fn ev_mean(d: &EvDef, q: &EvQ, np: bool) -> f64 {
    d.mean
        * if np {
            3.0
        } else if q.night && !d.nat {
            2.0
        } else if q.dusk {
            0.8
        } else {
            1.0
        }
}

/// REF `evOk`.
pub fn ev_ok(d: &EvDef, q: &EvQ, np: bool) -> bool {
    (!np || d.night) && d.ok.is_none_or(|f| f(q))
}

/// REF `evGap`: one `rE` draw unless no event is eligible (then 60 s, no draw).
pub fn ev_gap(list: &[EvDef], q: &EvQ, np: bool, demo: bool, prev: f64, ev: &mut dyn Rand) -> f64 {
    if demo {
        return f64::max(0.6, r_r(ev, 6.0, 10.0) - prev);
    }
    let sum: f64 = list
        .iter()
        .filter(|d| ev_ok(d, q, np))
        .map(|d| 1.0 / ev_mean(d, q, np))
        .sum();
    if sum <= 0.0 {
        return 60.0;
    }
    f64::max(45.0, r_e(ev) / sum)
}

/// REF `evFire`: pick an event (`forced`: ignore cool-down, uniform weights) and start it.
fn ev_fire(
    s: &mut EvState,
    w: &mut dyn World,
    q: &EvQ,
    ctx: &WorldCtx,
    forced: bool,
    ev: &mut dyn Rand,
) -> bool {
    let list = w.events();
    let (t, np, demo) = (q.t, ctx.night_playlist, ctx.demo);
    let mut el: Vec<&EvDef> = list
        .iter()
        .filter(|d| ev_ok(d, q, np) && Some(d.id) != s.last && (forced || !s.cooling(d.id, t)))
        .collect();
    if el.is_empty() && forced {
        el = list.iter().filter(|d| ev_ok(d, q, np)).collect();
    }
    if el.is_empty() {
        s.next = t + ev_gap(list, q, np, demo, 0.0, ev);
        return false;
    }
    let ws: Vec<f64> = el
        .iter()
        .map(|d| {
            let mean = ev_mean(d, q, np);
            if forced {
                1.0
            } else if demo {
                1.0 / m::sqrt(mean)
            } else {
                1.0 / mean
            }
        })
        .collect();
    let total: f64 = ws.iter().sum();
    let mut r = ev.u() * total;
    let mut pick = el[el.len() - 1];
    for (d, wt) in el.iter().zip(&ws) {
        r -= wt;
        if r <= 0.0 {
            pick = d;
            break;
        }
    }
    let mut a = Act::new(pick, t, demo);
    w.ev_start(&mut a, q, ev);
    if a.skip {
        s.act = None;
        s.next = t + 3.0;
        return false;
    }
    s.act = Some(a);
    true
}

/// REF `evTick`. Creates the state on the first call (one `rE` draw unless no event is eligible).
/// `dt` is the raw frame step (pause shifts the timers by it).
pub fn ev_tick(
    st: &mut Option<EvState>,
    w: &mut dyn World,
    q: &EvQ,
    ctx: &WorldCtx,
    dt: f64,
    ev: &mut dyn Rand,
) {
    let t = q.t;
    let (np, demo) = (ctx.night_playlist, ctx.demo);
    if st.is_none() {
        let mut s = EvState {
            act: None,
            cd: Vec::new(),
            last: None,
            trg: ctx.trigger,
            fid: None,
            next: 0.0,
        };
        s.next = t + ev_gap(w.events(), q, np, demo, 0.0, ev);
        *st = Some(s);
    }
    let Some(s) = st.as_mut() else { return };
    if ctx.paused {
        s.next += dt;
        if let Some(a) = s.act.as_mut() {
            a.t0 += dt;
        }
        return;
    }
    let force = ctx.force.filter(|f| !f.is_empty());
    if let Some(fid) = force.filter(|f| s.fid.as_deref() != Some(*f)) {
        s.fid = Some(fid.to_owned());
        let fd = w.events().iter().find(|d| d.id == fid).copied();
        if let Some(fd) = fd {
            if let Some(old) = s.act.take() {
                w.ev_end(&old);
            }
            let mut a = Act::new(&fd, t, demo);
            w.ev_start(&mut a, q, ev);
            s.act = if a.skip { None } else { Some(a) };
        }
    } else if ctx.trigger != s.trg {
        s.trg = ctx.trigger;
        if let Some(old) = s.act.take() {
            w.ev_end(&old);
        }
        ev_fire(s, w, q, ctx, true, ev);
    } else if s.act.is_none() && t >= s.next {
        ev_fire(s, w, q, ctx, false, ev);
    }
    if let Some(a) = s.act.as_mut() {
        a.tt = t - a.t0;
        a.p = a.tt / a.dur;
        if a.p >= 1.0 {
            if let Some(done) = s.act.take() {
                let mean = w
                    .events()
                    .iter()
                    .find(|d| d.id == done.id)
                    .map_or(0.0, |d| d.mean);
                let until = t + if demo { 30.0 } else { 2.0 * mean };
                s.cd.retain(|(i, _)| *i != done.id);
                s.cd.push((done.id, until));
                s.last = Some(done.id);
                s.next = t + ev_gap(w.events(), q, np, demo, done.dur, ev);
                w.ev_end(&done);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::canvas::Canvas;
    use crate::rng::Seq;
    use crate::world::{Fx, WorldOpts};
    use std::sync::{Arc, Mutex};

    /// Draws a fixed word: `u()` = (x+1)/2^32.
    struct Fixed(u32, u64);
    impl Rand for Fixed {
        fn next_u32(&mut self) -> u32 {
            self.1 += 1;
            self.0
        }
        fn draws(&self) -> u64 {
            self.1
        }
    }

    type Log = Arc<Mutex<Vec<(f64, &'static str)>>>;

    struct TestWorld {
        list: &'static [EvDef],
        log: Log,
        ends: Log,
    }

    impl World for TestWorld {
        fn id(&self) -> &'static str {
            "test"
        }
        fn draw(&mut self, _cv: &mut Canvas, _f: &mut Fx, _o: &WorldOpts) {}
        fn events(&self) -> &'static [EvDef] {
            self.list
        }
        fn ev_start(&mut self, a: &mut Act, q: &EvQ, _ev: &mut dyn Rand) {
            if a.id == "skipper" {
                a.skip = true;
            }
            self.log.lock().unwrap().push((q.t, a.id));
        }
        fn ev_end(&mut self, a: &Act) {
            self.ends.lock().unwrap().push((a.t0 + a.dur, a.id));
        }
    }

    const BASE: [EvDef; 3] = [
        EvDef::new("a", 100.0, 5.0),
        EvDef::new("b", 150.0, 8.0).night(),
        EvDef::new("c", 60.0, 3.0).nat().ok(|q| q.night),
    ];

    fn world(list: &'static [EvDef]) -> (TestWorld, Log, Log) {
        let (l, e): (Log, Log) = Default::default();
        (
            TestWorld {
                list,
                log: l.clone(),
                ends: e.clone(),
            },
            l,
            e,
        )
    }

    fn opts(tod: Tod, wx: Wx) -> WorldOpts {
        crate::world::wnorm(&crate::world::WorldIn {
            tod: Some(tod),
            wx: Some(wx),
            ..Default::default()
        })
    }

    fn drive(
        w: &mut TestWorld,
        o: &WorldOpts,
        ctx: &WorldCtx,
        ev: &mut dyn Rand,
        ticks: usize,
        dt: f64,
    ) -> Option<EvState> {
        let mut st = None;
        for i in 0..ticks {
            let q = EvQ::new(o, i as f64 * dt, dt, ctx.night_playlist);
            ev_tick(&mut st, w, &q, ctx, dt, ev);
        }
        st
    }

    #[test]
    fn mean_ok_and_gap() {
        let o = opts(Tod::Night, Wx::Clear);
        let q = EvQ::new(&o, 0.0, 0.05, false);
        let (a, b, c) = (&BASE[0], &BASE[1], &BASE[2]);
        assert_eq!(ev_mean(a, &q, false), 200.0);
        assert_eq!(ev_mean(c, &q, false), 60.0);
        assert_eq!(ev_mean(a, &q, true), 300.0);
        assert!(ev_ok(c, &q, false) && !ev_ok(a, &q, true) && ev_ok(b, &q, true));
        let dusk = EvQ::new(&opts(Tod::Dusk, Wx::Clear), 0.0, 0.05, false);
        assert_eq!(ev_mean(a, &dusk, false), 80.0);
        // u = 0.5 -> E = ln 2.
        let mut f = Fixed(0x7fff_ffff, 0);
        let g = ev_gap(&BASE, &q, false, false, 0.0, &mut f);
        let sum = 1.0 / 200.0 + 1.0 / 300.0 + 1.0 / 60.0;
        assert!((g - f64::max(45.0, std::f64::consts::LN_2 / sum)).abs() < 1e-9);
        assert_eq!(f.draws(), 1);
        // Night playlist: only night-capable events, x3 means.
        let g = ev_gap(&BASE, &q, true, false, 0.0, &mut Fixed(0x7fff_ffff, 0));
        let sum = 1.0 / 450.0 + 1.0 / 180.0;
        assert!((g - f64::max(45.0, std::f64::consts::LN_2 / sum)).abs() < 1e-9);
        // A zero variate clamps to 45 s.
        assert_eq!(
            ev_gap(&BASE, &q, false, false, 0.0, &mut Fixed(u32::MAX, 0)),
            45.0
        );
    }

    #[test]
    fn nothing_eligible_retries_in_60s_without_drawing() {
        static NONE: [EvDef; 1] = [EvDef::new("x", 10.0, 1.0).ok(|_| false)];
        let (mut w, log, _) = world(&NONE);
        let mut ev = Seq::new(1);
        let st = drive(
            &mut w,
            &opts(Tod::Day, Wx::Clear),
            &WorldCtx::default(),
            &mut ev,
            10,
            0.5,
        );
        assert_eq!(ev.draws(), 0);
        assert_eq!(st.unwrap().next, 60.0);
        assert!(log.lock().unwrap().is_empty());
    }

    #[test]
    fn long_run_invariants() {
        let (mut w, log, ends) = world(&BASE);
        let mut ev = Seq::new(7);
        let o = opts(Tod::Night, Wx::Clear);
        let dt = 1.0;
        let mut st = None;
        let mut t = 0.0;
        while ev.draws() < 100_000 {
            let q = EvQ::new(&o, t, dt, false);
            ev_tick(&mut st, &mut w, &q, &WorldCtx::default(), dt, &mut ev);
            t += dt;
        }
        let starts = log.lock().unwrap().clone();
        let ends = ends.lock().unwrap().clone();
        assert!(starts.len() > 20_000, "{}", starts.len());
        assert!(starts[0].0 >= 45.0);
        let mean = |id: &str| BASE.iter().find(|d| d.id == id).unwrap().mean;
        let dur = |id: &str| BASE.iter().find(|d| d.id == id).unwrap().dur;
        let mut seen = std::collections::HashMap::new();
        for (i, (ts, id)) in starts.iter().enumerate() {
            if i > 0 {
                let (tp, idp) = starts[i - 1];
                assert_ne!(*id, idp, "last event excluded");
                // End of the previous one plus the 45 s floor (1 s tick granularity).
                assert!(*ts >= tp + dur(idp) + 45.0 - dt, "gap {ts} {tp}");
            }
            if let Some(prev) = seen.get(id) {
                let end: f64 = *prev + dur(id);
                assert!(
                    *ts >= end + 2.0 * mean(id) - 2.0 * dt,
                    "cooldown {id} {ts} {end}"
                );
            }
            seen.insert(*id, *ts);
        }
        assert!(ends.len() + 1 >= starts.len());
        assert_eq!(seen.len(), 3);
    }

    #[test]
    fn night_playlist_only_night_events() {
        let (mut w, log, _) = world(&BASE);
        let ctx = WorldCtx {
            night_playlist: true,
            ..Default::default()
        };
        drive(
            &mut w,
            &opts(Tod::Night, Wx::Clear),
            &ctx,
            &mut Seq::new(3),
            200_000,
            1.0,
        );
        let l = log.lock().unwrap();
        assert!(l.len() > 100);
        assert!(l.iter().all(|(_, id)| *id == "b" || *id == "c"));
    }

    #[test]
    fn ok_filter_follows_conditions() {
        let (mut w, log, _) = world(&BASE);
        drive(
            &mut w,
            &opts(Tod::Day, Wx::Clear),
            &WorldCtx::default(),
            &mut Seq::new(5),
            100_000,
            1.0,
        );
        assert!(log.lock().unwrap().iter().all(|(_, id)| *id != "c"));
    }

    #[test]
    fn forced_event_draws_nothing_to_pick() {
        let (mut w, log, _) = world(&BASE);
        let mut ev = Seq::new(9);
        let ctx = WorldCtx {
            force: Some("b"),
            ..Default::default()
        };
        let o = opts(Tod::Day, Wx::Clear);
        let mut st = None;
        let q = EvQ::new(&o, 10.0, 0.05, false);
        ev_tick(&mut st, &mut w, &q, &ctx, 0.05, &mut ev);
        // Fresh state: one rE; the forced start itself draws nothing.
        assert_eq!(ev.draws(), 1);
        assert_eq!(log.lock().unwrap().as_slice(), &[(10.0, "b")]);
        assert_eq!(st.as_ref().unwrap().active_id(), Some("b"));
        // Same force value: not restarted.
        let q = EvQ::new(&o, 10.05, 0.05, false);
        ev_tick(&mut st, &mut w, &q, &ctx, 0.05, &mut ev);
        assert_eq!(log.lock().unwrap().len(), 1);
        // Runs to completion, then the cool-down applies.
        let q = EvQ::new(&o, 19.0, 0.05, false);
        ev_tick(&mut st, &mut w, &q, &ctx, 0.05, &mut ev);
        let s = st.as_ref().unwrap();
        assert!(s.act.is_none() && s.last == Some("b") && s.cooling("b", 20.0));
        assert_eq!(ev.draws(), 2);
    }

    #[test]
    fn forced_unknown_or_skipped_does_nothing() {
        static L: [EvDef; 1] = [EvDef::new("skipper", 10.0, 5.0)];
        let (mut w, log, _) = world(&L);
        let o = opts(Tod::Day, Wx::Clear);
        for f in ["nope", "skipper"] {
            let mut st = None;
            let ctx = WorldCtx {
                force: Some(f),
                ..Default::default()
            };
            ev_tick(
                &mut st,
                &mut w,
                &EvQ::new(&o, 1.0, 0.05, false),
                &ctx,
                0.05,
                &mut Seq::new(1),
            );
            assert!(st.unwrap().act.is_none());
        }
        assert_eq!(log.lock().unwrap().len(), 1);
    }

    #[test]
    fn skip_retries_in_3s() {
        static L: [EvDef; 1] = [EvDef::new("skipper", 10.0, 5.0)];
        let (mut w, log, _) = world(&L);
        let o = opts(Tod::Day, Wx::Clear);
        let mut ev = Seq::new(2);
        let mut st = None;
        let mut t = 0.0;
        while log.lock().unwrap().is_empty() {
            ev_tick(
                &mut st,
                &mut w,
                &EvQ::new(&o, t, 0.5, false),
                &WorldCtx::default(),
                0.5,
                &mut ev,
            );
            t += 0.5;
        }
        let s = st.unwrap();
        assert!(s.act.is_none() && s.last.is_none());
        assert_eq!(s.next, t - 0.5 + 3.0);
        // fresh-state rE and the pick draw only
        assert_eq!(ev.draws(), 2);
    }

    #[test]
    fn trigger_fires_only_on_change() {
        let (mut w, log, _) = world(&BASE);
        let o = opts(Tod::Day, Wx::Clear);
        let mut ev = Seq::new(4);
        let mut st = None;
        let c0 = WorldCtx {
            trigger: Some(1),
            ..Default::default()
        };
        ev_tick(
            &mut st,
            &mut w,
            &EvQ::new(&o, 1.0, 0.05, false),
            &c0,
            0.05,
            &mut ev,
        );
        assert!(
            log.lock().unwrap().is_empty(),
            "seeded value is not a change"
        );
        let c1 = WorldCtx {
            trigger: Some(2),
            ..Default::default()
        };
        ev_tick(
            &mut st,
            &mut w,
            &EvQ::new(&o, 2.0, 0.05, false),
            &c1,
            0.05,
            &mut ev,
        );
        assert_eq!(log.lock().unwrap().len(), 1);
        ev_tick(
            &mut st,
            &mut w,
            &EvQ::new(&o, 2.05, 0.05, false),
            &c1,
            0.05,
            &mut ev,
        );
        assert_eq!(log.lock().unwrap().len(), 1);
    }

    #[test]
    fn pause_shifts_timers() {
        let (mut w, log, _) = world(&BASE);
        let o = opts(Tod::Day, Wx::Clear);
        let mut ev = Seq::new(6);
        let mut st = None;
        ev_tick(
            &mut st,
            &mut w,
            &EvQ::new(&o, 0.0, 0.05, false),
            &WorldCtx::default(),
            0.05,
            &mut ev,
        );
        let next = st.as_ref().unwrap().next;
        let ctx = WorldCtx {
            paused: true,
            ..Default::default()
        };
        for i in 1..=100 {
            ev_tick(
                &mut st,
                &mut w,
                &EvQ::new(&o, i as f64 * 0.05, 0.05, false),
                &ctx,
                0.05,
                &mut ev,
            );
        }
        assert!((st.as_ref().unwrap().next - (next + 5.0)).abs() < 1e-9);
        // Even far past `next` nothing starts while paused.
        ev_tick(
            &mut st,
            &mut w,
            &EvQ::new(&o, 1e6, 0.05, false),
            &ctx,
            0.05,
            &mut ev,
        );
        assert!(log.lock().unwrap().is_empty());
    }
}
