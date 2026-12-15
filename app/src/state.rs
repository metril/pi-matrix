//! Shared application state and the event bus feeding WebSocket clients.

use crate::engine::EngineInputs;
use crate::fanlink::{FanClient, FanStatus};
use crate::models::{
    Content, FanSettings, FieldError, PanelSettings, PowerSettings, StripSettings,
};
use crate::power::{PowerEstimate, PowerStatus};
use crate::settings::{SettingsError, SettingsStore};
use crate::stats::{Stats, StatsReader};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread::{sleep, spawn};
use std::time::{Duration, Instant};
use utoipa::ToSchema;

const QUEUE: usize = 64;
const STATS_REPUBLISH: Duration = Duration::from_secs(30);

#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq)]
pub struct FullState {
    pub panel: PanelSettings,
    pub strip: StripSettings,
    pub fans: Option<FanStatus>,
    pub stats: Stats,
    pub power: PowerStatus,
    pub power_settings: PowerSettings,
}

/// Adjacently tagged (`{"type": ..., "data": ...}`) because `Fans` carries an Option.
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum Event {
    Full(FullState),
    Panel(PanelSettings),
    Strip(StripSettings),
    Fans(Option<FanStatus>),
    Stats(Stats),
    Power(PowerStatus),
    PowerSettings(PowerSettings),
}

/// Receiving end of the bus. Disconnects when the subscriber falls behind.
pub struct Subscription {
    rx: Receiver<Event>,
}

impl Subscription {
    /// Next event, or None on timeout or when closed.
    pub fn recv_timeout(&self, d: Duration) -> Option<Event> {
        self.rx.recv_timeout(d).ok()
    }

    pub fn try_iter(&self) -> impl Iterator<Item = Event> + '_ {
        self.rx.try_iter()
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Override {
    content: Content,
    until: Instant,
}

struct Live {
    stats: Stats,
    stats_at: Instant,
    fans: Option<FanStatus>,
    power: PowerStatus,
}

pub struct AppState {
    pub settings: SettingsStore,
    pub fans: FanClient,
    pub stats: StatsReader,
    subs: Mutex<Vec<SyncSender<Event>>>,
    live: Mutex<Live>,
    over: Mutex<Option<Override>>,
    /// Serialises setters (update + publish + fan push) so events and pushes stay ordered.
    order: Mutex<()>,
    stop: AtomicBool,
}

fn zero_power() -> PowerStatus {
    PowerStatus {
        estimate: PowerEstimate {
            panel_a: [0.0; 2],
            strip_a: 0.0,
        },
        scale: 1.0,
    }
}

/// Ignores uptime and small float jitter (temp, mem and disk 0.5, load 0.05, clock 10 MHz).
fn stats_changed(old: &Stats, new: &Stats) -> bool {
    let far = |a: f32, b: f32, tol: f32| (a - b).abs() >= tol;
    let mut o = old.clone();
    o.uptime_s = new.uptime_s;
    for (a, b, tol) in [
        (&mut o.temp_c, new.temp_c, 0.5),
        (&mut o.mem_used_pct, new.mem_used_pct, 0.5),
        (&mut o.disk_used_pct, new.disk_used_pct, 0.5),
        (&mut o.load_1m, new.load_1m, 0.05),
        (&mut o.clock_mhz, new.clock_mhz, 10.0),
    ] {
        if !far(*a, b, tol) {
            *a = b;
        }
    }
    o != *new
}

fn power_changed(a: &PowerStatus, b: &PowerStatus) -> bool {
    (a.scale - b.scale).abs() >= 0.01
        || (a.estimate.strip_a - b.estimate.strip_a).abs() >= 0.05
        || a.estimate
            .panel_a
            .iter()
            .zip(&b.estimate.panel_a)
            .any(|(x, y)| (x - y).abs() >= 0.05)
}

impl AppState {
    pub fn new(settings: SettingsStore, fans: FanClient, stats: StatsReader) -> Arc<AppState> {
        let live = Live {
            stats: stats.read(),
            stats_at: Instant::now(),
            fans: fans.status(),
            power: zero_power(),
        };
        Arc::new(AppState {
            settings,
            fans,
            stats,
            subs: Mutex::new(Vec::new()),
            live: Mutex::new(live),
            over: Mutex::new(None),
            order: Mutex::new(()),
            stop: AtomicBool::new(false),
        })
    }

    pub fn snapshot(&self) -> FullState {
        Self::snap(&self.settings, &lock(&self.live))
    }

    fn snap(settings: &SettingsStore, l: &Live) -> FullState {
        let s = settings.get();
        FullState {
            panel: s.panel,
            strip: s.strip,
            fans: l.fans.clone(),
            stats: l.stats.clone(),
            power: l.power.clone(),
            power_settings: s.power,
        }
    }

    /// Yields `Full` first, then changes.
    pub fn subscribe(&self) -> Subscription {
        let (tx, rx) = sync_channel(QUEUE);
        // Lock order live -> subs, as in the publishers that hold `live`.
        let live = lock(&self.live);
        let mut subs = lock(&self.subs);
        let _ = tx.try_send(Event::Full(Self::snap(&self.settings, &live)));
        subs.push(tx);
        Subscription { rx }
    }

    fn publish(&self, e: Event) {
        lock(&self.subs).retain(|tx| match tx.try_send(e.clone()) {
            Ok(()) => true,
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => false,
        });
    }

    pub fn set_panel(&self, p: PanelSettings) -> Result<PanelSettings, SettingsError> {
        let _o = lock(&self.order);
        let s = self.settings.update(|s| s.panel = p)?;
        self.publish(Event::Panel(s.panel.clone()));
        Ok(s.panel)
    }

    pub fn set_strip(&self, p: StripSettings) -> Result<StripSettings, SettingsError> {
        let _o = lock(&self.order);
        let s = self.settings.update(|s| s.strip = p)?;
        self.publish(Event::Strip(s.strip.clone()));
        Ok(s.strip)
    }

    pub fn set_power(&self, p: PowerSettings) -> Result<PowerSettings, SettingsError> {
        let _o = lock(&self.order);
        let s = self.settings.update(|s| s.power = p)?;
        self.publish(Event::PowerSettings(s.power.clone()));
        Ok(s.power)
    }

    pub fn set_fan(&self, index: usize, f: FanSettings) -> Result<FanSettings, SettingsError> {
        if index > 1 {
            return Err(SettingsError::Invalid(FieldError::new(
                "fan",
                "index must be 0 or 1",
            )));
        }
        let _o = lock(&self.order);
        let s = self.settings.update(|s| s.fans[index] = f)?;
        // A disconnected link is fine: settings are pushed again on reconnect.
        let _ = self.fans.set(s.fans.clone());
        self.refresh_fans();
        Ok(s.fans[index].clone())
    }

    /// Show `content` (panel forced on) for `for_`, without touching stored settings.
    pub fn set_panel_override(&self, content: Content, for_: Duration) {
        *lock(&self.over) = Some(Override {
            content,
            until: Instant::now() + for_,
        });
    }

    /// Drop the override at once (e.g. when the pairing code that set it ends).
    pub fn clear_panel_override(&self) {
        *lock(&self.over) = None;
    }

    fn refresh_fans(&self) {
        let mut l = lock(&self.live);
        let now = self.fans.status();
        if l.fans != now {
            l.fans = now.clone();
            self.publish(Event::Fans(now));
        }
    }

    fn poll(&self, last_epoch: &mut u64) {
        let epoch = self.fans.connected_epoch();
        if epoch != *last_epoch {
            *last_epoch = epoch;
            let _o = lock(&self.order);
            let _ = self.fans.set(self.settings.get().fans);
        }
        self.refresh_fans();
        let now = self.stats.read();
        let mut l = lock(&self.live);
        if stats_changed(&l.stats, &now) || l.stats_at.elapsed() >= STATS_REPUBLISH {
            l.stats = now.clone();
            l.stats_at = Instant::now();
            self.publish(Event::Stats(now));
        }
    }

    /// Spawn threads polling stats and fans every `period`; they stop on `shutdown()` or last drop.
    pub fn start_pollers(self: &Arc<Self>, period: Duration) {
        let weak: Weak<AppState> = Arc::downgrade(self);
        spawn(move || {
            let mut epoch = 0;
            loop {
                {
                    let Some(s) = weak.upgrade() else { return };
                    if s.stop.load(Relaxed) {
                        return;
                    }
                    s.poll(&mut epoch);
                }
                let end = Instant::now() + period;
                while Instant::now() < end {
                    match weak.upgrade() {
                        Some(s) if !s.stop.load(Relaxed) => {}
                        _ => return,
                    }
                    sleep(Duration::from_millis(10).min(period));
                }
            }
        });
    }

    pub fn shutdown(&self) {
        self.stop.store(true, Relaxed);
    }
}

impl EngineInputs for AppState {
    fn frame_inputs(&self) -> (PanelSettings, StripSettings, PowerSettings) {
        let s = self.settings.get();
        let mut panel = s.panel;
        let mut o = lock(&self.over);
        match o.as_ref() {
            Some(x) if Instant::now() < x.until => {
                panel.content = x.content.clone();
                panel.on = true;
            }
            Some(_) => *o = None,
            None => {}
        }
        (panel, s.strip, s.power)
    }

    fn publish_power(&self, p: PowerStatus) {
        let mut l = lock(&self.live);
        if power_changed(&l.power, &p) {
            l.power = p.clone();
            self.publish(Event::Power(p));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    fn put(root: &Path, rel: &str, s: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        // atomic replace so a concurrent poll never sees a truncated file
        let tmp = p.with_extension("tmp");
        fs::write(&tmp, s).unwrap();
        fs::rename(&tmp, p).unwrap();
    }

    fn mk(d: &Path) -> Arc<AppState> {
        let root = d.join("root");
        put(&root, "sys/class/thermal/thermal_zone0/temp", "50000\n");
        put(&root, "proc/uptime", "10.0 5.0\n");
        let data = d.join("data");
        fs::create_dir_all(&data).unwrap();
        AppState::new(
            SettingsStore::open(&data),
            FanClient::connect(&d.join("none.sock"), Duration::from_millis(20)),
            StatsReader::new(root, data),
        )
    }

    const T: Duration = Duration::from_millis(500);

    #[test]
    fn subscribe_gets_full_first() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        assert!(matches!(sub.recv_timeout(T), Some(Event::Full(f)) if f.fans.is_none()));
    }

    #[test]
    fn update_publishes_change() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let mut p = s.settings.get().panel;
        p.brightness = 40;
        s.set_panel(p.clone()).unwrap();
        assert_eq!(sub.recv_timeout(T), Some(Event::Panel(p)));
        let mut st = s.settings.get().strip;
        st.brightness = 30;
        s.set_strip(st.clone()).unwrap();
        assert_eq!(sub.recv_timeout(T), Some(Event::Strip(st)));
        let mut bad = s.settings.get().panel;
        bad.brightness = 0;
        assert!(s.set_panel(bad).is_err());
        assert!(sub.try_iter().next().is_none());
        assert!(s.set_fan(2, FanSettings::default()).is_err());
        s.set_fan(1, FanSettings::default()).unwrap();
    }

    #[test]
    fn unchanged_stats_not_republished() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        s.start_pollers(Duration::from_millis(20));
        let sub = s.subscribe();
        sub.recv_timeout(T);
        // uptime ticks and sub-0.5C jitter are ignored
        put(&d.path().join("root"), "proc/uptime", "99.0 5.0\n");
        put(
            &d.path().join("root"),
            "sys/class/thermal/thermal_zone0/temp",
            "50100\n",
        );
        sleep(Duration::from_millis(200));
        assert!(sub.try_iter().next().is_none());
        put(
            &d.path().join("root"),
            "sys/class/thermal/thermal_zone0/temp",
            "60000\n",
        );
        assert!(matches!(sub.recv_timeout(T), Some(Event::Stats(_))));
        s.shutdown();
    }

    #[test]
    fn slow_subscriber_dropped_others_fine() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let slow = s.subscribe();
        let fast = s.subscribe();
        let mut got = 0;
        for batch in 0..4 {
            for i in 0..50 {
                let mut p = s.settings.get().panel;
                p.brightness = 1 + ((batch * 50 + i) % 100) as u8;
                s.set_panel(p).unwrap();
            }
            got += fast.try_iter().count();
        }
        assert_eq!(got, 201);
        assert_eq!(slow.try_iter().count(), QUEUE);
        assert!(slow.rx.try_recv().is_err());
        assert_eq!(lock(&s.subs).len(), 1);
    }

    #[test]
    fn concurrent_setters_publish_in_order() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        let hs: Vec<_> = (0..8u8)
            .map(|t| {
                let s = s.clone();
                std::thread::spawn(move || {
                    for i in 0..6u8 {
                        let mut p = s.settings.get().panel;
                        p.brightness = 1 + t * 6 + i;
                        s.set_panel(p).unwrap();
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
        let last = sub.try_iter().last();
        assert_eq!(last, Some(Event::Panel(s.settings.get().panel)));
    }

    #[test]
    fn set_power_publishes_and_snapshot_has_it() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let mut p = s.settings.get().power;
        p.j1_budget_a = 6.0;
        s.set_power(p.clone()).unwrap();
        assert_eq!(sub.recv_timeout(T), Some(Event::PowerSettings(p.clone())));
        assert_eq!(s.snapshot().power_settings, p);
    }

    #[test]
    fn power_noise_not_published_and_override_expires() {
        let d = tempfile::tempdir().unwrap();
        let s = mk(d.path());
        let sub = s.subscribe();
        sub.recv_timeout(T);
        let mut p = zero_power();
        p.scale = 0.5;
        s.publish_power(p.clone());
        assert_eq!(sub.recv_timeout(T), Some(Event::Power(p.clone())));
        p.scale = 0.505;
        s.publish_power(p);
        assert!(sub.try_iter().next().is_none());

        let c = Content::Text {
            text: "hi".into(),
            color: crate::models::Rgb { r: 1, g: 2, b: 3 },
        };
        let mut off = s.settings.get().panel;
        off.on = false;
        s.set_panel(off).unwrap();
        sub.recv_timeout(T);
        s.set_panel_override(c.clone(), Duration::from_millis(100));
        let (pn, _, _) = s.frame_inputs();
        assert!(pn.on && pn.content == c);
        assert!(!s.snapshot().panel.on);
        sleep(Duration::from_millis(150));
        let (pn, _, _) = s.frame_inputs();
        assert!(!pn.on && pn.content != c);
    }
}
