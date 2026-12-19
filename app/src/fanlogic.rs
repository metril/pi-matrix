//! Pure fan logic: no hardware, unit-tested on the host.
use crate::models::CurvePoint;
use std::path::Path;
use std::time::{Duration, Instant};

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

/// Default RPM averaging window (like ESPHome `pulse_counter` at 10 s); `telemetry.fans.rpm_window_s`.
pub const RPM_WINDOW: Duration = Duration::from_secs(10);

/// Rolling pulse count: rpm over the last `window` (shorter right after start).
pub struct RpmWindow {
    samples: std::collections::VecDeque<(Instant, u64)>,
    window: Duration,
}

impl RpmWindow {
    pub fn new(now: Instant, pulses: u64) -> Self {
        Self {
            samples: [(now, pulses)].into(),
            window: RPM_WINDOW,
        }
    }

    /// Change the window; takes effect on the next push.
    pub fn set_window(&mut self, window: Duration) {
        self.window = window;
    }

    pub fn push(&mut self, now: Instant, pulses: u64) -> u32 {
        self.samples.push_back((now, pulses));
        // Keep the newest sample at or before the window start as the baseline.
        while self.samples.len() > 2 && now.duration_since(self.samples[1].0) >= self.window {
            self.samples.pop_front();
        }
        let (t0, p0) = self.samples[0];
        rpm_from(
            pulses.saturating_sub(p0),
            now.duration_since(t0).as_secs_f64(),
        )
    }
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

/// Duty to drive: `requested`, or 10 (100 %) when the control loop's last heartbeat
/// is older than `max_age`.
pub fn effective_tenths(requested: u8, last_beat: Instant, now: Instant, max_age: Duration) -> u8 {
    if now.saturating_duration_since(last_beat) > max_age {
        10
    } else {
        requested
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

/// Fan percent for `temp_c`: linear interpolation between curve points, clamped to
/// the end points, rounded up to the next 10 %. An empty curve means full speed.
pub fn curve_percent(curve: &[CurvePoint], temp_c: f32) -> u8 {
    let (Some(first), Some(last)) = (curve.first(), curve.last()) else {
        return 100;
    };
    let raw = if temp_c <= first.temp_c {
        f32::from(first.percent)
    } else if temp_c >= last.temp_c {
        f32::from(last.percent)
    } else {
        let w = curve
            .windows(2)
            .find(|w| temp_c <= w[1].temp_c)
            .unwrap_or(&curve[curve.len() - 2..]);
        let f = (temp_c - w[0].temp_c) / (w[1].temp_c - w[0].temp_c);
        f32::from(w[0].percent) + f * (f32::from(w[1].percent) - f32::from(w[0].percent))
    };
    ((raw / 10.0 - 1e-3).ceil() * 10.0).clamp(0.0, 100.0) as u8
}

/// Auto percent with hysteresis. `prev` is the last auto percent (`None` on the first
/// evaluation after start or a mode switch, which uses the raw curve). Rises are immediate;
/// a fall happens only when the curve at `temp_c + hysteresis_c` is below `prev`, and then
/// takes that value. A hysteresis of 0 is `curve_percent`.
pub fn curve_percent_hyst(
    curve: &[CurvePoint],
    temp_c: f32,
    hysteresis_c: f32,
    prev: Option<u8>,
) -> u8 {
    let raw = curve_percent(curve, temp_c);
    match prev {
        Some(p) if raw < p => curve_percent(curve, temp_c + hysteresis_c).clamp(raw, p),
        _ => raw,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(t: f32, p: u8) -> CurvePoint {
        CurvePoint {
            temp_c: t,
            percent: p,
        }
    }

    #[test]
    fn curve_interpolates_and_rounds_up() {
        let c = [pt(40.0, 30), pt(55.0, 50), pt(70.0, 100)];
        assert_eq!(curve_percent(&c, 40.0), 30);
        assert_eq!(curve_percent(&c, 47.5), 40);
        assert_eq!(curve_percent(&c, 80.0), 100);
        assert_eq!(curve_percent(&c, 20.0), 30);
        assert_eq!(curve_percent(&c, 60.0), 70);
        assert_eq!(curve_percent(&[], 60.0), 100);
    }

    #[test]
    fn stale_heartbeat_forces_full_speed() {
        let t0 = Instant::now();
        let age = Duration::from_secs(3);
        assert_eq!(effective_tenths(4, t0, t0 + Duration::from_secs(2), age), 4);
        assert_eq!(effective_tenths(4, t0, t0 + age, age), 4);
        assert_eq!(
            effective_tenths(4, t0, t0 + Duration::from_secs(4), age),
            10
        );
        assert_eq!(effective_tenths(4, t0 + age, t0, age), 4, "clock skew");
    }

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
    fn rpm_window_averages_over_ten_seconds() {
        let t0 = Instant::now();
        let s = Duration::from_secs;
        let mut w = RpmWindow::new(t0, 0);
        // 50 pulses/s = 1500 rpm, with one jittery second.
        let mut p = 0;
        let mut last = 0;
        for k in 1..=10u64 {
            p += if k == 5 { 55 } else { 50 };
            last = w.push(t0 + s(k), p);
        }
        assert_eq!(last, 1515); // 505 pulses in 10 s
                                // Speed doubles: the oldest second drops out, the new one counts.
        assert_eq!(w.push(t0 + s(11), p + 100), 1665); // 555 pulses in 10 s
    }

    #[test]
    fn rpm_window_can_change_live() {
        let t0 = Instant::now();
        let s = Duration::from_secs;
        let mut w = RpmWindow::new(t0, 0);
        w.set_window(s(4));
        // 50 pulses/s for 8 s, then a fast second: a 4 s window sees it much more.
        for k in 1..=8u64 {
            w.push(t0 + s(k), k * 50);
        }
        assert_eq!(w.push(t0 + s(9), 450 + 100), 2250); // 300 pulses in 4 s
        w.set_window(s(60));
        assert_eq!(w.push(t0 + s(10), 600), rpm_from(350, 5.0)); // history kept so far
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
    fn tty_match_fake_sysfs() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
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
    }

    #[test]
    fn hysteresis_never_falls_below_raw_on_a_falling_curve() {
        // Non-monotonic: the curve at temp + hysteresis is lower than the raw value.
        let c = [pt(40.0, 80), pt(50.0, 20), pt(60.0, 100)];
        assert_eq!(curve_percent(&c, 42.0), 70);
        assert_eq!(curve_percent(&c, 46.0), 50);
        assert_eq!(curve_percent_hyst(&c, 42.0, 4.0, Some(100)), 70);
    }

    #[test]
    fn hysteresis_holds_jitter_rises_at_once_and_falls_past_margin() {
        let c = [pt(40.0, 30), pt(55.0, 50), pt(70.0, 100)];
        let h = |t, prev| curve_percent_hyst(&c, t, 2.0, prev);
        // first evaluation: raw curve
        assert_eq!(h(41.0, None), 40);
        // raw would drop to 30 at 40.0, but 42.0 still maps to 40: hold
        assert_eq!(h(40.0, Some(40)), 40);
        // jitter across the 40/30 boundary never flips
        let mut p = 40;
        for t in [40.5, 39.9, 41.2, 40.0, 39.6, 40.7] {
            p = h(t, Some(p));
            assert_eq!(p, 40);
        }
        // rise is immediate
        assert_eq!(h(48.0, Some(40)), 50);
        // fall steps down only to the curve at temp + hysteresis, not the raw value
        assert_eq!(h(46.0, Some(60)), 50);
        assert_eq!(h(54.0, Some(60)), 60);
        assert_eq!(h(30.0, Some(60)), 30);
        // 0 means the old behavior
        for t in [39.0, 40.0, 41.0, 47.5, 60.0] {
            for prev in [None, Some(30), Some(70)] {
                assert_eq!(curve_percent_hyst(&c, t, 0.0, prev), curve_percent(&c, t));
            }
        }
    }
}
