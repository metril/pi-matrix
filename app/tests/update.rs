mod common;
use common::*;
use pi_matrix::pages::LocalTime;
use pi_matrix::state::Event;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;

const HDR: &str =
    "HTTP/2 302\r\nlocation: https://github.com/metril/pi-matrix/releases/tag/v0.3.0\r\n";

fn rauc(bad: bool) -> String {
    let b = if bad { "bad" } else { "good" };
    format!(
        r#"{{"booted":"A","slots":[{{"rootfs.0":{{"state":"booted","bootname":"A","boot_status":"good","slot_status":{{"bundle":{{"version":"v0.2.0"}}}}}}}},{{"rootfs.1":{{"state":"inactive","bootname":"B","boot_status":"{b}","slot_status":{{"bundle":{{"version":"v0.3.0"}}}}}}}}]}}"#
    )
}

fn at(hour: u8) -> UpdaterOpts {
    UpdaterOpts {
        tick: Duration::from_millis(20),
        now: Arc::new(move || LocalTime {
            year: 2026,
            month: 12,
            day: 15,
            weekday: 2,
            hour,
            minute: 10,
            second: 0,
        }),
    }
}

async fn srv(release: bool, latest: &str, bad: bool, hour: u8) -> Srv {
    let latest = latest.to_string();
    start_full(
        |f| f,
        move |ops, os| {
            if release {
                std::fs::write(&os.os_release, "VERSION_ID=\"v0.2.0\"\n").unwrap();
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

async fn until_latest(s: &Srv, t: &str) -> Value {
    for _ in 0..200 {
        let v = get(s, t).await;
        if !v["latest"].is_null() {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("no latest");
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

#[tokio::test]
async fn get_reports_versions() {
    let s = srv(true, HDR, false, 12).await;
    let t = s.token().await;
    let v = until_latest(&s, &t).await;
    assert_eq!(v["installed"], "0.2.0");
    assert_eq!(v["latest"], "0.3.0");
    assert_eq!(v["state"], "idle");
    assert_eq!(v["auto"], true);
    assert!(v["failed"].is_null());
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
    assert_eq!(get(&s, &t).await["state"], "installing");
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
        if v["error"].as_str() == Some("timed out") {
            assert_eq!(v["state"], "idle");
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
        if get(&s, &t).await["error"].is_string() {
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
            std::fs::write(&os.os_release, "VERSION_ID=0.2.0\n").unwrap();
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
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(installs(&s), 0);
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
    assert_eq!(get(&s, &t).await["state"], "unsupported");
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
    let v = until_latest(&s, &t).await;
    assert_eq!(v["failed"], "0.3.0");
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(installs(&s), 0);
}

#[tokio::test]
async fn nightly_installs_once() {
    let s = srv(true, HDR, false, 3).await;
    for _ in 0..100 {
        if installs(&s) > 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(installs(&s), 1);
}
