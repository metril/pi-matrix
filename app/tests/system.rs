use pi_matrix::system::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;

fn paths() -> (tempfile::TempDir, OsPaths) {
    let d = tempfile::tempdir().unwrap();
    let p = OsPaths {
        state: d.path().join("state"),
        run: d.path().join("run"),
        zoneinfo: d.path().join("zoneinfo"),
    };
    fs::create_dir_all(p.zoneinfo.join("Europe")).unwrap();
    fs::write(p.zoneinfo.join("Europe/Berlin"), "x").unwrap();
    fs::write(p.zoneinfo.join("UTC"), "x").unwrap();
    fs::create_dir_all(&p.state).unwrap();
    fs::create_dir_all(&p.run).unwrap();
    (d, p)
}

fn wifi(ssid: &str, psk: &str) -> Option<WifiCreds> {
    Some(WifiCreds {
        ssid: ssid.into(),
        psk: psk.into(),
    })
}

fn calls(o: &FakeOps) -> Vec<Vec<String>> {
    o.calls.lock().unwrap().clone()
}

const KEY: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIabc user@box";

#[test]
fn valid_request_passes() {
    let (_d, p) = paths();
    let r = SetupRequest {
        code: Some("123456".into()),
        wifi: wifi("home", "password1"),
        country: Some("DE".into()),
        hostname: Some("pi-matrix-1".into()),
        timezone: Some("Europe/Berlin".into()),
    };
    r.validate(&p).unwrap();
    assert!(!format!("{:?}", r.wifi).contains("password1"));
}

#[test]
fn hostname_rejects_traversal_and_uppercase() {
    let (_d, p) = paths();
    for h in ["../x", "Pi", "-a", "a-", "", "a.b", &"a".repeat(64)] {
        let r = SetupRequest {
            hostname: Some(h.into()),
            ..Default::default()
        };
        assert_eq!(r.validate(&p).unwrap_err().field, "hostname", "{h}");
    }
}

#[test]
fn timezone_rejects_dotdot_and_unknown() {
    let (_d, p) = paths();
    for t in ["../etc/passwd", "Europe/Nowhere", "Europe/", "", "Europe"] {
        let r = SetupRequest {
            timezone: Some(t.into()),
            ..Default::default()
        };
        assert_eq!(r.validate(&p).unwrap_err().field, "timezone", "{t}");
    }
}

#[test]
fn ssid_33_bytes_rejected() {
    let (_d, p) = paths();
    let mk = |s: &str| SetupRequest {
        wifi: wifi(s, "password1"),
        ..Default::default()
    };
    assert!(mk(&"a".repeat(32)).validate(&p).is_ok());
    assert_eq!(
        mk(&"a".repeat(33)).validate(&p).unwrap_err().field,
        "wifi.ssid"
    );
    assert!(mk("").validate(&p).is_err());
}

#[test]
fn psk_7_and_64_rejected() {
    let (_d, p) = paths();
    let mk = |s: &str| SetupRequest {
        wifi: wifi("x", s),
        ..Default::default()
    };
    assert!(mk(&"a".repeat(8)).validate(&p).is_ok());
    assert!(mk(&"a".repeat(63)).validate(&p).is_ok());
    assert!(mk(&"a".repeat(7)).validate(&p).is_err());
    assert_eq!(
        mk(&"a".repeat(64)).validate(&p).unwrap_err().field,
        "wifi.psk"
    );
    assert!(mk("pass\u{e9}word1").validate(&p).is_err());
}

#[test]
fn country_lowercase_rejected() {
    let (_d, p) = paths();
    for c in ["de", "DEU", "D", "D1"] {
        let r = SetupRequest {
            country: Some(c.into()),
            ..Default::default()
        };
        assert_eq!(r.validate(&p).unwrap_err().field, "country", "{c}");
    }
}

#[test]
fn apply_runs_commands_in_order() {
    let (_d, p) = paths();
    let ops = FakeOps::default();
    let r = SetupRequest {
        code: None,
        wifi: wifi("home", "password1"),
        country: Some("DE".into()),
        hostname: Some("pm".into()),
        timezone: Some("UTC".into()),
    };
    apply_setup(&r, &p, &ops).unwrap();
    let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        calls(&ops),
        vec![
            v(&["iw", "reg", "set", "DE"]),
            v(&["hostnamectl", "set-hostname", "--transient", "pm"]),
            v(&[
                "nmcli",
                "-g",
                "GENERAL.STATE",
                "connection",
                "show",
                "wifi-new"
            ]),
            v(&["nmcli", "connection", "delete", "wifi-new"]),
            v(&[
                "nmcli",
                "--wait",
                "30",
                "connection",
                "add",
                "type",
                "wifi",
                "con-name",
                "wifi-new",
                "ifname",
                "wlan0",
                "ssid",
                "home",
                "wifi-sec.key-mgmt",
                "wpa-psk",
                "wifi-sec.psk",
                "password1",
                "connection.autoconnect-priority",
                "10"
            ]),
            v(&["nmcli", "--wait", "30", "connection", "down", "setup-ap"]),
            v(&["nmcli", "--wait", "30", "connection", "up", "wifi-new"]),
            v(&["nmcli", "connection", "delete", "wifi"]),
            v(&[
                "nmcli",
                "connection",
                "modify",
                "wifi-new",
                "connection.id",
                "wifi"
            ]),
        ]
    );
    assert_eq!(fs::read_to_string(p.state.join("country")).unwrap(), "DE\n");
    assert_eq!(
        fs::read_to_string(p.state.join("hostname")).unwrap(),
        "pm\n"
    );
}

#[test]
fn apply_wifi_only_touches_nothing_else() {
    let (_d, p) = paths();
    let ops = FakeOps::default();
    let r = SetupRequest {
        wifi: wifi("home", "password1"),
        ..Default::default()
    };
    apply_setup(&r, &p, &ops).unwrap();
    assert_eq!(calls(&ops).len(), 7);
    assert!(calls(&ops).iter().all(|c| c[0] == "nmcli"));
    assert_eq!(fs::read_dir(&p.state).unwrap().count(), 0);
}

#[test]
fn timezone_symlink_replaced() {
    let (_d, p) = paths();
    let ops = FakeOps::default();
    for tz in ["UTC", "Europe/Berlin"] {
        let r = SetupRequest {
            timezone: Some(tz.into()),
            ..Default::default()
        };
        apply_setup(&r, &p, &ops).unwrap();
        assert_eq!(
            fs::read_link(p.state.join("localtime")).unwrap(),
            p.zoneinfo.join(tz)
        );
    }
    assert!(calls(&ops).is_empty());
}

#[test]
fn ssh_key_with_options_rejected() {
    for bad in [
        format!("command=\"rm -rf /\" {KEY}"),
        "ssh-dss AAAA x".to_string(),
        "ssh-ed25519".to_string(),
        "ssh-ed25519 AA!A".to_string(),
        String::new(),
        "\n  \n".to_string(),
        [KEY; 11].join("\n"),
    ] {
        assert!(validate_ssh_keys(&bad).is_err(), "{bad}");
    }
    assert_eq!(
        validate_ssh_keys(&format!("{KEY}\n\nssh-rsa  AAAB  \n")).unwrap(),
        format!("{KEY}\nssh-rsa AAAB\n")
    );
    assert!(validate_ssh_keys(&[KEY; 10].join("\n")).is_ok());
}

#[test]
fn ssh_keys_written_0600_and_unit_restarted() {
    let (_d, p) = paths();
    let ops = FakeOps::default();
    set_ssh_keys(Some("ssh-rsa AAAB\n"), &p, &ops).unwrap();
    let f = p.state.join("ssh/authorized_keys");
    assert_eq!(fs::read_to_string(&f).unwrap(), "ssh-rsa AAAB\n");
    assert_eq!(
        fs::metadata(&f).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        fs::metadata(p.state.join("ssh"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    assert_eq!(
        calls(&ops),
        vec![vec!["systemctl", "restart", "pi-matrix-ssh.service"]]
    );
}

#[test]
fn ssh_delete_removes_file() {
    let (_d, p) = paths();
    let ops = FakeOps::default();
    set_ssh_keys(Some("ssh-rsa AAAB\n"), &p, &ops).unwrap();
    set_ssh_keys(None, &p, &ops).unwrap();
    assert!(!p.state.join("ssh/authorized_keys").exists());
    set_ssh_keys(None, &p, &ops).unwrap();
    assert_eq!(calls(&ops).len(), 3);
}

#[test]
fn setup_ap_file_parsed_and_garbage_is_none() {
    let (_d, p) = paths();
    assert!(read_setup_ap(&p).is_none());
    let f = p.run.join("setup-ap.json");
    fs::write(&f, r#"{"ssid":"pi-matrix-ab12","psk":"s3cretpass"}"#).unwrap();
    let ap = read_setup_ap(&p).unwrap();
    assert_eq!(
        (ap.ssid.as_str(), ap.psk.as_str()),
        ("pi-matrix-ab12", "s3cretpass")
    );
    fs::write(&f, "not json").unwrap();
    assert!(read_setup_ap(&p).is_none());
    fs::write(&f, r#"{"ssid":"x"}"#).unwrap();
    assert!(read_setup_ap(&p).is_none());
}

#[test]
fn debug_hides_code_and_psk() {
    let r = SetupRequest {
        code: Some("123456".into()),
        wifi: wifi("home", "password1"),
        ..Default::default()
    };
    let d = format!("{r:?}");
    assert!(!d.contains("123456") && !d.contains("password1"));
}

#[test]
fn apply_and_ssh_revalidate() {
    let (_d, p) = paths();
    let ops = FakeOps::default();
    let r = SetupRequest {
        hostname: Some("../x".into()),
        ..Default::default()
    };
    assert!(apply_setup(&r, &p, &ops).is_err());
    assert!(set_ssh_keys(Some("command=x ssh-rsa AAAB"), &p, &ops).is_err());
    assert!(calls(&ops).is_empty());
}

#[test]
fn failed_up_keeps_old_profile() {
    struct Fail(FakeOps);
    impl SystemOps for Fail {
        fn run(&self, a: &[&str]) -> Result<(), String> {
            self.0.run(a)?;
            if a.contains(&"up") {
                Err("boom".into())
            } else {
                Ok(())
            }
        }
    }
    let (_d, p) = paths();
    let ops = Fail(FakeOps::default());
    let r = SetupRequest {
        wifi: wifi("home", "password1"),
        ..Default::default()
    };
    assert!(apply_setup(&r, &p, &ops).is_err());
    let c = calls(&ops.0);
    let has = |a: &[&str]| c.iter().any(|x| x == a);
    assert!(!has(&["nmcli", "connection", "delete", "wifi"]));
    assert!(has(&["nmcli", "connection", "delete", "wifi-new"]));
    let last = c.last().unwrap();
    assert_eq!(
        last,
        &["nmcli", "--wait", "30", "connection", "up", "setup-ap"]
    );
}

struct FailOn(FakeOps, &'static str);
impl SystemOps for FailOn {
    fn run(&self, a: &[&str]) -> Result<(), String> {
        self.0.run(a)?;
        if a.contains(&self.1) {
            Err("boom".into())
        } else {
            Ok(())
        }
    }
}

#[test]
fn rename_failure_retries_once_and_keeps_profile() {
    let (_d, p) = paths();
    let ops = FailOn(FakeOps::default(), "modify");
    let r = SetupRequest {
        wifi: wifi("home", "password1"),
        ..Default::default()
    };
    assert!(apply_setup(&r, &p, &ops).is_err());
    let c = calls(&ops.0);
    let n = |w: &str| c.iter().filter(|x| x.contains(&w.to_string())).count();
    assert_eq!(n("modify"), 2);
    // the new profile is only deleted once, before it was built
    let del = ["nmcli", "connection", "delete", "wifi-new"];
    assert_eq!(c.iter().filter(|x| x[..] == del).count(), 1);
}

#[test]
fn live_wifi_new_is_treated_as_old_profile() {
    let (_d, p) = paths();
    let ops = FakeOps::default();
    ops.active.lock().unwrap().push("wifi-new".into());
    let r = SetupRequest {
        wifi: wifi("home", "password1"),
        ..Default::default()
    };
    apply_setup(&r, &p, &ops).unwrap();
    let c = calls(&ops);
    let del = |n: &str| {
        c.iter()
            .position(|x| x == &["nmcli", "connection", "delete", n])
    };
    let up = c
        .iter()
        .position(|x| x.contains(&"up".to_string()))
        .unwrap();
    // the live profile survives until the replacement is up
    assert!(del("wifi-new").unwrap() > up);
    assert!(c.iter().any(|x| x.contains(&"wifi-new2".to_string())));
    assert_eq!(
        c.last().unwrap(),
        &[
            "nmcli",
            "connection",
            "modify",
            "wifi-new2",
            "connection.id",
            "wifi"
        ]
    );
}
