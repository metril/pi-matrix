//! Pure logic: no hardware, unit-tested on the host.
use std::path::Path;

pub const PANEL_W: usize = 128;
pub const PANEL_H: usize = 64;
pub const BRIGHTNESS_MAX: u32 = 100;

/// Panel brightness cap: 100, or BENCH_BRIGHTNESS_MAX (1-100) to test lower.
pub fn brightness_max() -> u32 {
    std::env::var("BENCH_BRIGHTNESS_MAX")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .map_or(BRIGHTNESS_MAX, |v| v.clamp(1, 100))
}
pub const STRIP_LEDS: usize = 46;

/// 8N1 frame = 10 bits = 40 us at 250000 baud = 25 kHz. Start bit low (first),
/// 8 data bits LSB first, stop bit high (last). Line is high for `d` tenths:
/// the stop bit plus the top `d - 1` data bits.
pub fn frame_byte(d: u8) -> u8 {
    let d = u32::from(d.clamp(1, 9));
    ((0xFFu32 << (9 - d)) & 0xFF) as u8
}

/// Percent to tenths (1..=10), like fan.py.
pub fn tenths(pct: u32) -> u8 {
    ((pct + 5) / 10).clamp(1, 10) as u8
}

/// Two tach pulses per revolution.
pub fn rpm_from(pulses: u64, secs: f64) -> u32 {
    if secs <= 0.0 {
        return 0;
    }
    (pulses as f64 / secs * 30.0).round() as u32
}

/// Default libmatrix flags, then CLI `--led-*` overrides, with brightness clamped.
/// Extra args must look like `--led-name=value`: a bare flag could swallow our brightness.
/// Exception: known switches that take no value.
pub fn panel_flags(extra: &[String]) -> Result<Vec<String>, String> {
    const SWITCHES: [&str; 3] = [
        "--led-show-refresh",
        "--led-inverse",
        "--led-no-hardware-pulse",
    ];
    if let Some(a) = extra
        .iter()
        .find(|a| !a.contains('=') && !SWITCHES.contains(&a.as_str()))
    {
        return Err(format!("{a}: extra --led-* flags must be --led-name=value"));
    }
    let mut f: Vec<String> = [
        "--led-gpio-mapping=regular",
        "--led-rows=64",
        "--led-cols=64",
        "--led-chain=2",
        "--led-slowdown-gpio=5",
        "--led-panel-type=FM6126A",
        "--led-brightness=100",
        "--led-no-drop-privs",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    f.extend(extra.iter().cloned());
    let b = f
        .iter()
        .rev()
        .find_map(|a| a.strip_prefix("--led-brightness=")?.parse::<u32>().ok())
        .unwrap_or(BRIGHTNESS_MAX);
    let cap = brightness_max();
    f.push(format!("--led-brightness={}", b.clamp(1, cap)));
    Ok(f)
}

/// Drops falling edges closer than 4 ms to the last accepted one, by event timestamp.
/// Removes bounce and the 0-4 ms crosstalk glitches seen on the bench when both fans
/// run at the same speed. Real periods are >= 6 ms up to 5000 rpm; ceiling 7500 rpm.
#[derive(Default)]
pub struct EdgeFilter(Option<u64>);

impl EdgeFilter {
    pub fn accept(&mut self, ts_ns: u64) -> bool {
        let ok = self.0.is_none_or(|l| ts_ns.saturating_sub(l) >= 4_000_000);
        if ok {
            self.0 = Some(ts_ns);
        }
        ok
    }
}

/// Find /dev/ttyAMAn whose sysfs `device` link resolves to the given UART address.
pub fn find_tty(sysfs_tty: &Path, addr: &str) -> Option<String> {
    let mut names: Vec<_> = std::fs::read_dir(sysfs_tty)
        .ok()?
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.starts_with("ttyAMA"))
        .collect();
    names.sort();
    names.into_iter().find_map(|n| {
        let t = std::fs::canonicalize(sysfs_tty.join(&n).join("device")).ok()?;
        let hit = t.components().any(|c| {
            let s = c.as_os_str().to_string_lossy();
            s == addr || s.starts_with(&format!("{addr}."))
        });
        hit.then(|| format!("/dev/{n}"))
    })
}

/// Does a cpulist such as "2-3,5" contain `cpu`?
pub fn cpulist_has(list: &str, cpu: u32) -> bool {
    list.trim().split(',').any(|p| match p.split_once('-') {
        Some((a, b)) => {
            matches!((a.parse::<u32>(), b.parse::<u32>()), (Ok(a), Ok(b)) if a <= cpu && cpu <= b)
        }
        None => p.parse::<u32>() == Ok(cpu),
    })
}

pub const UNDERVOLT: u32 = 0x1 | 0x10000;
pub const THROTTLE: u32 = 0xE | 0xE0000;

pub fn throttle_names(v: u32) -> String {
    let n: Vec<&str> = [
        (0, "under-voltage"),
        (1, "arm-freq-capped"),
        (2, "throttled"),
        (3, "soft-temp-limit"),
        (16, "under-voltage-occurred"),
        (17, "freq-cap-occurred"),
        (18, "throttle-occurred"),
        (19, "soft-temp-occurred"),
    ]
    .iter()
    .filter(|(b, _)| v >> b & 1 == 1)
    .map(|(_, s)| *s)
    .collect();
    if n.is_empty() {
        "none".into()
    } else {
        n.join(",")
    }
}

#[derive(Clone, Debug)]
pub struct Sample {
    pub fps_min: f32,
    pub fps_avg: f32,
    pub rpm: [u32; 2],
    pub temp_c: f32,
    pub flags: Option<u32>,
}

/// Failure reasons for the `all` run. `baseline` = sticky flags already set at start.
pub fn evaluate(samples: &[Sample], baseline: u32) -> Vec<String> {
    let mut r = Vec::new();
    if samples.is_empty() {
        r.push("no samples collected".to_string());
    }
    let sticky = !(baseline & 0xF0000);
    let mut add = |s: String| {
        if !r.contains(&s) {
            r.push(s)
        }
    };
    for s in samples {
        let Some(flags) = s.flags else {
            add("throttle flags unreadable".into());
            continue;
        };
        let f = flags & sticky;
        if f & UNDERVOLT != 0 {
            add("under-voltage".into());
        }
        if f & THROTTLE != 0 {
            add(format!("throttling ({})", throttle_names(f & THROTTLE)));
        }
        for (i, &v) in s.rpm.iter().enumerate() {
            if v == 0 {
                add(format!("fan {} RPM zero", i + 1));
            } else if v > 6000 {
                add(format!("fan {} RPM implausible ({v})", i + 1));
            }
        }
        if s.temp_c > 80.0 {
            add(format!("temperature {:.1} C over 80 C", s.temp_c));
        }
        if s.fps_avg < 55.0 {
            add(format!("fps {:.1} under 55", s.fps_avg));
        }
    }
    r
}

/// `fans` check: the held fan dropped clearly, the other did not.
pub fn fan_hold_ok(held: (u32, u32), other: (u32, u32)) -> bool {
    let (h100, h30) = (f64::from(held.0), f64::from(held.1));
    let (o100, o30) = (f64::from(other.0), f64::from(other.1));
    h100 > 0.0 && o100 > 0.0 && h30 < h100 * 0.75 && o30 > o100 * 0.9
}

// ---- panel scenes ----

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scene {
    Solid([u8; 3]),
    Numbers,
    Border,
    Gradient,
    Moving,
}

pub fn wheel(p: u8) -> [u8; 3] {
    match p {
        0..=84 => [p * 3, 255 - p * 3, 0],
        85..=169 => [255 - (p - 85) * 3, 0, (p - 85) * 3],
        _ => [0, (p - 170) * 3, 255 - (p - 170) * 3],
    }
}

const GLYPH: [[u8; 7]; 2] = [
    [
        0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
    ],
    [
        0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
    ],
];

pub fn pixel(scene: Scene, x: usize, y: usize, t: u32) -> [u8; 3] {
    match scene {
        Scene::Solid(c) => c,
        Scene::Border => {
            let (hx, panel) = (x % 64, x / 64);
            if hx == 0 || hx == 63 || y == 0 || y == PANEL_H - 1 {
                if panel == 0 {
                    [255, 255, 255]
                } else {
                    [255, 160, 0]
                }
            } else {
                [0, 0, 0]
            }
        }
        Scene::Gradient => {
            let r = (x * 255 / (PANEL_W - 1)) as u8;
            [r, (y * 255 / (PANEL_H - 1)) as u8, 255 - r]
        }
        Scene::Moving => {
            let h = (x as u32 * 2 + y as u32 * 2 + t * 3) % 256;
            let bar = (x as u32 + t * 2) % PANEL_W as u32;
            if bar < 3 {
                [255, 255, 255]
            } else {
                wheel(h as u8)
            }
        }
        Scene::Numbers => {
            let (hx, panel) = (x % 64, x / 64);
            let col = if panel == 0 {
                [0, 255, 0]
            } else {
                [0, 128, 255]
            };
            // Up arrow: head rows 3..15, stem rows 15..23.
            if (3..15).contains(&y) && hx.abs_diff(32) <= (y - 3) / 2 + 1 {
                return col;
            }
            if (15..23).contains(&y) && hx.abs_diff(32) <= 2 {
                return col;
            }
            // Digit, 5x7 font at scale 5 (25x35), top-left (19, 26).
            if (19..44).contains(&hx) && (26..61).contains(&y) {
                let (gx, gy) = ((hx - 19) / 5, (y - 26) / 5);
                if GLYPH[panel][gy] >> (4 - gx) & 1 == 1 {
                    return [255, 255, 255];
                }
            }
            [0, 0, 0]
        }
    }
}

pub fn render(scene: Scene, t: u32, buf: &mut [u8]) {
    for y in 0..PANEL_H {
        for x in 0..PANEL_W {
            let i = (y * PANEL_W + x) * 3;
            buf[i..i + 3].copy_from_slice(&pixel(scene, x, y, t));
        }
    }
}

/// Strip rainbow, 0x00RRGGBB.
pub fn strip_rainbow(i: usize, t: u32) -> u32 {
    let [r, g, b] = wheel(((i * 256 / STRIP_LEDS) as u32 + t) as u8);
    u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simulate the wire: start low, 8 data bits LSB first, stop high.
    fn wire(b: u8) -> Vec<bool> {
        let mut v = vec![false];
        v.extend((0..8).map(|i| b >> i & 1 == 1));
        v.push(true);
        v
    }

    #[test]
    fn frame_bytes_have_d_high_bits_contiguous_at_end() {
        for d in 1..=9u8 {
            let w = wire(frame_byte(d));
            assert_eq!(w.iter().filter(|&&b| b).count(), usize::from(d), "d={d}");
            assert!(w[10 - usize::from(d)..].iter().all(|&b| b), "d={d}");
            assert!(w[..10 - usize::from(d)].iter().all(|&b| !b), "d={d}");
        }
        assert_eq!(frame_byte(5), 0xF0);
        assert_eq!(frame_byte(3), 0xC0);
    }

    #[test]
    fn tenths_and_rpm() {
        assert_eq!(tenths(30), 3);
        assert_eq!(tenths(0), 1);
        assert_eq!(tenths(100), 10);
        assert_eq!(tenths(250), 10);
        assert_eq!(rpm_from(100, 2.0), 1500);
        assert_eq!(rpm_from(0, 2.0), 0);
        assert_eq!(rpm_from(5, 0.0), 0);
    }

    #[test]
    fn brightness_clamped() {
        let last = |v: Vec<String>| v.last().unwrap().clone();
        assert_eq!(last(panel_flags(&[]).unwrap()), "--led-brightness=100");
        assert_eq!(
            last(panel_flags(&["--led-brightness=150".into()]).unwrap()),
            "--led-brightness=100"
        );
        assert_eq!(
            last(panel_flags(&["--led-brightness=20".into()]).unwrap()),
            "--led-brightness=20"
        );
        assert_eq!(
            last(panel_flags(&["--led-brightness=0".into()]).unwrap()),
            "--led-brightness=1"
        );
        assert!(panel_flags(&["--led-slowdown-gpio=2".into()])
            .unwrap()
            .contains(&"--led-slowdown-gpio=2".to_string()));
    }

    #[test]
    fn bare_led_flags_rejected() {
        assert!(panel_flags(&["--led-drop-priv-user".into()]).is_err());
        assert!(panel_flags(&["--led-show-refresh".into()]).is_ok());
    }

    #[test]
    fn tach_167hz_with_bounce() {
        let (mut f, mut n) = (EdgeFilter::default(), 0u64);
        for k in 0..167u64 {
            let t = k * 5_988_024; // 167 Hz
            for off in [0, 300_000, 700_000] {
                n += u64::from(f.accept(t + off));
            }
        }
        let rpm = rpm_from(n, 1.0);
        assert!((4990..=5030).contains(&rpm), "{rpm}");
    }

    #[test]
    fn tach_crosstalk_glitches_dropped() {
        // Bench capture: 7.06 ms periods, a glitch 0.5-3.9 ms after every 5th edge.
        let (mut f, mut n) = (EdgeFilter::default(), 0u64);
        for k in 0..142u64 {
            let t = k * 7_060_000;
            n += u64::from(f.accept(t));
            if k % 5 == 0 {
                n += u64::from(f.accept(t + 500_000 + (k % 7) * 490_000));
            }
        }
        let rpm = rpm_from(n, 142.0 * 0.00706);
        assert!((4230..=4260).contains(&rpm), "{rpm}");
    }

    #[test]
    fn unreadable_flags_fail() {
        let mut s = ok();
        s.flags = None;
        assert_eq!(evaluate(&[s], 0).len(), 1);
    }

    #[test]
    fn tty_match_fake_sysfs() {
        let root = std::env::temp_dir().join(format!("bench-sysfs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dev = root.join("devices/platform/soc/fe201a00.serial");
        let dev2 = root.join("devices/platform/soc/fe201400.serial");
        let other = root.join("devices/platform/soc/fe201000.serial");
        let tty = root.join("class/tty");
        for (n, d) in [
            ("ttyAMA0", &other),
            ("ttyAMA2", &dev2),
            ("ttyAMA5", &dev),
            ("tty1", &other),
        ] {
            std::fs::create_dir_all(d).unwrap();
            std::fs::create_dir_all(tty.join(n)).unwrap();
            std::os::unix::fs::symlink(d, tty.join(n).join("device")).unwrap();
        }
        assert_eq!(find_tty(&tty, "fe201a00").as_deref(), Some("/dev/ttyAMA5"));
        assert_eq!(find_tty(&tty, "fe201400").as_deref(), Some("/dev/ttyAMA2"));
        assert_eq!(find_tty(&tty, "fe201e00"), None);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn cpulists() {
        assert!(cpulist_has("3", 3));
        assert!(cpulist_has("2-3\n", 3));
        assert!(cpulist_has("1,3", 3));
        assert!(!cpulist_has("", 3));
        assert!(!cpulist_has("0-2", 3));
    }

    fn ok() -> Sample {
        Sample {
            fps_min: 59.0,
            fps_avg: 60.0,
            rpm: [1500, 1600],
            temp_c: 60.0,
            flags: Some(0),
        }
    }

    #[test]
    fn evaluation() {
        assert!(evaluate(&[ok()], 0).is_empty());
        assert!(!evaluate(&[], 0).is_empty());
        let mut s = ok();
        s.flags = Some(0x1);
        s.rpm = [0, 9000];
        s.temp_c = 81.0;
        s.fps_avg = 50.0;
        assert_eq!(evaluate(&[s], 0).len(), 5);
        let mut t = ok();
        t.flags = Some(0x50000);
        assert_eq!(evaluate(&[t.clone()], 0).len(), 2);
        assert!(
            evaluate(&[t], 0x50000).is_empty(),
            "sticky flags from before the run are ignored"
        );
    }

    #[test]
    fn fan_hold() {
        assert!(fan_hold_ok((1500, 600), (1500, 1480)));
        assert!(!fan_hold_ok((1500, 1400), (1500, 1480)));
        assert!(!fan_hold_ok((1500, 600), (1500, 700)));
        assert!(!fan_hold_ok((0, 0), (1500, 1500)));
    }

    #[test]
    fn scenes() {
        assert_eq!(pixel(Scene::Border, 0, 10, 0), [255, 255, 255]);
        assert_eq!(pixel(Scene::Border, 64, 10, 0), [255, 160, 0]);
        assert_eq!(pixel(Scene::Border, 30, 30, 0), [0; 3]);
        // arrow tip and digit exist on both halves
        for h in [0, 64] {
            assert_ne!(pixel(Scene::Numbers, h + 32, 4, 0), [0; 3]);
            assert_ne!(pixel(Scene::Numbers, h + 19 + 7, 26 + 31, 0), [0; 3]);
        }
        let mut b = vec![0u8; PANEL_W * PANEL_H * 3];
        render(Scene::Gradient, 0, &mut b);
        assert_eq!(&b[..3], &[0, 0, 255]);
        assert_eq!(strip_rainbow(0, 0), 0x0000FF00);
    }
}
