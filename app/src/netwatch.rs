//! Network changes, pushed by NetworkManager over D-Bus: nothing here asks on a timer.
//! `listen` turns bus signals into `Handle::changed`, `debounce` merges bursts into one read.

use std::collections::HashMap;
use std::future::Future;
use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::Instant;

pub const DEBOUNCE: Duration = Duration::from_millis(300);
/// A steady signal stream is still read this often.
pub const MAX_WAIT: Duration = Duration::from_secs(2);
const RETRY_FIRST: Duration = Duration::from_secs(1);
const RETRY_MAX: Duration = Duration::from_secs(60);

const NM: &str = "org.freedesktop.NetworkManager";
const NM_PATH: &str = "/org/freedesktop/NetworkManager";

/// "Something about the network changed", and whether changes are being heard at all.
pub struct Handle {
    tx: mpsc::UnboundedSender<()>,
    rx: Mutex<Option<mpsc::UnboundedReceiver<()>>>,
    live: AtomicBool,
    generation: AtomicU64,
}

impl Handle {
    pub fn new() -> Arc<Handle> {
        let (tx, rx) = mpsc::unbounded_channel();
        Arc::new(Handle {
            tx,
            rx: Mutex::new(Some(rx)),
            live: AtomicBool::new(false),
            generation: AtomicU64::new(0),
        })
    }

    /// Ask for one read (merged with others close by).
    pub fn changed(&self) {
        self.bump();
        let _ = self.tx.send(());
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

/// Runs `read` once at start, then once per burst of changes.
pub async fn debounce<F, Fut>(
    mut rx: mpsc::UnboundedReceiver<()>,
    quiet: Duration,
    max_wait: Duration,
    mut read: F,
) where
    F: FnMut() -> Fut,
    Fut: Future<Output = ()>,
{
    read().await;
    while rx.recv().await.is_some() {
        let hard = Instant::now() + max_wait;
        loop {
            let until = hard.min(Instant::now() + quiet);
            match tokio::time::timeout_at(until, rx.recv()).await {
                Ok(Some(())) if Instant::now() < hard => {}
                _ => break,
            }
        }
        while rx.try_recv().is_ok() {}
        read().await;
    }
}

/// One bus signal, reduced to what decides whether it matters.
#[derive(Clone, Debug, PartialEq)]
pub enum Signal {
    /// `PropertiesChanged`: object, interface and the names of what changed. `ap` is the new
    /// `ActiveAccessPoint` when that is among them.
    Properties {
        path: String,
        interface: String,
        names: Vec<String>,
        ap: Option<String>,
    },
    /// A device's `StateChanged`.
    DeviceState,
    /// NetworkManager appeared on or left the bus.
    Owner { up: bool },
}

/// Active access point by wireless device path.
pub type ActiveAps = HashMap<String, String>;

pub trait Bus: Send + Sync {
    type Session: Session;
    /// Connects and subscribes; `None` without a bus.
    fn connect(&self) -> impl Future<Output = Option<Self::Session>> + Send;
}

pub trait Session: Send {
    /// `None` once the connection is lost.
    fn next(&mut self) -> impl Future<Output = Option<Signal>> + Send;
    /// `None` when NetworkManager does not answer.
    fn active_aps(&mut self) -> impl Future<Output = Option<ActiveAps>> + Send;
}

/// Whether a signal can change what `network_status` or the own addresses say. Scans
/// (other access points, `LastScan`) and traffic counters do not.
fn relevant(aps: &mut ActiveAps, s: &Signal) -> bool {
    let Signal::Properties {
        path,
        interface,
        names,
        ap,
    } = s
    else {
        return true;
    };
    if names.is_empty() || interface.ends_with(".Device.Statistics") {
        return false;
    }
    if path.starts_with(&format!("{NM_PATH}/AccessPoint/")) {
        return aps.values().any(|a| a == path) && names.iter().any(|n| n == "Strength");
    }
    if interface.ends_with(".Device.Wireless") {
        if let Some(a) = ap {
            aps.insert(path.clone(), a.clone());
            return true;
        }
        return names
            .iter()
            .any(|n| !matches!(n.as_str(), "AccessPoints" | "LastScan" | "Bitrate"));
    }
    true
}

/// Follows the bus for good: resubscribes after a lost connection, rereads after a
/// NetworkManager restart.
pub async fn listen<B: Bus>(bus: B, h: Arc<Handle>) {
    let mut delay = RETRY_FIRST;
    loop {
        if let Some(mut s) = bus.connect().await {
            delay = RETRY_FIRST;
            let found = s.active_aps().await;
            h.set_live(found.is_some());
            let mut aps = found.unwrap_or_default();
            h.changed();
            while let Some(sig) = s.next().await {
                if let Signal::Owner { up } = sig {
                    let found = if up { s.active_aps().await } else { None };
                    h.set_live(up);
                    aps = found.unwrap_or_default();
                    h.changed();
                } else if relevant(&mut aps, &sig) {
                    h.changed();
                }
            }
            h.set_live(false);
            h.changed();
        }
        // A one-off wait before reconnecting, longer each time.
        tokio::time::sleep(delay).await;
        delay = (delay * 2).min(RETRY_MAX);
    }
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
            Some(Signal::Properties {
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

    async fn active_aps(&mut self) -> Option<ActiveAps> {
        let reply = self
            .conn
            .call_method(Some(NM), NM_PATH, Some(NM), "GetDevices", &())
            .await
            .ok()?;
        let devices: Vec<zbus::OwnedObjectPath> = reply.body().deserialize().ok()?;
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
        Some(aps)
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
            std::future::ready(())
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

    fn props(path: &str, interface: &str, names: &[&str], ap: Option<&str>) -> Signal {
        Signal::Properties {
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
        let mut ask = |s: Signal| relevant(&mut aps, &s);
        assert!(ask(props(&ap(1), &point, &["Strength"], None)));
        assert!(!ask(props(&ap(2), &point, &["Strength"], None)));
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
        assert!(ask(props(&ap(2), &point, &["Strength"], None)));
        assert!(!ask(props(&ap(1), &point, &["Strength"], None)));
        assert!(ask(props(
            &format!("{NM_PATH}/IP4Config/3"),
            &format!("{NM}.IP4Config"),
            &["Addresses"],
            None
        )));
        assert!(ask(Signal::DeviceState));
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
        async fn active_aps(&mut self) -> Option<ActiveAps> {
            self.1.fetch_add(1, SeqCst);
            Some(ActiveAps::new())
        }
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
