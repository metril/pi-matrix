//! PTP client policy. ptp4l (linuxptp, software timestamps) always starts in monitor mode
//! (`free_running 1`) while chrony keeps disciplining the clock. Only after a grandmaster has
//! been stable does chrony step back (`-x`) and ptp4l take over (`free_running 0`); losing the
//! master reverses the order. The state machine is a pure function of injected time; the
//! driver runs its actions through `SystemOps`.

use crate::models::{LwPtp, LwPtpTransport};
use crate::system::SystemOps;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use utoipa::ToSchema;

/// Grandmaster must be present and in SLAVE/UNCALIBRATED this long before the handover.
pub const ACQUIRE: Duration = Duration::from_secs(20);
/// Not locked to a master for this long while handed over: fall back to NTP.
pub const LOSS: Duration = Duration::from_secs(60);
/// Handed over but not SLAVE within 1 ms after this long: fall back.
pub const LOCKING_TIMEOUT: Duration = Duration::from_secs(60);
/// Minimum wait after a fallback before trying again; doubles per fallback up to `HOLD_MAX`.
pub const HOLD_MIN: Duration = Duration::from_secs(300);
pub const HOLD_MAX: Duration = Duration::from_secs(3600);
/// A PTP spell at least this long resets the backoff.
pub const STABLE_RESET: Duration = Duration::from_secs(600);
/// |offset| under this counts as locked.
pub const LOCK_OFFSET_NS: i64 = 1_000_000;
const PMC_EVERY: Duration = Duration::from_secs(5);
const PMC_DEADLINE: Duration = Duration::from_secs(2);

pub const UNIT: &str = "pi-matrix-ptp.service";

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum PtpState {
    #[default]
    Off,
    /// Needs linuxptp (newer OS image).
    Unavailable,
    /// Wired only.
    Wifi,
    /// Monitoring; no grandmaster seen.
    NoMaster,
    /// Monitoring; grandmaster seen, waiting for it to prove stable.
    Acquiring,
    /// Handed over; waiting for the servo to lock.
    Locking,
    /// PTP disciplines the clock.
    Ptp,
    /// Lost the master; NTP is back, waiting before retrying.
    Fallback,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Eq, Debug, Default)]
pub struct PtpStatus {
    pub enabled: bool,
    pub available: bool,
    pub state: PtpState,
    /// ptp4l port state, lowercase (`slave`, `listening`, ...).
    pub port_state: Option<String>,
    /// Offset from the grandmaster, nanoseconds.
    pub offset_ns: Option<i64>,
    pub gm_identity: Option<String>,
    /// Wired interface actually used (resolved from the setting), if any.
    pub interface: Option<String>,
}

pub type PtpShared = Arc<Mutex<PtpStatus>>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PortState {
    Initializing,
    Faulty,
    Disabled,
    Listening,
    PreMaster,
    Master,
    Passive,
    Uncalibrated,
    Slave,
    Other,
}

impl PortState {
    fn parse(s: &str) -> Self {
        match s {
            "INITIALIZING" => Self::Initializing,
            "FAULTY" => Self::Faulty,
            "DISABLED" => Self::Disabled,
            "LISTENING" => Self::Listening,
            "PRE_MASTER" => Self::PreMaster,
            "MASTER" | "GRAND_MASTER" => Self::Master,
            "PASSIVE" => Self::Passive,
            "UNCALIBRATED" => Self::Uncalibrated,
            "SLAVE" => Self::Slave,
            _ => Self::Other,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Initializing => "initializing",
            Self::Faulty => "faulty",
            Self::Disabled => "disabled",
            Self::Listening => "listening",
            Self::PreMaster => "pre_master",
            Self::Master => "master",
            Self::Passive => "passive",
            Self::Uncalibrated => "uncalibrated",
            Self::Slave => "slave",
            Self::Other => "other",
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct PmcView {
    pub port_state: Option<PortState>,
    pub gm_present: bool,
    pub master_offset_ns: Option<i64>,
    pub gm_identity: Option<String>,
}

impl PmcView {
    fn following(&self) -> bool {
        self.gm_present
            && matches!(
                self.port_state,
                Some(PortState::Slave | PortState::Uncalibrated)
            )
    }

    fn locked(&self) -> bool {
        self.gm_present
            && self.port_state == Some(PortState::Slave)
            && self
                .master_offset_ns
                .is_some_and(|o| o.abs() < LOCK_OFFSET_NS)
    }
}

/// `pmc GET PORT_DATA_SET` + `GET TIME_STATUS_NP` output; `None` when neither answered.
pub fn parse_pmc(out: &str) -> Option<PmcView> {
    let mut v = PmcView::default();
    let mut seen = false;
    for l in out.lines() {
        let mut it = l.split_whitespace();
        let (Some(k), Some(val)) = (it.next(), it.next()) else {
            continue;
        };
        match k {
            "portState" => {
                v.port_state = Some(PortState::parse(val));
                seen = true;
            }
            "gmPresent" => {
                v.gm_present = val == "true";
                seen = true;
            }
            "master_offset" => v.master_offset_ns = val.parse::<f64>().ok().map(|f| f as i64),
            "gmIdentity" => v.gm_identity = Some(val.chars().take(40).collect()),
            _ => {}
        }
    }
    seen.then_some(v)
}

/// ptp4l configuration file. The transport and `-S`/`-s` go on the command line (unit).
pub fn render_conf(c: &LwPtp, free_running: bool) -> String {
    format!(
        "# managed by pi-matrix\n[global]\ndomainNumber {}\nfree_running {}\nstep_threshold 1.0\n\
         first_step_threshold 0.001\nsummary_interval 6\nuds_address {}\ntx_timestamp_timeout 10\n\
         logging_level 6\n",
        c.domain,
        u8::from(free_running),
        SOCK,
    )
}

const SOCK: &str = "/run/pi-matrix/ptp4l.sock";

fn transport_flag(t: LwPtpTransport) -> &'static str {
    match t {
        LwPtpTransport::Udpv4 => "-4",
        LwPtpTransport::L2 => "-2",
    }
}

fn render_env(c: &LwPtp) -> String {
    format!(
        "PIM_PTP_IFACE={}\nPIM_PTP_TRANSPORT={}\n",
        c.interface,
        transport_flag(c.transport)
    )
}

fn chrony_env(no_discipline: bool) -> &'static str {
    if no_discipline {
        "PIM_CHRONY_ARGS=-x\n"
    } else {
        "PIM_CHRONY_ARGS=\n"
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Write ptp4l.conf (with this `free_running`) and ptp.env.
    WriteConf(bool),
    RestartPtp,
    StopPtp,
    /// chrony restarted without `-x`.
    ChronyNormal,
    /// chrony restarted with `-x`: it keeps its sources but leaves the clock alone.
    ChronyNoDiscipline,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Obs {
    pub cfg: LwPtp,
    pub available: bool,
    pub wired: bool,
    pub wifi: bool,
    /// Latest pmc answer; `None` when it failed or was not asked.
    pub view: Option<PmcView>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    /// Before the first step (reconciles chrony.env left by a previous run).
    Boot,
    Off,
    Acquiring,
    Locking,
    Ptp,
    Fallback,
}

pub struct Supervisor {
    phase: Phase,
    since: Option<Instant>,
    good_since: Option<Instant>,
    bad_since: Option<Instant>,
    hold_until: Option<Instant>,
    backoff: Duration,
    chrony_x: bool,
    cfg: Option<LwPtp>,
    status: PtpStatus,
}

impl Supervisor {
    /// `chrony_x`: chrony.env on disk says `-x` (the app restarted mid-handover).
    pub fn new(chrony_x: bool) -> Self {
        Self {
            phase: Phase::Boot,
            since: None,
            good_since: None,
            bad_since: None,
            hold_until: None,
            backoff: HOLD_MIN,
            chrony_x,
            cfg: None,
            status: PtpStatus::default(),
        }
    }

    pub fn status(&self) -> &PtpStatus {
        &self.status
    }

    pub fn chrony_x(&self) -> bool {
        self.chrony_x
    }

    /// ptp4l should be polled.
    pub fn running(&self) -> bool {
        !matches!(self.phase, Phase::Boot | Phase::Off)
    }

    fn go_off(&mut self, now: Instant, available: bool, out: &mut Vec<Action>) {
        if matches!(self.phase, Phase::Locking | Phase::Ptp) {
            // The link went away mid-handover: hold like a fallback so a flap cannot re-handover at once.
            if self.phase == Phase::Ptp
                && self
                    .since
                    .is_some_and(|s| now.duration_since(s) >= STABLE_RESET)
            {
                self.backoff = HOLD_MIN;
            }
            self.hold_until = Some(now + self.backoff);
            self.backoff = (self.backoff * 2).min(HOLD_MAX);
        }
        if available {
            out.push(Action::StopPtp);
        }
        if self.chrony_x {
            out.push(Action::ChronyNormal);
            self.chrony_x = false;
        }
        self.phase = Phase::Off;
        self.good_since = None;
        self.bad_since = None;
    }

    fn fall_back(&mut self, now: Instant, out: &mut Vec<Action>) {
        if self.phase == Phase::Ptp
            && self
                .since
                .is_some_and(|s| now.duration_since(s) >= STABLE_RESET)
        {
            self.backoff = HOLD_MIN;
        }
        self.hold_until = Some(now + self.backoff);
        self.backoff = (self.backoff * 2).min(HOLD_MAX);
        out.extend([
            Action::WriteConf(true),
            Action::RestartPtp,
            Action::ChronyNormal,
        ]);
        self.chrony_x = false;
        self.phase = Phase::Fallback;
        self.since = Some(now);
        self.good_since = None;
        self.bad_since = None;
    }

    /// An action of a handover batch failed: undo it (ptp4l back to monitor, chrony normal).
    pub fn action_failed(&mut self, now: Instant) -> Vec<Action> {
        let mut out = vec![];
        if self.chrony_x || matches!(self.phase, Phase::Locking | Phase::Ptp) {
            self.fall_back(now, &mut out);
        }
        out
    }

    pub fn step(&mut self, now: Instant, o: &Obs) -> Vec<Action> {
        let mut out = vec![];
        let want = o.cfg.enabled && o.available && o.wired;
        if self.phase == Phase::Boot {
            if !self.chrony_x {
                self.phase = Phase::Off;
            } else if want {
                self.cfg = Some(o.cfg.clone());
                self.fall_back(now, &mut out);
                self.finish(o);
                return out;
            } else {
                self.go_off(now, o.available, &mut out);
            }
        }
        let changed = self.cfg.as_ref().is_some_and(|c| {
            c.interface != o.cfg.interface
                || c.domain != o.cfg.domain
                || c.transport != o.cfg.transport
        });
        if self.phase != Phase::Off && (!want || changed) {
            self.go_off(now, o.available, &mut out);
        }
        if !o.cfg.enabled || changed {
            // Explicit user action: forget the hold.
            self.hold_until = None;
            self.backoff = HOLD_MIN;
        }
        self.cfg = Some(o.cfg.clone());
        if want && self.phase == Phase::Off {
            out.extend([Action::WriteConf(true), Action::RestartPtp]);
            self.phase = Phase::Acquiring;
            self.since = Some(now);
            self.good_since = None;
        }
        let following = o.view.as_ref().is_some_and(PmcView::following);
        match self.phase {
            Phase::Acquiring | Phase::Fallback => {
                if following {
                    self.good_since.get_or_insert(now);
                } else {
                    self.good_since = None;
                }
                if self.hold_until.is_some_and(|h| now >= h) {
                    self.hold_until = None;
                    self.phase = Phase::Acquiring;
                }
                if self.hold_until.is_none()
                    && self
                        .good_since
                        .is_some_and(|g| now.duration_since(g) >= ACQUIRE)
                {
                    out.extend([
                        Action::ChronyNoDiscipline,
                        Action::WriteConf(false),
                        Action::RestartPtp,
                    ]);
                    self.chrony_x = true;
                    self.phase = Phase::Locking;
                    self.since = Some(now);
                    self.good_since = None;
                }
            }
            Phase::Locking => {
                if o.view.as_ref().is_some_and(PmcView::locked) {
                    self.phase = Phase::Ptp;
                    self.since = Some(now);
                    self.bad_since = None;
                } else if self
                    .since
                    .is_some_and(|s| now.duration_since(s) >= LOCKING_TIMEOUT)
                {
                    self.fall_back(now, &mut out);
                }
            }
            Phase::Ptp => {
                let ok = o
                    .view
                    .as_ref()
                    .is_some_and(|v| v.gm_present && v.port_state == Some(PortState::Slave));
                if ok {
                    self.bad_since = None;
                } else {
                    let b = *self.bad_since.get_or_insert(now);
                    if now.duration_since(b) >= LOSS {
                        self.fall_back(now, &mut out);
                    }
                }
            }
            Phase::Boot | Phase::Off => {}
        }
        self.finish(o);
        out
    }

    fn finish(&mut self, o: &Obs) {
        let v = o.view.as_ref();
        let state = match self.phase {
            Phase::Boot | Phase::Off => {
                if !o.available {
                    PtpState::Unavailable
                } else if o.cfg.enabled && o.wifi {
                    PtpState::Wifi
                } else {
                    PtpState::Off
                }
            }
            Phase::Acquiring if !v.is_some_and(|v| v.gm_present) => PtpState::NoMaster,
            Phase::Acquiring => PtpState::Acquiring,
            Phase::Locking => PtpState::Locking,
            Phase::Ptp => PtpState::Ptp,
            Phase::Fallback => PtpState::Fallback,
        };
        let live = self.running();
        self.status = PtpStatus {
            enabled: o.cfg.enabled,
            available: o.available,
            state,
            port_state: v
                .filter(|_| live)
                .and_then(|v| v.port_state)
                .map(|p| p.name().into()),
            offset_ns: v.filter(|_| live).and_then(|v| v.master_offset_ns),
            gm_identity: v
                .filter(|v| live && v.gm_present)
                .and_then(|v| v.gm_identity.clone()),
            interface: None,
        };
    }
}

/// File system locations (overridable for tests).
#[derive(Clone, Debug)]
pub struct PtpPaths {
    pub run_dir: PathBuf,
    pub ptp4l: PathBuf,
    pub pmc: PathBuf,
    pub unit: PathBuf,
    pub sys_net: PathBuf,
}

impl Default for PtpPaths {
    fn default() -> Self {
        Self {
            run_dir: "/run/pi-matrix".into(),
            ptp4l: "/usr/sbin/ptp4l".into(),
            pmc: "/usr/sbin/pmc".into(),
            unit: "/usr/lib/systemd/system/pi-matrix-ptp.service".into(),
            sys_net: "/sys/class/net".into(),
        }
    }
}

impl PtpPaths {
    fn available(&self) -> bool {
        self.ptp4l.is_file() && self.pmc.is_file() && self.unit.is_file()
    }

    /// Interface to use: the configured one when present, else the first wired
    /// physical port (carrier preferred, then name order).
    pub fn resolve_iface(&self, configured: &str) -> Option<String> {
        if configured != "auto" && self.sys_net.join(configured).exists() {
            return Some(configured.to_string());
        }
        let mut c: Vec<(bool, String)> = std::fs::read_dir(&self.sys_net)
            .ok()?
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().to_string_lossy().into_owned();
                let d = e.path();
                (n != "lo"
                    && d.join("device").exists()
                    && !d.join("wireless").exists()
                    && !d.join("phy80211").exists())
                .then(|| {
                    let up =
                        std::fs::read_to_string(d.join("carrier")).is_ok_and(|c| c.trim() == "1");
                    (!up, n)
                })
            })
            .collect();
        c.sort();
        c.into_iter().next().map(|(_, n)| n)
    }

    /// (wired and up, wireless)
    fn link(&self, iface: &str) -> (bool, bool) {
        let carrier = |d: &std::path::Path| {
            std::fs::read_to_string(d.join("carrier")).is_ok_and(|c| c.trim() == "1")
        };
        let is_wifi =
            |d: &std::path::Path| d.join("wireless").exists() || d.join("phy80211").exists();
        let d = self.sys_net.join(iface);
        let wifi = is_wifi(&d);
        let up = carrier(&d);
        if up && !wifi {
            return (true, false);
        }
        // The configured port has no carrier: report wifi when some wireless interface is up.
        let other_wifi = std::fs::read_dir(&self.sys_net).is_ok_and(|rd| {
            rd.flatten()
                .map(|e| e.path())
                .any(|p| p.join("wireless").exists() && carrier(&p))
        });
        (false, wifi || other_wifi)
    }
}

pub struct Driver {
    sup: Supervisor,
    ops: Arc<dyn SystemOps>,
    paths: PtpPaths,
    shared: PtpShared,
    view: Option<PmcView>,
    last_pmc: Option<Instant>,
    chrony_retry: bool,
}

impl Driver {
    pub fn new(ops: Arc<dyn SystemOps>, paths: PtpPaths, shared: PtpShared) -> Self {
        let x = std::fs::read_to_string(paths.run_dir.join("chrony.env"))
            .is_ok_and(|s| s.contains("-x"));
        Self {
            sup: Supervisor::new(x),
            ops,
            paths,
            shared,
            view: None,
            last_pmc: None,
            chrony_retry: false,
        }
    }

    pub fn supervisor(&self) -> &Supervisor {
        &self.sup
    }

    fn write(&self, name: &str, content: &str) -> Result<(), String> {
        let f = |e: std::io::Error| format!("{name}: {e}");
        std::fs::create_dir_all(&self.paths.run_dir).map_err(f)?;
        std::fs::write(self.paths.run_dir.join(name), content).map_err(f)
    }

    fn run_action(&self, a: Action, cfg: &LwPtp) -> Result<(), String> {
        match a {
            Action::WriteConf(fr) => {
                self.write("ptp4l.conf", &render_conf(cfg, fr))?;
                self.write("ptp.env", &render_env(cfg))
            }
            Action::RestartPtp => self.ops.run(&["systemctl", "restart", UNIT]),
            Action::StopPtp => self.ops.run(&["systemctl", "stop", UNIT]),
            Action::ChronyNormal | Action::ChronyNoDiscipline => {
                self.write("chrony.env", chrony_env(a == Action::ChronyNoDiscipline))?;
                self.ops.run(&["systemctl", "restart", "chrony"])
            }
        }
    }

    /// Runs `actions` in order. In a handover batch the first failure aborts it and the
    /// recovery (monitor mode, chrony normal) runs best effort.
    fn exec(&mut self, now: Instant, cfg: &LwPtp, actions: Vec<Action>) {
        let handover = actions.contains(&Action::ChronyNoDiscipline);
        for a in actions {
            let Err(e) = self.run_action(a, cfg) else {
                continue;
            };
            eprintln!("ptp: {a:?}: {e}");
            if handover {
                for r in self.sup.action_failed(now) {
                    if let Err(e) = self.run_action(r, cfg) {
                        eprintln!("ptp: recovery {r:?}: {e}");
                        self.chrony_retry |= r == Action::ChronyNormal;
                    }
                }
                return;
            }
            self.chrony_retry |= a == Action::ChronyNormal;
        }
    }

    pub fn tick(&mut self, now: Instant, cfg: &LwPtp) {
        let iface = self.paths.resolve_iface(&cfg.interface);
        let eff = LwPtp {
            interface: iface.clone().unwrap_or_else(|| cfg.interface.clone()),
            ..cfg.clone()
        };
        let cfg = &eff;
        let available = self.paths.available();
        let (wired, wifi) = self.paths.link(&cfg.interface);
        if self.sup.running() && available {
            if self.last_pmc.is_none_or(|t| now >= t + PMC_EVERY) {
                self.last_pmc = Some(now);
                let d = cfg.domain.to_string();
                self.view = self
                    .ops
                    .output_deadline(
                        &[
                            &self.paths.pmc.to_string_lossy(),
                            "-u",
                            "-b",
                            "0",
                            "-d",
                            &d,
                            "-s",
                            SOCK,
                            "GET PORT_DATA_SET",
                            "GET TIME_STATUS_NP",
                        ],
                        PMC_DEADLINE,
                    )
                    .ok()
                    .and_then(|o| parse_pmc(&o));
            }
        } else {
            self.view = None;
            self.last_pmc = None;
        }
        if self.chrony_retry && !self.sup.chrony_x() {
            self.chrony_retry = self.run_action(Action::ChronyNormal, cfg).is_err();
        }
        let obs = Obs {
            cfg: cfg.clone(),
            available,
            wired,
            wifi,
            view: self.view.clone(),
        };
        let actions = self.sup.step(now, &obs);
        if !actions.is_empty() {
            self.exec(now, cfg, actions);
        }
        let mut st = self.sup.status().clone();
        st.interface = iface;
        *self.shared.lock().unwrap_or_else(PoisonError::into_inner) = st;
    }
}

/// Background: follow the PTP settings once a second.
pub fn spawn(state: &Arc<crate::state::AppState>, ops: Arc<dyn SystemOps>) {
    let weak = Arc::downgrade(state);
    let mut d = Driver::new(ops, PtpPaths::default(), state.ptp_shared());
    let _ = std::thread::Builder::new()
        .name("lw-ptp".into())
        .spawn(move || loop {
            let Some(s) = weak.upgrade() else { break };
            let cfg = s.settings.get().living_window.time.ptp;
            drop(s);
            d.tick(Instant::now(), &cfg);
            std::thread::sleep(Duration::from_secs(1));
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::system::FakeOps;

    const S: Duration = Duration::from_secs(1);

    fn sec(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    fn cfg() -> LwPtp {
        LwPtp {
            enabled: true,
            ..LwPtp::default()
        }
    }

    fn view(gm: bool, ps: PortState, off: i64) -> Option<PmcView> {
        Some(PmcView {
            port_state: Some(ps),
            gm_present: gm,
            master_offset_ns: Some(off),
            gm_identity: gm.then(|| "001122.fffe.334455".into()),
        })
    }

    fn obs(v: Option<PmcView>) -> Obs {
        Obs {
            cfg: cfg(),
            available: true,
            wired: true,
            wifi: false,
            view: v,
        }
    }

    /// Replays actions against a model of ptp4l and chrony.
    #[derive(Default)]
    struct Sim {
        chrony_x: bool,
        ptp_running: bool,
        free_running: bool,
    }

    impl Sim {
        fn apply(&mut self, batch: &[Action]) {
            let was_running = self.ptp_running;
            for a in batch {
                match a {
                    Action::WriteConf(f) => self.free_running = *f,
                    Action::RestartPtp => self.ptp_running = true,
                    Action::StopPtp => self.ptp_running = false,
                    Action::ChronyNormal => self.chrony_x = false,
                    Action::ChronyNoDiscipline => self.chrony_x = true,
                }
            }
            // The safety invariant, at the end of every batch.
            if self.chrony_x {
                assert!(
                    self.ptp_running && !self.free_running,
                    "chrony -x without a disciplining ptp4l after {batch:?}"
                );
            }
            // Never two disciplines: ptp4l disciplining means chrony is on -x.
            if self.ptp_running && !self.free_running {
                assert!(self.chrony_x, "both discipline after {batch:?}");
            }
            // Within a batch, chrony only resumes after ptp4l stopped disciplining.
            if let Some(i) = batch
                .iter()
                .position(|a| *a == Action::ChronyNormal)
                .filter(|_| was_running)
            {
                let before = &batch[..i];
                assert!(
                    before.contains(&Action::StopPtp)
                        || before
                            .windows(2)
                            .any(|w| w == [Action::WriteConf(true), Action::RestartPtp]),
                    "chrony normal before ptp4l released the clock: {batch:?}"
                );
            }
        }
    }

    struct Rig {
        s: Supervisor,
        sim: Sim,
        t0: Instant,
        t: Duration,
    }

    impl Rig {
        fn new() -> Self {
            Self {
                s: Supervisor::new(false),
                sim: Sim::default(),
                t0: Instant::now(),
                t: Duration::ZERO,
            }
        }
        fn at(&mut self, secs: u64, o: &Obs) -> Vec<Action> {
            self.t = sec(secs);
            let a = self.s.step(self.t0 + self.t, o);
            self.sim.apply(&a);
            a
        }
        fn state(&self) -> PtpState {
            self.s.status().state
        }
        /// Drive from off to Ptp; returns the time (s) it reached Ptp.
        fn reach_ptp(&mut self) -> u64 {
            let good = obs(view(true, PortState::Slave, 500));
            assert_eq!(
                self.at(0, &good),
                vec![Action::WriteConf(true), Action::RestartPtp]
            );
            for t in 1..20 {
                assert!(self.at(t, &good).is_empty());
            }
            self.at(20, &good);
            assert_eq!(self.state(), PtpState::Locking);
            self.at(25, &good);
            assert_eq!(self.state(), PtpState::Ptp);
            25
        }
    }

    #[test]
    fn disabled_and_unavailable_do_nothing() {
        let mut r = Rig::new();
        let mut o = obs(None);
        o.cfg.enabled = false;
        assert!(r.at(0, &o).is_empty());
        assert_eq!(r.state(), PtpState::Off);
        o.cfg.enabled = true;
        o.available = false;
        assert!(r.at(1, &o).is_empty());
        assert_eq!(r.state(), PtpState::Unavailable);
        assert!(!r.s.status().available);
    }

    #[test]
    fn wifi_and_unplugged_stay_off() {
        let mut r = Rig::new();
        let mut o = obs(None);
        o.wired = false;
        o.wifi = true;
        assert!(r.at(0, &o).is_empty());
        assert_eq!(r.state(), PtpState::Wifi);
        o.wifi = false;
        r.at(1, &o);
        assert_eq!(r.state(), PtpState::Off);
    }

    #[test]
    fn no_master_keeps_chrony_in_control() {
        let mut r = Rig::new();
        let none = obs(view(false, PortState::Listening, 0));
        r.at(0, &none);
        assert_eq!(r.state(), PtpState::NoMaster);
        for t in 1..=300 {
            assert!(r.at(t, &none).is_empty());
        }
        assert!(!r.sim.chrony_x && r.sim.free_running && r.sim.ptp_running);
    }

    #[test]
    fn twenty_second_gate_resets_on_flap() {
        let mut r = Rig::new();
        let good = obs(view(true, PortState::Uncalibrated, 5000));
        let bad = obs(view(false, PortState::Listening, 0));
        r.at(0, &good);
        assert_eq!(r.state(), PtpState::Acquiring);
        r.at(19, &good);
        r.at(20, &bad); // flap right before the gate
        assert_eq!(r.state(), PtpState::NoMaster);
        r.at(21, &good);
        assert!(r.at(40, &good).is_empty());
        let a = r.at(41, &good);
        assert_eq!(
            a,
            vec![
                Action::ChronyNoDiscipline,
                Action::WriteConf(false),
                Action::RestartPtp
            ]
        );
        assert_eq!(r.state(), PtpState::Locking);
    }

    #[test]
    fn locking_reach_ptp_then_status() {
        let mut r = Rig::new();
        r.reach_ptp();
        let st = r.s.status();
        assert_eq!(st.port_state.as_deref(), Some("slave"));
        assert_eq!(st.offset_ns, Some(500));
        assert_eq!(st.gm_identity.as_deref(), Some("001122.fffe.334455"));
    }

    #[test]
    fn locking_timeout_falls_back_in_order() {
        let mut r = Rig::new();
        let up = obs(view(true, PortState::Uncalibrated, 5_000_000));
        r.at(0, &up);
        r.at(20, &up);
        assert_eq!(r.state(), PtpState::Locking);
        assert!(r.at(79, &up).is_empty());
        let a = r.at(80, &up);
        assert_eq!(
            a,
            vec![
                Action::WriteConf(true),
                Action::RestartPtp,
                Action::ChronyNormal
            ]
        );
        assert_eq!(r.state(), PtpState::Fallback);
        assert!(!r.sim.chrony_x);
    }

    #[test]
    fn loss_for_60s_falls_back_and_holds() {
        let mut r = Rig::new();
        let end = r.reach_ptp();
        let good = obs(view(true, PortState::Slave, 100));
        let lost = obs(view(false, PortState::Listening, 0));
        // short blip does not matter
        r.at(end + 10, &lost);
        r.at(end + 50, &lost);
        r.at(end + 51, &good);
        assert_eq!(r.state(), PtpState::Ptp);
        let t = end + 100;
        r.at(t, &lost);
        assert!(r.at(t + 59, &lost).is_empty());
        assert_eq!(
            r.at(t + 60, &lost),
            vec![
                Action::WriteConf(true),
                Action::RestartPtp,
                Action::ChronyNormal
            ]
        );
        let f1 = t + 60;
        // master back at once: the 20 s gate passes but the 300 s hold does not
        r.at(f1 + 1, &good);
        for dt in [30, 120, 299] {
            assert!(r.at(f1 + dt, &good).is_empty(), "dt {dt}");
            assert_eq!(r.state(), PtpState::Fallback);
        }
        assert_eq!(r.at(f1 + 300, &good)[0], Action::ChronyNoDiscipline);
    }

    fn unplugged(o: &Obs) -> Obs {
        Obs {
            wired: false,
            ..o.clone()
        }
    }

    #[test]
    fn link_flap_holds_and_doubles() {
        let mut r = Rig::new();
        let end = r.reach_ptp();
        let good = obs(view(true, PortState::Slave, 100));
        let down = unplugged(&good);
        // flap 1: hold 300 s from the drop
        let t = end + 10;
        r.at(t, &down);
        assert_eq!(r.state(), PtpState::Off);
        r.at(t + 1, &good);
        for dt in [2, 100, 299] {
            assert!(
                r.at(t + dt, &good)
                    .iter()
                    .all(|a| *a != Action::ChronyNoDiscipline),
                "dt {dt}"
            );
        }
        assert_ne!(r.state(), PtpState::Locking);
        assert_eq!(r.at(t + 300, &good)[0], Action::ChronyNoDiscipline);
        r.at(t + 305, &good);
        assert_eq!(r.state(), PtpState::Ptp);
        // flap 2: hold doubles to 600 s
        let t2 = t + 310;
        r.at(t2, &down);
        r.at(t2 + 1, &good);
        for dt in [20, 300, 599] {
            assert!(
                r.at(t2 + dt, &good)
                    .iter()
                    .all(|a| *a != Action::ChronyNoDiscipline),
                "dt {dt}"
            );
        }
        assert_eq!(r.at(t2 + 600, &good)[0], Action::ChronyNoDiscipline);
    }

    #[test]
    fn user_disable_enable_clears_hold() {
        let mut r = Rig::new();
        let end = r.reach_ptp();
        let good = obs(view(true, PortState::Slave, 100));
        let t = end + 10;
        r.at(t, &unplugged(&good));
        let mut off = good.clone();
        off.cfg.enabled = false;
        r.at(t + 1, &off);
        r.at(t + 2, &good);
        r.at(t + 3, &good);
        assert_eq!(r.at(t + 22, &good)[0], Action::ChronyNoDiscipline);
        assert_eq!(r.s.backoff, HOLD_MIN);
    }

    #[test]
    fn fallback_hold_survives_link_flap() {
        let mut r = Rig::new();
        let end = r.reach_ptp();
        let good = obs(view(true, PortState::Slave, 100));
        let lost = obs(view(false, PortState::Listening, 0));
        r.at(end + 1, &lost);
        r.at(end + 61, &lost); // fallback, hold until end+361
        r.at(end + 70, &unplugged(&good));
        r.at(end + 80, &good);
        assert!(r
            .at(end + 200, &good)
            .iter()
            .all(|a| *a != Action::ChronyNoDiscipline));
        assert_eq!(r.at(end + 361, &good)[0], Action::ChronyNoDiscipline);
    }

    #[test]
    fn backoff_doubles_and_caps_at_one_hour() {
        let mut r = Rig::new();
        // Never locks (9 ms offset): handover, locking timeout, hold, repeat.
        let up = obs(view(true, PortState::Uncalibrated, 9_000_000));
        let (mut hs, mut fs) = (vec![], vec![]);
        for t in (0..40_000u64).step_by(5) {
            for a in r.at(t, &up) {
                match a {
                    Action::ChronyNoDiscipline => hs.push(t),
                    Action::ChronyNormal => fs.push(t),
                    _ => {}
                }
            }
        }
        let holds: Vec<u64> = (0..6).map(|i| hs[i + 1] - fs[i]).collect();
        assert_eq!(holds, [300, 600, 1200, 2400, 3600, 3600]);
    }

    #[test]
    fn long_ptp_spell_resets_backoff() {
        let mut r = Rig::new();
        r.s.backoff = HOLD_MAX;
        let end = r.reach_ptp();
        let lost = obs(None);
        let good = obs(view(true, PortState::Slave, 10));
        for t in (end..end + 700).step_by(10) {
            r.at(t, &good);
        }
        let t = end + 700;
        r.at(t, &lost);
        let a = r.at(t + 60, &lost);
        assert!(a.contains(&Action::ChronyNormal));
        r.at(t + 61, &good);
        assert!(r.at(t + 60 + 299, &good).is_empty());
        assert_eq!(r.at(t + 60 + 300, &good)[0], Action::ChronyNoDiscipline);
    }

    #[test]
    fn pmc_failure_while_handed_over_counts_as_loss() {
        let mut r = Rig::new();
        let end = r.reach_ptp();
        let dead = obs(None);
        r.at(end + 1, &dead);
        let a = r.at(end + 61, &dead);
        assert_eq!(a.last(), Some(&Action::ChronyNormal));
    }

    #[test]
    fn disable_unplug_wifi_release_clock_in_order() {
        for kind in 0..3 {
            let mut r = Rig::new();
            let end = r.reach_ptp();
            let mut o = obs(view(true, PortState::Slave, 1));
            match kind {
                0 => o.cfg.enabled = false,
                1 => o.wired = false,
                _ => {
                    o.wired = false;
                    o.wifi = true;
                }
            }
            let a = r.at(end + 1, &o);
            assert_eq!(a, vec![Action::StopPtp, Action::ChronyNormal], "{kind}");
            assert!(!r.sim.ptp_running && !r.sim.chrony_x);
            assert!(r.s.status().port_state.is_none());
        }
    }

    #[test]
    fn disable_while_monitoring_only_stops_ptp4l() {
        let mut r = Rig::new();
        r.at(0, &obs(None));
        let mut o = obs(None);
        o.cfg.enabled = false;
        assert_eq!(r.at(1, &o), vec![Action::StopPtp]);
    }

    #[test]
    fn config_change_restarts_through_off() {
        let mut r = Rig::new();
        let end = r.reach_ptp();
        let mut o = obs(view(true, PortState::Slave, 1));
        o.cfg.domain = 4;
        let a = r.at(end + 1, &o);
        assert_eq!(
            a,
            vec![
                Action::StopPtp,
                Action::ChronyNormal,
                Action::WriteConf(true),
                Action::RestartPtp
            ]
        );
        assert_eq!(r.state(), PtpState::Acquiring);
    }

    #[test]
    fn restart_reconciles_chrony_x() {
        // enabled and wired: ptp4l to monitor, chrony normal, then the usual gate and hold.
        let mut r = Rig::new();
        r.s = Supervisor::new(true);
        r.sim.chrony_x = true;
        r.sim.ptp_running = true;
        let good = obs(view(true, PortState::Slave, 1));
        assert_eq!(
            r.at(0, &good),
            vec![
                Action::WriteConf(true),
                Action::RestartPtp,
                Action::ChronyNormal
            ]
        );
        assert_eq!(r.state(), PtpState::Fallback);
        // disabled meanwhile: stop and release
        let mut r = Rig::new();
        r.s = Supervisor::new(true);
        r.sim.chrony_x = true;
        r.sim.ptp_running = true;
        let mut off = obs(None);
        off.cfg.enabled = false;
        assert_eq!(r.at(0, &off), vec![Action::StopPtp, Action::ChronyNormal]);
        // OS without linuxptp: no ptp calls at all
        let mut r = Rig::new();
        r.s = Supervisor::new(true);
        let mut un = obs(None);
        un.available = false;
        assert_eq!(r.at(0, &un), vec![Action::ChronyNormal]);
        assert_eq!(r.state(), PtpState::Unavailable);
        // clean start: nothing to reconcile
        let mut r = Rig::new();
        assert!(r.at(0, &off).is_empty());
    }

    #[test]
    fn action_failure_recovers() {
        let mut r = Rig::new();
        let good = obs(view(true, PortState::Slave, 1));
        r.at(0, &good);
        let a = r.at(20, &good);
        assert_eq!(a[0], Action::ChronyNoDiscipline);
        let t = r.t0 + sec(20);
        let rec = r.s.action_failed(t);
        assert_eq!(
            rec,
            vec![
                Action::WriteConf(true),
                Action::RestartPtp,
                Action::ChronyNormal
            ]
        );
        assert!(!r.s.chrony_x());
        assert!(r.s.action_failed(t).is_empty());
    }

    #[test]
    fn invariant_over_random_walk() {
        // Churn of master presence, offsets, link and enable; the Sim asserts the invariant
        // after every batch.
        let mut r = Rig::new();
        let mut seed = 12345u64;
        let mut next = move || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as u32
        };
        let mut handovers = 0;
        for t in (0..100_000u64).step_by(5) {
            let n = next();
            let mut o = obs(match n % 7 {
                0 => None,
                1 => view(false, PortState::Listening, 0),
                2 => view(true, PortState::Uncalibrated, 2_000_000),
                _ => view(true, PortState::Slave, i64::from(n % 3000)),
            });
            // slow-changing link and enable state
            o.wired = (t / 5000) % 5 != 3;
            o.cfg.enabled = (t / 7000) % 6 != 4;
            // stretches of a clean master so handovers actually happen
            if (t / 3000) % 2 == 0 {
                o.view = view(true, PortState::Slave, 100);
            }
            handovers += r.at(t, &o).contains(&Action::ChronyNoDiscipline) as u32;
        }
        assert!(handovers > 0);
    }

    #[test]
    fn parse_pmc_fixtures() {
        let slave = "sending: GET PORT_DATA_SET\n\tb8d8d8.fffe.001122-1 seq 0 RESPONSE MANAGEMENT PORT_DATA_SET\n\t\tportIdentity            b8d8d8.fffe.001122-1\n\t\tportState               SLAVE\n\t\tlogMinDelayReqInterval  0\nsending: GET TIME_STATUS_NP\n\t\tmaster_offset           -23\n\t\tingress_time            1700000000000\n\t\tgmPresent               true\n\t\tgmIdentity              001122.fffe.334455\n";
        let v = parse_pmc(slave).unwrap();
        assert_eq!(v.port_state, Some(PortState::Slave));
        assert!(v.gm_present && v.following() && v.locked());
        assert_eq!(v.master_offset_ns, Some(-23));
        assert_eq!(v.gm_identity.as_deref(), Some("001122.fffe.334455"));
        let listening = "\t\tportState               LISTENING\n\t\tmaster_offset           0\n\t\tgmPresent               false\n\t\tgmIdentity              b8d8d8.fffe.001122\n";
        let v = parse_pmc(listening).unwrap();
        assert_eq!(v.port_state, Some(PortState::Listening));
        assert!(!v.gm_present && !v.following());
        let big = "portState UNCALIBRATED\nmaster_offset 2500000\ngmPresent true\n";
        let v = parse_pmc(big).unwrap();
        assert!(v.following() && !v.locked());
        assert_eq!(parse_pmc(""), None);
        assert_eq!(parse_pmc("garbage\n\u{0}\u{1} x y z\nportStateX\n"), None);
        assert_eq!(
            parse_pmc("portState BOGUS\n").unwrap().port_state,
            Some(PortState::Other)
        );
    }

    #[test]
    fn render_conf_golden() {
        let c = LwPtp {
            enabled: true,
            domain: 24,
            ..LwPtp::default()
        };
        let want = "# managed by pi-matrix\n[global]\ndomainNumber 24\nfree_running 1\nstep_threshold 1.0\nfirst_step_threshold 0.001\nsummary_interval 6\nuds_address /run/pi-matrix/ptp4l.sock\ntx_timestamp_timeout 10\nlogging_level 6\n";
        assert_eq!(render_conf(&c, true), want);
        assert_eq!(
            render_conf(&c, false),
            want.replace("free_running 1", "free_running 0")
        );
        assert_eq!(render_env(&c), "PIM_PTP_IFACE=auto\nPIM_PTP_TRANSPORT=-4\n");
        let l2 = LwPtp {
            transport: LwPtpTransport::L2,
            ..c
        };
        assert!(render_env(&l2).ends_with("-2\n"));
    }

    fn rig_paths(avail: bool, carrier: &str, wifi: bool) -> (tempfile::TempDir, PtpPaths) {
        let d = tempfile::tempdir().unwrap();
        let p = PtpPaths {
            run_dir: d.path().join("run"),
            ptp4l: d.path().join("ptp4l"),
            pmc: d.path().join("pmc"),
            unit: d.path().join("unit"),
            sys_net: d.path().join("net"),
        };
        if avail {
            for f in [&p.ptp4l, &p.pmc, &p.unit] {
                std::fs::write(f, "").unwrap();
            }
        }
        std::fs::create_dir_all(p.sys_net.join("eth0/device")).unwrap();
        std::fs::write(p.sys_net.join("eth0/carrier"), carrier).unwrap();
        if wifi {
            std::fs::create_dir(p.sys_net.join("eth0/wireless")).unwrap();
        }
        (d, p)
    }

    fn calls(o: &FakeOps) -> Vec<String> {
        o.calls
            .lock()
            .unwrap()
            .iter()
            .map(|c| c.join(" "))
            .collect()
    }

    #[test]
    fn driver_unavailable_makes_no_calls() {
        let (_d, p) = rig_paths(false, "1\n", false);
        let ops = Arc::new(FakeOps::default());
        let sh = PtpShared::default();
        let mut d = Driver::new(ops.clone(), p, sh.clone());
        d.tick(Instant::now(), &cfg());
        assert!(calls(&ops).is_empty());
        assert_eq!(sh.lock().unwrap().state, PtpState::Unavailable);
    }

    #[test]
    fn driver_argv_sequence_and_files() {
        let (_d, p) = rig_paths(true, "1\n", false);
        let run = p.run_dir.clone();
        let pmc = p.pmc.to_string_lossy().to_string();
        let ops = Arc::new(FakeOps::default());
        let sh = PtpShared::default();
        let mut d = Driver::new(ops.clone(), p, sh.clone());
        let t0 = Instant::now();
        d.tick(t0, &cfg());
        assert_eq!(calls(&ops), vec!["systemctl restart pi-matrix-ptp.service"]);
        let conf = std::fs::read_to_string(run.join("ptp4l.conf")).unwrap();
        assert!(conf.contains("free_running 1"));
        assert_eq!(
            std::fs::read_to_string(run.join("ptp.env")).unwrap(),
            "PIM_PTP_IFACE=eth0\nPIM_PTP_TRANSPORT=-4\n"
        );
        // pmc answers with a good master
        ops.outputs.lock().unwrap().push((
            pmc.clone(),
            Ok("portState SLAVE\nmaster_offset 40\ngmPresent true\ngmIdentity aa.bb\n".into()),
        ));
        ops.calls.lock().unwrap().clear();
        d.tick(t0 + S, &cfg());
        assert!(calls(&ops)[0].starts_with(&format!("{pmc} -u -b 0 -d 0 -s ")));
        assert_eq!(sh.lock().unwrap().state, PtpState::Acquiring);
        ops.calls.lock().unwrap().clear();
        d.tick(t0 + sec(21), &cfg());
        d.tick(t0 + sec(22), &cfg()); // pmc cached for 5 s
        let c = calls(&ops);
        assert!(c[0].starts_with(&pmc), "{c:?}");
        assert_eq!(
            &c[1..],
            [
                "systemctl restart chrony",
                "systemctl restart pi-matrix-ptp.service"
            ]
        );
        assert_eq!(
            std::fs::read_to_string(run.join("chrony.env")).unwrap(),
            "PIM_CHRONY_ARGS=-x\n"
        );
        assert!(std::fs::read_to_string(run.join("ptp4l.conf"))
            .unwrap()
            .contains("free_running 0"));
        assert!(d.supervisor().chrony_x());
        // a new driver after an app restart sees -x and reconciles first
        let (ops2, sh2) = (Arc::new(FakeOps::default()), PtpShared::default());
        let mut d2 = Driver::new(ops2.clone(), d.paths.clone(), sh2.clone());
        d2.tick(t0 + sec(30), &cfg());
        assert_eq!(
            calls(&ops2),
            vec![
                "systemctl restart pi-matrix-ptp.service",
                "systemctl restart chrony"
            ]
        );
        assert_eq!(
            std::fs::read_to_string(run.join("chrony.env")).unwrap(),
            "PIM_CHRONY_ARGS=\n"
        );
        assert_eq!(sh2.lock().unwrap().state, PtpState::Fallback);
    }

    #[test]
    fn driver_handover_failure_recovers() {
        let (_d, p) = rig_paths(true, "1\n", false);
        let pmc = p.pmc.to_string_lossy().to_string();
        let ops = Arc::new(FakeOps::default());
        ops.outputs.lock().unwrap().push((
            pmc,
            Ok("portState SLAVE\nmaster_offset 40\ngmPresent true\n".into()),
        ));
        let mut d = Driver::new(ops.clone(), p.clone(), PtpShared::default());
        let t0 = Instant::now();
        d.tick(t0, &cfg());
        d.tick(t0 + S, &cfg());
        ops.outputs
            .lock()
            .unwrap()
            .push(("systemctl".into(), Err("boom".into())));
        d.tick(t0 + sec(21), &cfg());
        assert!(!d.supervisor().chrony_x());
        assert_eq!(
            std::fs::read_to_string(p.run_dir.join("chrony.env")).unwrap(),
            "PIM_CHRONY_ARGS=\n"
        );
        assert!(d.chrony_retry);
    }

    #[test]
    fn wifi_reported_when_wired_down_and_wlan_up() {
        let (_d, p) = rig_paths(true, "0\n", false);
        let w = p.sys_net.join("wlan0");
        std::fs::create_dir_all(w.join("wireless")).unwrap();
        std::fs::write(w.join("carrier"), "0\n").unwrap();
        assert_eq!(p.link("eth0"), (false, false));
        std::fs::write(w.join("carrier"), "1\n").unwrap();
        assert_eq!(p.link("eth0"), (false, true));
        std::fs::write(p.sys_net.join("eth0/carrier"), "1\n").unwrap();
        assert_eq!(p.link("eth0"), (true, false));
    }

    #[test]
    fn link_detection() {
        let (_d, p) = rig_paths(true, "1\n", false);
        assert_eq!(p.link("eth0"), (true, false));
        assert_eq!(p.link("nope"), (false, false));
        let (_d, p) = rig_paths(true, "0\n", false);
        assert_eq!(p.link("eth0"), (false, false));
        let (_d, p) = rig_paths(true, "1\n", true);
        assert_eq!(p.link("eth0"), (false, true));
    }

    #[test]
    fn settings_defaults_and_validation() {
        use crate::models::{LwTime, Validate};
        // settings saved before PTP existed still load, PTP off
        let t: LwTime = serde_json::from_str(r#"{"primary":["a.example"]}"#).unwrap();
        assert_eq!(t.ptp, LwPtp::default());
        assert!(!t.ptp.enabled && t.ptp.interface == "auto" && t.ptp.domain == 0);
        assert_eq!(t.ptp.transport, LwPtpTransport::Udpv4);
        let t: LwTime =
            serde_json::from_str(r#"{"ptp":{"enabled":true,"transport":"l2","domain":7}}"#)
                .unwrap();
        assert!(t.ptp.enabled && t.ptp.domain == 7 && t.ptp.interface == "auto");
        assert_eq!(t.ptp.transport, LwPtpTransport::L2);
        assert!(t.validate().is_ok());
        for (iface, dom, ok) in [
            ("eth0", 127, true),
            ("eth0", 128, false),
            ("", 0, false),
            ("eth0; rm", 0, false),
            ("ETH0", 0, false),
            ("abcdefghijklmnop", 0, false),
            ("enp1s0", 0, true),
        ] {
            let p = LwPtp {
                interface: iface.into(),
                domain: dom,
                ..LwPtp::default()
            };
            assert_eq!(p.validate().is_ok(), ok, "{iface} {dom}");
        }
        let st: crate::lw::TimeStatus = serde_json::from_str(r#"{"synced":true,"source":"ptp","state":"ok","server":null,"server_role":null,"offset_ms":null,"last_update_s":null}"#).unwrap();
        assert_eq!(st.ptp.state, PtpState::Off);
    }

    fn mk_net(names: &[(&str, &[&str], &str)]) -> (tempfile::TempDir, PtpPaths) {
        let d = tempfile::tempdir().unwrap();
        let p = PtpPaths {
            sys_net: d.path().join("net"),
            ..PtpPaths::default()
        };
        for (n, ents, carrier) in names {
            let i = p.sys_net.join(n);
            std::fs::create_dir_all(&i).unwrap();
            for e in *ents {
                std::fs::create_dir(i.join(e)).unwrap();
            }
            std::fs::write(i.join("carrier"), carrier).unwrap();
        }
        (d, p)
    }

    #[test]
    fn resolve_iface_cases() {
        let r = |p: &PtpPaths, c: &str| p.resolve_iface(c);
        let (_d, p) = mk_net(&[("lo", &[], "1"), ("end0", &["device"], "1")]);
        assert_eq!(r(&p, "eth0").as_deref(), Some("end0"));
        assert_eq!(r(&p, "auto").as_deref(), Some("end0"));
        let (_d, p) = mk_net(&[("eth0", &["device"], "0"), ("end0", &["device"], "1")]);
        assert_eq!(r(&p, "eth0").as_deref(), Some("eth0"));
        assert_eq!(r(&p, "auto").as_deref(), Some("end0"));
        let (_d, p) = mk_net(&[
            ("wlan0", &["device", "wireless"], "1"),
            ("end0", &["device"], "0"),
        ]);
        assert_eq!(r(&p, "auto").as_deref(), Some("end0"));
        let (_d, p) = mk_net(&[("docker0", &[], "1"), ("veth1", &[], "1"), ("lo", &[], "1")]);
        assert_eq!(r(&p, "auto"), None);
        assert_eq!(r(&p, "eth0"), None);
    }
}
