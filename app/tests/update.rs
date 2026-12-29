mod common;
use common::*;
use pi_matrix::helper::Req;
use pi_matrix::state::Event;
use pi_matrix::system::{FakeOps, SystemOps};
use pi_matrix::update::night_of;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

/// OS 0.8.0 and app 99.0.0 are newer than the test OS (0.7.2) and this crate.
const HDR: &str = r#"[{"tag_name":"v99.0.0","draft":false,"prerelease":false,
   "assets":[{"name":"pi-matrix-rpi4-os-0.8.0.raucb","state":"uploaded"},{"name":"pi-matrix-app-aarch64.tar.gz"}]},
  {"tag_name":"v0.1.0","draft":false,"prerelease":false}]"#;

fn rauc(bad: bool) -> String {
    let b = if bad { "bad" } else { "good" };
    format!(
        r#"{{"booted":"A","slots":[{{"rootfs.0":{{"state":"booted","bootname":"A","boot_status":"good","slot_status":{{"bundle":{{"version":"v0.7.2"}}}}}}}},{{"rootfs.1":{{"state":"inactive","bootname":"B","boot_status":"{b}","slot_status":{{"bundle":{{"version":"v0.8.0"}}}}}}}}]}}"#
    )
}

/// A local time on the night of 2027-01-15 (or so): `hour:10`.
fn clock(hour: i64) -> i64 {
    night_of(1_800_000_000).next + (hour - 3) * 3600 + 600
}

/// Frozen, synchronised clock at `hour:10`.
fn at(hour: i64) -> UpdaterOpts {
    clock_opts(
        &Arc::new(AtomicI64::new(clock(hour))),
        &Arc::new(AtomicBool::new(true)),
    )
}

fn clock_opts(now: &Arc<AtomicI64>, synced: &Arc<AtomicBool>) -> UpdaterOpts {
    let (now, synced) = (now.clone(), synced.clone());
    UpdaterOpts {
        now: Arc::new(move || now.load(SeqCst)),
        synced: Some(Arc::new(move || synced.load(SeqCst))),
        ..UpdaterOpts::default()
    }
}

/// Waits for the updater thread to sleep again after `n` sleeps.
fn parked(s: &Srv, n: u64) -> (u64, Option<i64>) {
    s.updater
        .wait_parked(n, Duration::from_secs(10))
        .expect("updater asleep")
}

const PUB: &str = "-----BEGIN PUBLIC KEY-----\nMCowBQYDK2VwAyEAAHkktVH2P5RfgbUfsO1Su3FM7jNougSsbvtrg1lBumI=\n-----END PUBLIC KEY-----\n";

async fn srv(release: bool, latest: &str, bad: bool, hour: i64) -> Srv {
    srv_os(release, latest, bad, hour, "0.7.2").await
}

async fn srv_os(release: bool, latest: &str, bad: bool, hour: i64, installed: &str) -> Srv {
    let latest = latest.to_string();
    let installed = format!("VERSION_ID=\"v{installed}\"\n");
    start_full(
        |f| f,
        move |ops, os| {
            if release {
                std::fs::write(&os.os_release, &installed).unwrap();
                std::fs::write(&os.app_pub, PUB).unwrap();
            }
            let mut o = ops.outputs.lock().unwrap();
            o.push(("curl".into(), Ok(latest)));
            o.push(("rauc".into(), Ok(rauc(bad))));
        },
        at(hour),
    )
    .await
}

async fn get(s: &Srv, t: &str) -> Value {
    s.http
        .get(s.url("/system/update"))
        .bearer_auth(t)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

/// Check for releases (nothing is fetched by itself by day) and return the status.
async fn until_latest(s: &Srv, t: &str) -> Value {
    let v: Value = check(s, t).await.json().await.unwrap();
    assert!(!v["os"]["latest"].is_null(), "{v}");
    v
}

fn installs(s: &Srv) -> usize {
    s.ops
        .calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c[0] == "pi-matrix-update")
        .count()
}

async fn post(s: &Srv, t: &str, body: Option<Value>) -> reqwest::Response {
    let r = s.http.post(s.url("/system/update")).bearer_auth(t);
    match body {
        Some(b) => r.json(&b),
        None => r,
    }
    .send()
    .await
    .unwrap()
}

#[tokio::test]
async fn get_reports_versions() {
    let s = srv(true, HDR, false, 12).await;
    let t = s.token().await;
    let v = until_latest(&s, &t).await;
    assert_eq!(v["os"]["installed"], "0.7.2");
    assert_eq!(v["os"]["latest"], "0.8.0");
    assert_eq!(v["os"]["state"], "idle");
    assert_eq!(v["auto"], true);
    assert!(v["os"]["failed"].is_null());
}

#[tokio::test]
async fn put_auto_persists_and_publishes() {
    let s = srv(true, HDR, false, 12).await;
    let t = s.token().await;
    let sub = s.state.subscribe();
    let r = s
        .http
        .put(s.url("/system/update"))
        .bearer_auth(&t)
        .json(&json!({"auto": false}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.json::<Value>().await.unwrap()["auto"], false);
    let mut seen = false;
    while let Some(e) = sub.recv_timeout(Duration::from_millis(500)) {
        if matches!(e, Event::Update(u) if !u.auto) {
            seen = true;
            break;
        }
    }
    s.state.flush();
    assert!(seen);
    let reopened = pi_matrix::settings::SettingsStore::open(&s._dir.path().join("data"));
    assert!(!reopened.get().update.auto);
}

#[tokio::test]
async fn post_nothing_newer_is_409() {
    let s = srv(true, "HTTP/2 404\r\n", false, 12).await;
    let t = s.token().await;
    let r = s
        .http
        .post(s.url("/system/update"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 409);
    assert_eq!(installs(&s), 0);
}

#[tokio::test]
async fn post_newer_installs() {
    let s = srv(true, HDR, false, 12).await;
    let t = s.token().await;
    let r = s
        .http
        .post(s.url("/system/update"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 202);
    for _ in 0..100 {
        if installs(&s) == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(installs(&s), 1);
    assert_eq!(get(&s, &t).await["os"]["state"], "installing");
    let r = s
        .http
        .post(s.url("/system/update"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 409);
}

#[tokio::test]
async fn failed_install_sets_error_and_idles() {
    let s = srv(true, HDR, false, 12).await;
    s.ops
        .outputs
        .lock()
        .unwrap()
        .push(("pi-matrix-update".into(), Err("timed out".into())));
    let t = s.token().await;
    let r = s
        .http
        .post(s.url("/system/update"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 202);
    for _ in 0..100 {
        let v = get(&s, &t).await;
        if v["os"]["error"].as_str() == Some("timed out") {
            assert_eq!(v["os"]["state"], "idle");
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("no error");
}

#[tokio::test]
async fn failed_install_can_be_retried() {
    let s = srv(true, HDR, false, 12).await;
    s.ops
        .outputs
        .lock()
        .unwrap()
        .push(("pi-matrix-update".into(), Err("timed out".into())));
    let t = s.token().await;
    let post = || s.http.post(s.url("/system/update")).bearer_auth(&t).send();
    assert_eq!(post().await.unwrap().status(), 202);
    for _ in 0..100 {
        if get(&s, &t).await["os"]["error"].is_string() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(post().await.unwrap().status(), 202);
}

#[tokio::test]
async fn unconfirmed_slot_refuses_install() {
    let s = start_full(
        |f| f,
        |ops, os| {
            std::fs::write(&os.os_release, "VERSION_ID=0.7.2\n").unwrap();
            std::fs::create_dir_all(&os.state).unwrap();
            std::fs::write(os.state.join("update-pending"), "B\n").unwrap();
            ops.outputs
                .lock()
                .unwrap()
                .push(("curl".into(), Ok(HDR.into())));
        },
        at(3),
    )
    .await;
    let t = s.token().await;
    let r = s
        .http
        .post(s.url("/system/update"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 409);
    let body: Value = r.json().await.unwrap();
    assert_eq!(body["error"], "previous update not yet confirmed");
    parked(&s, 0);
    assert_eq!((curl_calls(&s), installs(&s)), (1, 0));
}

#[tokio::test]
async fn post_reuses_recent_check() {
    let s = srv(true, HDR, false, 12).await;
    let t = s.token().await;
    until_latest(&s, &t).await;
    let curls = |s: &Srv| {
        s.ops
            .calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c[0] == "curl")
            .count()
    };
    let before = curls(&s);
    let r = s
        .http
        .post(s.url("/system/update"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 202);
    assert_eq!(curls(&s), before);
}

#[tokio::test]
async fn unsupported_without_os_release() {
    let s = srv(false, HDR, false, 12).await;
    let t = s.token().await;
    assert_eq!(get(&s, &t).await["os"]["state"], "unsupported");
    assert_eq!(get(&s, &t).await["app"]["state"], "unsupported");
    let r = s
        .http
        .post(s.url("/system/update"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 503);
}

#[tokio::test]
async fn rollback_is_reported_and_not_retried_nightly() {
    let s = srv(true, HDR, true, 3).await;
    let t = s.token().await;
    parked(&s, 0);
    assert_eq!(get(&s, &t).await["os"]["failed"], "0.8.0");
    // The nightly run did check, and still installed no rolled-back OS.
    assert_eq!(get(&s, &t).await["os"]["latest"], "0.8.0");
    assert_eq!(installs(&s), 0);
}

#[tokio::test]
async fn nightly_installs_once() {
    let s = srv(true, HDR, false, 3).await;
    let (n, _) = parked(&s, 0);
    s.updater.wake();
    parked(&s, n);
    assert_eq!(installs(&s), 1);
}

#[tokio::test]
async fn get_reports_both_channels() {
    let s = srv(true, HDR, false, 12).await;
    let t = s.token().await;
    let v = until_latest(&s, &t).await;
    assert_eq!(v["app"]["installed"], env!("CARGO_PKG_VERSION"));
    assert_eq!(v["app"]["latest"], "99.0.0");
    assert_eq!(v["app"]["state"], "idle");
    assert_eq!(v["os"]["latest"], "0.8.0");
}

#[tokio::test]
async fn os_install_passes_versioned_bundle_url() {
    let s = srv(true, HDR, false, 12).await;
    let t = s.token().await;
    assert_eq!(
        post(&s, &t, Some(json!({"target": "os"}))).await.status(),
        202
    );
    for _ in 0..100 {
        if installs(&s) == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    {
        let calls = s.ops.calls.lock().unwrap();
        let c = calls.iter().find(|c| c[0] == "pi-matrix-update").unwrap();
        assert_eq!(
            c[1],
            "https://github.com/metril/pi-matrix/releases/download/v99.0.0/pi-matrix-rpi4-os-0.8.0.raucb"
        );
    }
    // The status names the release that carries each channel's latest (release notes link).
    let v = get(&s, &t).await;
    assert_eq!(v["os"]["release_tag"], "v99.0.0");
    assert_eq!(v["app"]["release_tag"], "v99.0.0");
}

#[tokio::test]
async fn old_os_needs_a_manual_install_for_app_release_bundles() {
    let s = srv_os(true, HDR, false, 3, "0.7.1").await;
    let t = s.token().await;
    let v = until_latest(&s, &t).await;
    assert!(v["os"]["note"]
        .as_str()
        .unwrap()
        .contains("manual install once"));
    assert_eq!(
        post(&s, &t, Some(json!({"target": "os"}))).await.status(),
        409
    );
    parked(&s, 0);
    assert_eq!(installs(&s), 0, "no nightly OS install either");
}

#[tokio::test]
async fn legacy_os_release_is_still_installable() {
    let legacy = r#"[{"tag_name":"os-v0.8.0","draft":false,"prerelease":false,"assets":[{"name":"pi-matrix-rpi4.raucb","state":"uploaded"}]},
      {"tag_name":"v0.1.0","draft":false,"prerelease":false}]"#;
    let s = srv(true, legacy, false, 12).await;
    let t = s.token().await;
    let v = until_latest(&s, &t).await;
    assert_eq!(v["os"]["release_tag"], "os-v0.8.0");
    assert_eq!(
        post(&s, &t, Some(json!({"target": "os"}))).await.status(),
        202
    );
    for _ in 0..100 {
        if installs(&s) == 1 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let calls = s.ops.calls.lock().unwrap();
    let c = calls.iter().find(|c| c[0] == "pi-matrix-update").unwrap();
    assert_eq!(
        c[1],
        "https://github.com/metril/pi-matrix/releases/download/os-v0.8.0/pi-matrix-rpi4.raucb"
    );
}

#[tokio::test]
async fn app_install_failure_is_reported_on_the_app_channel() {
    // The OS release is rolled back (bad), so only the app is wanted.
    let s = srv(true, HDR, true, 12).await;
    let t = s.token().await;
    until_latest(&s, &t).await;
    assert_eq!(
        post(&s, &t, Some(json!({"target": "app"}))).await.status(),
        202
    );
    for _ in 0..100 {
        let v = get(&s, &t).await;
        if v["app"]["error"].is_string() {
            // FakeOps downloads nothing, so the helper side finds no staged bundle.
            assert!(v["app"]["error"].as_str().unwrap().contains("bundle"));
            assert_eq!(v["app"]["state"], "idle");
            assert_eq!(v["os"]["state"], "idle");
            assert_eq!(installs(&s), 0);
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("no error");
}

#[tokio::test]
async fn app_updates_off_without_public_key() {
    let s = start_full(
        |f| f,
        |ops, os| {
            std::fs::write(&os.os_release, "VERSION_ID=\"v0.7.2\"\n").unwrap();
            ops.outputs
                .lock()
                .unwrap()
                .push(("curl".into(), Ok(HDR.into())));
        },
        at(12),
    )
    .await;
    let t = s.token().await;
    let v = get(&s, &t).await;
    assert_eq!(v["app"]["state"], "unsupported");
    assert_eq!(v["os"]["state"], "idle");
    assert_eq!(
        post(&s, &t, Some(json!({"target": "app"}))).await.status(),
        503
    );
}

#[tokio::test]
async fn unconfirmed_app_refuses_app_but_not_os() {
    let s = start_full(
        |f| f,
        |ops, os| {
            std::fs::write(&os.os_release, "VERSION_ID=\"v0.7.2\"\n").unwrap();
            std::fs::write(&os.app_pub, PUB).unwrap();
            std::fs::create_dir_all(&os.app).unwrap();
            std::fs::write(os.app.join("pending"), "98.0.0\n").unwrap();
            ops.outputs
                .lock()
                .unwrap()
                .push(("curl".into(), Ok(HDR.into())));
        },
        at(12),
    )
    .await;
    let t = s.token().await;
    let r = post(&s, &t, Some(json!({"target": "app"}))).await;
    assert_eq!(r.status(), 409);
    assert_eq!(
        post(&s, &t, Some(json!({"target": "os"}))).await.status(),
        202
    );
}

#[tokio::test]
async fn no_body_means_os() {
    let s = srv(true, HDR, false, 12).await;
    let t = s.token().await;
    assert_eq!(post(&s, &t, None).await.status(), 202);
    for _ in 0..100 {
        if installs(&s) == 1 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("OS install not started");
}

fn curl_calls(s: &Srv) -> usize {
    s.ops
        .calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c[0] == "curl")
        .count()
}

/// An OS unit whose curl answers `curl`, with its clock and sync flag.
async fn night_srv(curl: &str, now: i64) -> (Srv, Arc<AtomicI64>, Arc<AtomicBool>) {
    let now = Arc::new(AtomicI64::new(now));
    let synced = Arc::new(AtomicBool::new(true));
    let curl = curl.to_string();
    let s = start_full(
        |f| f,
        move |ops, os| {
            std::fs::write(&os.os_release, "VERSION_ID=\"v0.7.2\"\n").unwrap();
            std::fs::create_dir_all(&os.state).unwrap();
            let mut o = ops.outputs.lock().unwrap();
            o.push(("curl".into(), Ok(curl)));
            o.push(("rauc".into(), Ok(rauc(false))));
        },
        clock_opts(&now, &synced),
    )
    .await;
    (s, now, synced)
}

async fn set_auto(s: &Srv, t: &str, auto: bool) {
    let r = s
        .http
        .put(s.url("/system/update"))
        .bearer_auth(t)
        .json(&json!({"auto": auto}))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 200);
}

#[tokio::test]
async fn by_day_nothing_is_fetched_and_it_sleeps_until_03() {
    let (s, _, _) = night_srv(HDR, clock(12)).await;
    let (n, until) = parked(&s, 0);
    assert_eq!(until, Some(night_of(clock(12)).next));
    s.updater.wake();
    parked(&s, n);
    assert_eq!(curl_calls(&s), 0);
}

#[tokio::test]
async fn rollback_is_known_at_start_without_a_check() {
    let s = srv(true, HDR, true, 12).await;
    let t = s.token().await;
    parked(&s, 0);
    assert_eq!(get(&s, &t).await["os"]["failed"], "0.8.0");
    assert_eq!(curl_calls(&s), 0);
}

#[tokio::test]
async fn auto_off_contacts_nothing_and_the_setting_wakes_it() {
    let (s, now, _) = night_srv(HDR, clock(12)).await;
    let t = s.token().await;
    let (n, _) = parked(&s, 0);
    set_auto(&s, &t, false).await;
    let (n, until) = parked(&s, n);
    assert_eq!(until, None);
    now.store(clock(3), SeqCst);
    s.updater.wake();
    let (n, _) = parked(&s, n);
    assert_eq!((curl_calls(&s), installs(&s)), (0, 0));
    // Switched on inside the window: tonight's run happens now.
    set_auto(&s, &t, true).await;
    let (_, until) = parked(&s, n);
    assert_eq!((curl_calls(&s), installs(&s)), (1, 1));
    assert_eq!(until, Some(night_of(clock(3)).next));
}

#[tokio::test]
async fn the_window_is_ignored_until_the_clock_is_synchronised() {
    let (s, now, synced) = night_srv(HDR, clock(12)).await;
    let (n, _) = parked(&s, 0);
    synced.store(false, SeqCst);
    now.store(clock(3), SeqCst);
    s.updater.wake();
    let (n, until) = parked(&s, n);
    assert_eq!(curl_calls(&s), 0);
    assert_eq!(until, Some(clock(3) + 300));
    synced.store(true, SeqCst);
    now.store(clock(3) + 300, SeqCst);
    s.updater.wake();
    parked(&s, n);
    assert_eq!((curl_calls(&s), installs(&s)), (1, 1));
}

#[tokio::test]
async fn failed_nightly_check_retries_then_waits_for_the_next_night() {
    let (s, now, _) = night_srv("nope", clock(3)).await;
    let night = night_of(clock(3));
    let (mut n, mut until) = parked(&s, 0);
    let mut times = 1;
    while until.unwrap() < night.next {
        assert_eq!(curl_calls(&s), times);
        now.store(until.unwrap(), SeqCst);
        s.updater.wake();
        (n, until) = parked(&s, n);
        times += 1;
    }
    assert_eq!((times, curl_calls(&s)), (4, 4));
    assert_eq!(until, Some(night.next));
    assert_eq!(installs(&s), 0);
    // The next night it tries again.
    s.ops.outputs.lock().unwrap()[0].1 = Ok(HDR.into());
    now.store(night.next, SeqCst);
    s.updater.wake();
    parked(&s, n);
    assert_eq!(installs(&s), 1);
}

#[tokio::test]
async fn a_time_zone_change_wakes_it_and_rereads_the_zone() {
    let reads = Arc::new(AtomicUsize::new(0));
    let count = reads.clone();
    let mut opts = at(12);
    opts.reread_zone = Arc::new(move || {
        count.fetch_add(1, SeqCst);
    });
    let s = start_full(
        |f| f,
        |_, os| {
            std::fs::write(&os.os_release, "VERSION_ID=\"v0.7.2\"\n").unwrap();
            std::fs::create_dir_all(&os.state).unwrap();
        },
        opts,
    )
    .await;
    let (n, _) = parked(&s, 0);
    assert_eq!(reads.load(SeqCst), 0);
    // The helper's own verb: a temporary link renamed over `localtime`.
    let req = Req::Timezone {
        name: "Europe/Berlin".into(),
    };
    s.ops.privileged(&req, &s.os).unwrap();
    parked(&s, n);
    assert_eq!(reads.load(SeqCst), 1);
}

#[tokio::test]
async fn restoring_a_backup_with_auto_on_wakes_it() {
    let (s, _, _) = night_srv(HDR, clock(12)).await;
    let t = s.token().await;
    let (n, _) = parked(&s, 0);
    let tar = s
        .http
        .get(s.url("/system/backup"))
        .bearer_auth(&t)
        .send()
        .await
        .unwrap()
        .bytes()
        .await
        .unwrap();
    set_auto(&s, &t, false).await;
    let (n, until) = parked(&s, n);
    assert_eq!(until, None);
    let r = s
        .http
        .post(s.url("/system/restore"))
        .bearer_auth(&t)
        .header("content-type", "application/x-tar")
        .body(tar)
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    let (_, until) = parked(&s, n);
    assert_eq!(until, Some(night_of(clock(12)).next));
}

/// Calls `hook` before every `curl`.
struct OnCurl(Arc<FakeOps>, Hook);

type Hook = Arc<OnceLock<Box<dyn Fn() + Send + Sync>>>;

impl SystemOps for OnCurl {
    fn run(&self, argv: &[&str]) -> Result<(), String> {
        self.0.run(argv)
    }
    fn output(&self, argv: &[&str]) -> Result<String, String> {
        if let (true, Some(f)) = (argv[0] == "curl", self.1.get()) {
            f();
        }
        self.0.output(argv)
    }
}

#[tokio::test]
async fn auto_switched_off_during_the_nightly_check_installs_nothing() {
    let now = Arc::new(AtomicI64::new(clock(12)));
    let hook: Hook = Arc::default();
    let h = hook.clone();
    let s = start_full(
        move |f| Arc::new(OnCurl(f, h)),
        |ops, os| {
            std::fs::write(&os.os_release, "VERSION_ID=\"v0.7.2\"\n").unwrap();
            let mut o = ops.outputs.lock().unwrap();
            o.push(("curl".into(), Ok(HDR.into())));
            o.push(("rauc".into(), Ok(rauc(false))));
        },
        clock_opts(&now, &Arc::new(AtomicBool::new(true))),
    )
    .await;
    let (n, _) = parked(&s, 0);
    let updater = s.updater.clone();
    let _ = hook.set(Box::new(move || {
        updater
            .patch_settings(json!({"auto": false}))
            .expect("settings");
    }));
    now.store(clock(3), SeqCst);
    s.updater.wake();
    parked(&s, n);
    assert_eq!((curl_calls(&s), installs(&s)), (1, 0));
}

#[tokio::test]
async fn no_nightly_os_install_without_rauc_status() {
    let (s, now, _) = night_srv(HDR, clock(12)).await;
    let (n, _) = parked(&s, 0);
    s.ops.outputs.lock().unwrap()[1].1 = Err("no rauc".into());
    now.store(clock(3), SeqCst);
    s.updater.wake();
    parked(&s, n);
    assert_eq!((curl_calls(&s), installs(&s)), (1, 0));
}

#[tokio::test]
async fn a_failed_check_is_not_nothing_newer() {
    let s = srv_os(true, HDR, false, 12, "0.8.0").await;
    let t = s.token().await;
    until_latest(&s, &t).await;
    set_curl(&s, Err("offline".into()));
    check(&s, &t).await;
    let r = post(&s, &t, Some(json!({"target": "os"}))).await;
    assert_eq!(r.status(), 409);
    assert!(r.text().await.unwrap().contains("couldn't check"));
}

#[tokio::test]
async fn install_checks_first_and_reports_a_failed_check() {
    let (s, _, _) = night_srv("nope", clock(12)).await;
    let t = s.token().await;
    let r = post(&s, &t, None).await;
    assert_eq!(r.status(), 409);
    assert!(r.text().await.unwrap().contains("couldn't check"));
    s.ops.outputs.lock().unwrap()[0].1 = Ok(HDR.into());
    assert_eq!(post(&s, &t, None).await.status(), 202);
}

#[tokio::test]
async fn app_install_waits_for_a_pending_os_update() {
    let s = srv(true, HDR, false, 12).await;
    let t = s.token().await;
    until_latest(&s, &t).await;
    let r = post(&s, &t, Some(json!({"target": "app"}))).await;
    assert_eq!(r.status(), 409);
    assert!(r.text().await.unwrap().contains("OS update"));
    assert_eq!(installs(&s), 0);
}

async fn check(s: &Srv, t: &str) -> reqwest::Response {
    s.http
        .post(s.url("/system/update/check"))
        .bearer_auth(t)
        .send()
        .await
        .unwrap()
}

#[tokio::test]
async fn check_requires_auth() {
    let s = srv(true, HDR, false, 12).await;
    let r = s
        .http
        .post(s.url("/system/update/check"))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 401);
}

#[tokio::test]
async fn check_fetches_and_returns_status() {
    let s = srv(true, HDR, false, 12).await;
    let t = s.token().await;
    until_latest(&s, &t).await;
    let before = curl_calls(&s);
    let r = check(&s, &t).await;
    assert_eq!(r.status(), 200);
    assert_eq!(r.json::<Value>().await.unwrap()["os"]["latest"], "0.8.0");
    assert!(curl_calls(&s) > before);
}

#[tokio::test]
async fn check_failure_is_status_error_then_clears() {
    let o = at(12);
    let s = start_full(
        |f| f,
        |ops, os| {
            std::fs::write(&os.os_release, "VERSION_ID=\"v0.7.2\"\n").unwrap();
            std::fs::write(&os.app_pub, PUB).unwrap();
            let mut x = ops.outputs.lock().unwrap();
            x.push(("curl".into(), Ok("nope".into())));
            x.push(("rauc".into(), Ok(rauc(false))));
        },
        o,
    )
    .await;
    let t = s.token().await;
    let r = check(&s, &t).await;
    assert_eq!(r.status(), 200);
    let v: Value = r.json().await.unwrap();
    assert!(v["os"]["latest"].is_null());
    assert_eq!(v["os"]["error"], "couldn't check for updates");
    assert_eq!(v["app"]["error"], "couldn't check for updates");
    assert_eq!(v["last_check_ok"], false);
}

#[tokio::test]
async fn failed_check_error_clears_on_next_check() {
    let o = at(12);
    let s = start_full(
        |f| f,
        |ops, os| {
            std::fs::write(&os.os_release, "VERSION_ID=\"v0.7.2\"\n").unwrap();
            std::fs::write(&os.app_pub, PUB).unwrap();
            let mut x = ops.outputs.lock().unwrap();
            x.push(("curl".into(), Ok("nope".into())));
            x.push(("rauc".into(), Ok(rauc(false))));
        },
        o,
    )
    .await;
    let t = s.token().await;
    let v: Value = check(&s, &t).await.json().await.unwrap();
    assert_eq!(v["os"]["error"], "couldn't check for updates");
    // The next good check clears it.
    s.ops.outputs.lock().unwrap()[0].1 = Ok(HDR.into());
    let v = until_latest(&s, &t).await;
    assert!(v["os"]["error"].is_null());
    assert!(v["app"]["error"].is_null());
    assert_eq!(v["last_check_ok"], true);
}

/// Makes every `curl` take long enough for concurrent callers to overlap.
struct SlowCurl(Arc<FakeOps>);

impl SystemOps for SlowCurl {
    fn run(&self, argv: &[&str]) -> Result<(), String> {
        self.0.run(argv)
    }
    fn output(&self, argv: &[&str]) -> Result<String, String> {
        if argv[0] == "curl" {
            std::thread::sleep(Duration::from_millis(400));
        }
        self.0.output(argv)
    }
}

#[tokio::test]
async fn concurrent_checks_share_one_fetch() {
    let s = start_full(
        |f| Arc::new(SlowCurl(f)),
        |ops, os| {
            std::fs::write(&os.os_release, "VERSION_ID=\"v0.7.2\"\n").unwrap();
            std::fs::write(&os.app_pub, PUB).unwrap();
            let mut o = ops.outputs.lock().unwrap();
            o.push(("curl".into(), Ok(HDR.into())));
            o.push(("rauc".into(), Ok(rauc(false))));
        },
        at(12),
    )
    .await;
    let t = s.token().await;
    until_latest(&s, &t).await;
    let before = curl_calls(&s);
    let (a, b) = tokio::join!(check(&s, &t), check(&s, &t));
    assert_eq!(a.status(), 200);
    assert_eq!(b.status(), 200);
    assert_eq!(curl_calls(&s) - before, 1);
}

fn etag_resp(status: u16, etag: &str, body: &str) -> String {
    format!("HTTP/2 {status} \r\netag: {etag}\r\ncontent-type: application/json\r\n\r\n{body}")
}

fn inm_calls(s: &Srv) -> Vec<bool> {
    s.ops
        .calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c[0] == "curl")
        .map(|c| c.iter().any(|a| a == "If-None-Match: \"e1\""))
        .collect()
}

async fn etag_srv() -> Srv {
    let o = at(12);
    start_full(
        |f| f,
        |ops, os| {
            std::fs::write(&os.os_release, "VERSION_ID=\"v0.7.2\"\n").unwrap();
            std::fs::write(&os.app_pub, PUB).unwrap();
            let mut x = ops.outputs.lock().unwrap();
            x.push(("curl".into(), Ok(etag_resp(200, "\"e1\"", HDR))));
            x.push(("rauc".into(), Ok(rauc(false))));
        },
        o,
    )
    .await
}

fn set_curl(s: &Srv, r: Result<String, String>) {
    s.ops.outputs.lock().unwrap()[0].1 = r;
}

#[tokio::test]
async fn etag_sent_and_304_reuses_cached_body() {
    let s = etag_srv().await;
    let t = s.token().await;
    until_latest(&s, &t).await;
    set_curl(&s, Ok("HTTP/2 304 \r\netag: \"e1\"\r\n\r\n".into()));
    let v: Value = check(&s, &t).await.json().await.unwrap();
    assert_eq!(v["os"]["latest"], "0.8.0");
    assert!(v["os"]["error"].is_null());
    let c = inm_calls(&s);
    assert!(!c[0]);
    assert!(c.last().copied().unwrap());
}

#[tokio::test]
async fn new_200_replaces_cache_and_failure_keeps_it() {
    let s = etag_srv().await;
    let t = s.token().await;
    until_latest(&s, &t).await;
    // A failed fetch leaves the cache alone.
    set_curl(&s, Err("boom".into()));
    let v: Value = check(&s, &t).await.json().await.unwrap();
    assert_eq!(v["os"]["error"], "couldn't check for updates");
    set_curl(&s, Ok("HTTP/2 304 \r\n\r\n".into()));
    let v: Value = check(&s, &t).await.json().await.unwrap();
    assert_eq!(v["os"]["latest"], "0.8.0");
    // A changed ETag with a new body replaces it.
    let newer = HDR.replace("0.8.0", "0.9.0");
    set_curl(&s, Ok(etag_resp(200, "\"e2\"", &newer)));
    let v: Value = check(&s, &t).await.json().await.unwrap();
    assert_eq!(v["os"]["latest"], "0.9.0");
    set_curl(&s, Ok("HTTP/2 304 \r\n\r\n".into()));
    let v: Value = check(&s, &t).await.json().await.unwrap();
    assert_eq!(v["os"]["latest"], "0.9.0");
}
