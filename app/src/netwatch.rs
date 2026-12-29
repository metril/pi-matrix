//! Network changes, pushed by NetworkManager over D-Bus: nothing here asks on a timer.
//! `listen` turns bus signals into `Handle::changed`, `debounce` merges bursts into one read.

use std::collections::HashMap;
use std::future::Future;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::Instant;

pub const DEBOUNCE: Duration = Duration::from_millis(300);
/// A steady signal stream is still read this often.
pub const MAX_WAIT: Duration = Duration::from_secs(2);
const RETRY_FIRST: Duration = Duration::from_secs(1);
const RETRY_MAX: Duration = Duration::from_secs(60);
/// A D-Bus call (or all of one set-up step) not done by then drops the connection, which also
/// frees a full signal queue that could be holding back the reply.
const CALL_TIMEOUT: Duration = Duration::from_secs(5);

const NM: &str = "org.freedesktop.NetworkManager";
const NM_PATH: &str = "/org/freedesktop/NetworkManager";

/// "Something about the network changed", and whether changes are being heard at all.
pub struct Handle {
    tx: mpsc::UnboundedSender<()>,
    rx: Mutex<Option<mpsc::UnboundedReceiver<()>>>,
    live: AtomicBool,
    generation: AtomicU64,
    nm_absent: AtomicBool,
    strength: OnceLock<OnStrength>,
}

type OnStrength = Box<dyn Fn(u8) + Send + Sync>;

impl Handle {
    pub fn new() -> Arc<Handle> {
        let (tx, rx) = mpsc::unbounded_channel();
        Arc::new(Handle {
            tx,
            rx: Mutex::new(Some(rx)),
            live: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            nm_absent: AtomicBool::new(false),
            strength: OnceLock::new(),
        })
    }

    /// Ask for one read (merged with others close by).
    pub fn changed(&self) {
        self.bump();
        let _ = self.tx.send(());
    }

    /// True while the bus says there is no NetworkManager to ask.
    pub fn nm_absent(&self) -> bool {
        self.nm_absent.load(SeqCst)
    }

    /// Takes the active access point's new strength; only the first call counts.
    pub(crate) fn on_strength(&self, f: impl Fn(u8) + Send + Sync + 'static) {
        let _ = self.strength.set(Box::new(f));
    }

    /// Makes cached network facts stale without asking for a read.
    pub(crate) fn bump(&self) {
        self.generation.fetch_add(1, SeqCst);
    }

    /// What a cached network fact is valid for; `None` while changes are not heard, so
    /// nothing may be cached.
    pub fn generation(&self) -> Option<u64> {
        self.live.load(SeqCst).then(|| self.generation.load(SeqCst))
    }

    fn set_live(&self, on: bool) {
        self.live.store(on, SeqCst);
    }

    /// The receiving end; only the first caller gets it.
    pub(crate) fn take(&self) -> Option<mpsc::UnboundedReceiver<()>> {
        self.rx
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }
}

/// Runs `read` once at start, then once per burst of changes. A read that returns false is
/// repeated by itself, further apart each time up to a minute, until one succeeds.
pub async fn debounce<F, Fut>(
    mut rx: mpsc::UnboundedReceiver<()>,
    quiet: Duration,
    max_wait: Duration,
    mut read: F,
) where
    F: FnMut() -> Fut,
    Fut: Future<Output = bool>,
{
    let mut ok = read().await;
    let mut wait = RETRY_FIRST;
    loop {
        tokio::select! {
            changed = rx.recv() => {
                if changed.is_none() {
                    return;
                }
                let hard = Instant::now() + max_wait;
                loop {
                    let until = hard.min(Instant::now() + quiet);
                    match tokio::time::timeout_at(until, rx.recv()).await {
                        Ok(Some(())) if Instant::now() < hard => {}
                        _ => break,
                    }
                }
                while rx.try_recv().is_ok() {}
                wait = RETRY_FIRST;
            }
            () = tokio::time::sleep(wait), if !ok => wait = (wait * 2).min(RETRY_MAX),
        }
        ok = read().await;
    }
}

/// One bus signal, reduced to what decides whether it matters.
#[derive(Clone, Debug, PartialEq)]
pub enum Signal {
    /// `PropertiesChanged`: object, interface and the names of what changed. `ap` is the new
    /// `ActiveAccessPoint` and `strength` the new `Strength` when those are among them.
    Properties {
        path: String,
        interface: String,
        names: Vec<String>,
        ap: Option<String>,
        strength: Option<u8>,
    },
    /// A device's `StateChanged`.
    DeviceState,
    /// NetworkManager appeared on or left the bus.
    Owner { up: bool },
}

/// Active access point by wireless device path.
pub type ActiveAps = HashMap<String, String>;

/// What asking NetworkManager for its devices found.
#[derive(Debug, PartialEq)]
pub enum Devices {
    Found(ActiveAps),
    /// The bus has no NetworkManager.
    Absent,
    /// Any other error: it may well be there.
    Unknown,
}

pub trait Bus: Send + Sync {
    type Session: Session;
    /// Connects and subscribes; `None` without a bus.
    fn connect(&self) -> impl Future<Output = Option<Self::Session>> + Send;
}

pub trait Session: Send {
    /// `None` once the connection is lost.
    fn next(&mut self) -> impl Future<Output = Option<Signal>> + Send;
    fn active_aps(&mut self) -> impl Future<Output = Devices> + Send;
}

/// What a signal calls for.
#[derive(Debug, PartialEq)]
enum Effect {
    Nothing,
    Read,
    /// The active access point's strength; it is used as it is.
    Strength(u8),
}

/// Whether a signal can change what `network_status` or the own addresses say. Scans
/// (other access points, `LastScan`) and traffic counters do not.
fn effect(aps: &mut ActiveAps, s: &Signal) -> Effect {
    let read_if = |yes| if yes { Effect::Read } else { Effect::Nothing };
    let Signal::Properties {
        path,
        interface,
        names,
        ap,
        strength,
    } = s
    else {
        return Effect::Read;
    };
    if names.is_empty() || interface.ends_with(".Device.Statistics") {
        return Effect::Nothing;
    }
    if path.starts_with(&format!("{NM_PATH}/AccessPoint/")) {
        return match strength {
            Some(p) if aps.values().any(|a| a == path) => Effect::Strength(*p),
            _ => Effect::Nothing,
        };
    }
    if interface.ends_with(".Device.Wireless") {
        if let Some(a) = ap {
            aps.insert(path.clone(), a.clone());
            return Effect::Read;
        }
        return read_if(
            names
                .iter()
                .any(|n| !matches!(n.as_str(), "AccessPoints" | "LastScan" | "Bitrate")),
        );
    }
    Effect::Read
}

/// Follows the bus for good: resubscribes after a lost connection or a call that hangs,
/// rereads after a NetworkManager restart.
pub async fn listen<B: Bus>(bus: B, h: Arc<Handle>) {
    let mut delay = RETRY_FIRST;
    loop {
        if let Ok(Some(s)) = tokio::time::timeout(CALL_TIMEOUT, bus.connect()).await {
            if follow(s, &h).await {
                delay = RETRY_FIRST;
            }
            h.set_live(false);
            h.changed();
        }
        // A one-off wait before reconnecting, longer each time.
        tokio::time::sleep(delay).await;
        delay = (delay * 2).min(RETRY_MAX);
    }
}

/// Takes in what was found. Nothing is cached until NetworkManager is known to be heard.
fn found(h: &Handle, d: Devices) -> ActiveAps {
    h.nm_absent.store(d == Devices::Absent, SeqCst);
    h.set_live(matches!(d, Devices::Found(_)));
    match d {
        Devices::Found(aps) => aps,
        _ => ActiveAps::new(),
    }
}

/// One connection, until it is lost or a call hangs. True if it got as far as listening.
async fn follow<S: Session>(mut s: S, h: &Handle) -> bool {
    let Ok(d) = tokio::time::timeout(CALL_TIMEOUT, s.active_aps()).await else {
        return false;
    };
    let mut aps = found(h, d);
    h.changed();
    while let Some(sig) = s.next().await {
        if let Signal::Owner { up } = sig {
            let d = if up {
                let Ok(d) = tokio::time::timeout(CALL_TIMEOUT, s.active_aps()).await else {
                    break;
                };
                d
            } else {
                Devices::Absent
            };
            aps = found(h, d);
            // Its name is on the bus, whatever the query said.
            h.nm_absent.store(!up, SeqCst);
            h.set_live(up);
            h.changed();
            continue;
        }
        // Anything from NetworkManager shows that it is there.
        h.nm_absent.store(false, SeqCst);
        h.set_live(true);
        match effect(&mut aps, &sig) {
            Effect::Nothing => {}
            Effect::Read => h.changed(),
            Effect::Strength(p) => {
                if let Some(f) = h.strength.get() {
                    f(p);
                }
            }
        }
    }
    true
}

/// The system bus.
pub struct SystemBus;

pub struct SystemSession {
    conn: zbus::Connection,
    signals: futures_util::stream::Select<zbus::MessageStream, zbus::MessageStream>,
}

async fn subscribe(conn: zbus::Connection) -> zbus::Result<SystemSession> {
    use zbus::{message::Type, MatchRule, MessageStream};
    let ours = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender(NM)
        .path_namespace(NM_PATH)
        .build()?;
    let owner = MatchRule::builder()
        .msg_type(Type::Signal)
        .sender("org.freedesktop.DBus")
        .interface("org.freedesktop.DBus")
        .member("NameOwnerChanged")
        .add_arg(NM)
        .build()?;
    let ours = MessageStream::for_match_rule(ours, &conn, NonZeroUsize::new(512)).await?;
    let owner = MessageStream::for_match_rule(owner, &conn, NonZeroUsize::new(8)).await?;
    Ok(SystemSession {
        conn,
        signals: futures_util::stream::select(ours, owner),
    })
}

impl Bus for SystemBus {
    type Session = SystemSession;
    async fn connect(&self) -> Option<SystemSession> {
        subscribe(zbus::Connection::system().await.ok()?).await.ok()
    }
}

fn object_path(v: &zbus::Variant) -> Option<String> {
    match v {
        zbus::Variant::ObjectPath(p) => Some(p.to_string()),
        _ => None,
    }
}

type Changed = (String, HashMap<String, zbus::OwnedVariant>, Vec<String>);

fn decode(m: &zbus::Message) -> Option<Signal> {
    let h = m.header();
    let member = h.member()?.as_str();
    match member {
        "NameOwnerChanged" => {
            let (_, _, new): (String, String, String) = m.body().deserialize().ok()?;
            Some(Signal::Owner {
                up: !new.is_empty(),
            })
        }
        "StateChanged" if h.interface()?.as_str().ends_with(".Device") => Some(Signal::DeviceState),
        "PropertiesChanged" if h.interface()?.as_str() == "org.freedesktop.DBus.Properties" => {
            let (interface, changed, invalid): Changed = m.body().deserialize().ok()?;
            let ap = changed
                .get("ActiveAccessPoint")
                .and_then(|v| object_path(v));
            let strength = match changed.get("Strength").map(|v| &**v) {
                Some(zbus::Variant::U8(p)) => Some(*p),
                _ => None,
            };
            Some(Signal::Properties {
                strength,
                path: h.path()?.to_string(),
                interface,
                names: changed.into_keys().chain(invalid).collect(),
                ap,
            })
        }
        _ => None,
    }
}

impl SystemSession {
    async fn get(&self, path: &str, interface: &str, name: &str) -> Option<zbus::OwnedVariant> {
        let reply = self
            .conn
            .call_method(
                Some(NM),
                path,
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &(interface, name),
            )
            .await
            .ok()?;
        reply.body().deserialize().ok()
    }
}

/// The errors that say nobody owns NetworkManager's name.
fn absent(e: &zbus::Error) -> bool {
    use zbus::fdo::Error as Fdo;
    match e {
        zbus::Error::FDO(e) => matches!(**e, Fdo::ServiceUnknown(_) | Fdo::NameHasNoOwner(_)),
        zbus::Error::MethodError(name, ..) => matches!(
            name.as_str(),
            "org.freedesktop.DBus.Error.ServiceUnknown"
                | "org.freedesktop.DBus.Error.NameHasNoOwner"
        ),
        _ => false,
    }
}

impl Session for SystemSession {
    async fn next(&mut self) -> Option<Signal> {
        use futures_util::StreamExt;
        loop {
            // An error item means the connection is gone.
            let m = self.signals.next().await?.ok()?;
            if let Some(s) = decode(&m) {
                return Some(s);
            }
        }
    }

    async fn active_aps(&mut self) -> Devices {
        let reply = self
            .conn
            .call_method(Some(NM), NM_PATH, Some(NM), "GetDevices", &())
            .await;
        let reply = match reply {
            Ok(r) => r,
            Err(e) if absent(&e) => return Devices::Absent,
            Err(_) => return Devices::Unknown,
        };
        let Ok(devices) = reply.body().deserialize::<Vec<zbus::OwnedObjectPath>>() else {
            return Devices::Unknown;
        };
        let mut aps = ActiveAps::new();
        for d in devices {
            let wireless = format!("{NM}.Device.Wireless");
            // Fails for anything but Wi-Fi.
            if let Some(v) = self.get(d.as_str(), &wireless, "ActiveAccessPoint").await {
                if let Some(ap) = object_path(&v) {
                    aps.insert(d.to_string(), ap);
                }
            }
        }
        Devices::Found(aps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    const MS: Duration = Duration::from_millis(1);

    fn counter(h: &Handle) -> (Arc<AtomicUsize>, tokio::task::JoinHandle<()>) {
        let n = Arc::new(AtomicUsize::new(0));
        let c = n.clone();
        let t = tokio::spawn(debounce(h.take().unwrap(), DEBOUNCE, MAX_WAIT, move || {
            c.fetch_add(1, SeqCst);
            std::future::ready(true)
        }));
        (n, t)
    }

    #[tokio::test(start_paused = true)]
    async fn one_read_per_burst_and_none_when_idle() {
        let h = Handle::new();
        let (n, _t) = counter(&h);
        tokio::time::sleep(3600 * 1000 * MS).await;
        assert_eq!(n.load(SeqCst), 1, "only the read at start");
        for _ in 0..5 {
            h.changed();
            tokio::time::sleep(100 * MS).await;
        }
        tokio::time::sleep(1000 * MS).await;
        assert_eq!(n.load(SeqCst), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn a_steady_stream_cannot_starve_the_read() {
        let h = Handle::new();
        let (n, _t) = counter(&h);
        for _ in 0..100 {
            h.changed();
            tokio::time::sleep(100 * MS).await;
        }
        assert!((4..=7).contains(&n.load(SeqCst)), "{}", n.load(SeqCst));
    }

    fn strength(path: &str, pct: u8) -> Signal {
        let point = format!("{NM}.AccessPoint");
        match props(path, &point, &["Strength"], None) {
            Signal::Properties {
                path,
                interface,
                names,
                ap,
                ..
            } => Signal::Properties {
                path,
                interface,
                names,
                ap,
                strength: Some(pct),
            },
            s => s,
        }
    }

    fn props(path: &str, interface: &str, names: &[&str], ap: Option<&str>) -> Signal {
        Signal::Properties {
            strength: None,
            path: path.into(),
            interface: interface.into(),
            names: names.iter().map(|n| (*n).into()).collect(),
            ap: ap.map(Into::into),
        }
    }

    #[test]
    fn scans_and_other_access_points_are_ignored() {
        let ap = |n: u8| format!("{NM_PATH}/AccessPoint/{n}");
        let dev = format!("{NM_PATH}/Devices/2");
        let wifi = format!("{NM}.Device.Wireless");
        let point = format!("{NM}.AccessPoint");
        let mut aps = ActiveAps::from([(dev.clone(), ap(1))]);
        let mut ask = |s: Signal| effect(&mut aps, &s) != Effect::Nothing;
        {
            let mut aps = ActiveAps::from([(dev.clone(), ap(1))]);
            // The active access point's strength is used as it is: nothing is read.
            assert_eq!(
                effect(&mut aps, &strength(&ap(1), 40)),
                Effect::Strength(40)
            );
            assert_eq!(effect(&mut aps, &strength(&ap(2), 40)), Effect::Nothing);
        }
        assert!(!ask(props(&ap(1), &point, &["LastSeen"], None)));
        assert!(!ask(props(
            &dev,
            &wifi,
            &["AccessPoints", "LastScan"],
            None
        )));
        assert!(!ask(props(
            &dev,
            &format!("{NM}.Device.Statistics"),
            &["TxBytes"],
            None
        )));
        // Roaming: the new access point's strength counts from now on.
        assert!(ask(props(
            &dev,
            &wifi,
            &["ActiveAccessPoint"],
            Some(&ap(2))
        )));
        assert!(ask(strength(&ap(2), 50)));
        assert!(!ask(strength(&ap(1), 50)));
        assert!(ask(props(
            &format!("{NM_PATH}/IP4Config/3"),
            &format!("{NM}.IP4Config"),
            &["Addresses"],
            None
        )));
        assert!(ask(Signal::DeviceState));
    }

    #[tokio::test(start_paused = true)]
    async fn a_failed_read_is_retried_with_backoff_a_few_times() {
        // Reads at 0, 1, 3, 7, 15, 31, 63 s, then every 60 s until one succeeds.
        for (failures, reads) in [(2, 3), (10, 11), (1000, 65)] {
            let h = Handle::new();
            let n = Arc::new(AtomicUsize::new(0));
            let c = n.clone();
            tokio::spawn(debounce(h.take().unwrap(), DEBOUNCE, MAX_WAIT, move || {
                std::future::ready(c.fetch_add(1, SeqCst) >= failures)
            }));
            tokio::time::sleep(500 * MS).await;
            assert_eq!(n.load(SeqCst), 1, "not at once");
            tokio::time::sleep(3600 * 1000 * MS).await;
            assert_eq!(n.load(SeqCst), reads);
        }
    }

    /// Each connection plays one script, then drops.
    struct Fake(
        Mutex<Vec<mpsc::UnboundedReceiver<Signal>>>,
        Arc<AtomicUsize>,
    );
    struct FakeSession(mpsc::UnboundedReceiver<Signal>, Arc<AtomicUsize>);

    impl Bus for Fake {
        type Session = FakeSession;
        async fn connect(&self) -> Option<FakeSession> {
            let mut v = self.0.lock().unwrap();
            (!v.is_empty()).then(|| FakeSession(v.remove(0), self.1.clone()))
        }
    }

    impl Session for FakeSession {
        async fn next(&mut self) -> Option<Signal> {
            self.0.recv().await
        }
        async fn active_aps(&mut self) -> Devices {
            // The first call of a "hung" script never answers.
            if self.1.fetch_add(1, SeqCst) >= 100 && self.1.load(SeqCst) == 101 {
                std::future::pending::<()>().await;
            }
            // From 200 on, a script whose first call fails for no clear reason.
            if self.1.load(SeqCst) == 201 {
                return Devices::Unknown;
            }
            Devices::Found(ActiveAps::from([(
                "d".into(),
                format!("{NM_PATH}/AccessPoint/1"),
            )]))
        }
    }

    #[tokio::test(start_paused = true)]
    async fn an_unclear_error_does_not_count_as_nm_being_gone() {
        let (tx, rx) = mpsc::unbounded_channel();
        let h = Handle::new();
        let (n, _t) = counter(&h);
        tokio::spawn(listen(
            Fake(Mutex::new(vec![rx]), Arc::new(AtomicUsize::new(200))),
            h.clone(),
        ));
        tokio::time::sleep(500 * MS).await;
        assert_eq!((n.load(SeqCst), h.nm_absent()), (2, false));
        assert_eq!(h.generation(), None);
        tx.send(Signal::DeviceState).unwrap();
        tokio::time::sleep(500 * MS).await;
        assert!(h.generation().is_some(), "a signal shows it is there");
    }

    #[tokio::test(start_paused = true)]
    async fn a_call_that_hangs_reconnects() {
        let (_first, rx1) = mpsc::unbounded_channel();
        let (_second, rx2) = mpsc::unbounded_channel();
        let queries = Arc::new(AtomicUsize::new(100));
        let h = Handle::new();
        tokio::spawn(listen(
            Fake(Mutex::new(vec![rx1, rx2]), queries.clone()),
            h.clone(),
        ));
        tokio::time::sleep(CALL_TIMEOUT - 100 * MS).await;
        assert_eq!((queries.load(SeqCst), h.generation()), (101, None));
        tokio::time::sleep(RETRY_FIRST + 500 * MS).await;
        assert_eq!(queries.load(SeqCst), 102);
        assert!(h.generation().is_some());
    }

    #[tokio::test(start_paused = true)]
    async fn strength_is_handed_on_without_a_read_and_nm_absence_is_known() {
        let (tx, rx) = mpsc::unbounded_channel();
        let h = Handle::new();
        let got = Arc::new(Mutex::new(Vec::new()));
        let g = got.clone();
        h.on_strength(move |p| g.lock().unwrap().push(p));
        let (n, _t) = counter(&h);
        tokio::spawn(listen(
            Fake(Mutex::new(vec![rx]), Arc::default()),
            h.clone(),
        ));
        tokio::time::sleep(500 * MS).await;
        let before = (n.load(SeqCst), h.generation());
        tx.send(strength(&format!("{NM_PATH}/AccessPoint/1"), 55))
            .unwrap();
        tokio::time::sleep(5000 * MS).await;
        assert_eq!((n.load(SeqCst), h.generation()), before);
        assert_eq!(*got.lock().unwrap(), [55]);
        assert!(!h.nm_absent());
        tx.send(Signal::Owner { up: false }).unwrap();
        tokio::time::sleep(500 * MS).await;
        assert!(h.nm_absent());
        tx.send(Signal::Owner { up: true }).unwrap();
        tokio::time::sleep(500 * MS).await;
        assert!(!h.nm_absent());
    }

    #[tokio::test(start_paused = true)]
    async fn restart_and_reconnect_read_again() {
        let (first, rx1) = mpsc::unbounded_channel();
        let (second, rx2) = mpsc::unbounded_channel();
        let queries = Arc::new(AtomicUsize::new(0));
        let h = Handle::new();
        assert_eq!(h.generation(), None, "nothing is cached without a bus");
        let (n, _t) = counter(&h);
        tokio::spawn(listen(
            Fake(Mutex::new(vec![rx1, rx2]), queries.clone()),
            h.clone(),
        ));
        let settle = || tokio::time::sleep(500 * MS);
        settle().await;
        assert_eq!(n.load(SeqCst), 2, "read at start and once subscribed");
        assert!(h.generation().is_some());
        first.send(Signal::Owner { up: false }).unwrap();
        settle().await;
        assert_eq!((n.load(SeqCst), h.generation()), (3, None));
        first.send(Signal::Owner { up: true }).unwrap();
        settle().await;
        assert_eq!((n.load(SeqCst), queries.load(SeqCst)), (4, 2));
        assert!(h.generation().is_some());
        // The connection drops: a read, a backoff, a new subscription, another read.
        drop(first);
        tokio::time::sleep(2000 * MS).await;
        assert_eq!((n.load(SeqCst), queries.load(SeqCst)), (6, 3));
        let before = h.generation();
        second.send(Signal::DeviceState).unwrap();
        settle().await;
        assert_ne!(h.generation(), before);
        assert_eq!(n.load(SeqCst), 7);
    }

    async fn next(s: &mut SystemSession) -> Signal {
        tokio::time::timeout(Duration::from_secs(5), s.next())
            .await
            .expect("a signal")
            .unwrap()
    }

    /// The match rules and decoding against a real bus daemon (a private one).
    #[tokio::test]
    async fn hears_network_manager_on_a_real_bus() {
        use std::io::BufRead;
        use std::process::{Command, Stdio};
        struct Daemon(std::process::Child);
        impl Drop for Daemon {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let Ok(child) = Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address"])
            .stdout(Stdio::piped())
            .spawn()
        else {
            eprintln!("skipped: no dbus-daemon");
            return;
        };
        let mut daemon = Daemon(child);
        let mut address = String::new();
        std::io::BufReader::new(daemon.0.stdout.take().unwrap())
            .read_line(&mut address)
            .unwrap();
        let connect = || async {
            zbus::connection::Builder::address(address.trim())
                .build()
                .await
                .unwrap()
        };
        let mut session = subscribe(connect().await).await.unwrap();
        // Nobody owns the name yet: the one error that means NetworkManager is gone.
        assert_eq!(session.active_aps().await, Devices::Absent);
        let nm = connect().await;
        nm.request_name(NM).await.unwrap();
        let dev = format!("{NM_PATH}/Devices/2");
        nm.emit_signal(
            None::<&str>,
            dev.as_str(),
            "org.freedesktop.NetworkManager.Device",
            "StateChanged",
            &(100u32, 90u32, 0u32),
        )
        .await
        .unwrap();
        let wifi = "org.freedesktop.NetworkManager.Device.Wireless";
        let ap = format!("{NM_PATH}/AccessPoint/7");
        let changed = HashMap::from([(
            "ActiveAccessPoint",
            zbus::Variant::from(zbus::ObjectPath::try_from(ap.as_str()).unwrap()),
        )]);
        nm.emit_signal(
            None::<&str>,
            dev.as_str(),
            "org.freedesktop.DBus.Properties",
            "PropertiesChanged",
            &(wifi, changed, Vec::<String>::new()),
        )
        .await
        .unwrap();
        assert_eq!(next(&mut session).await, Signal::Owner { up: true });
        assert_eq!(next(&mut session).await, Signal::DeviceState);
        assert_eq!(
            next(&mut session).await,
            props(&dev, wifi, &["ActiveAccessPoint"], Some(&ap))
        );
    }
}
