//! System stats read from procfs/sysfs under a configurable root.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Mutex, PoisonError};
use utoipa::ToSchema;

/// Firmware under-voltage alarm from the `rpi_volt` hwmon.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct UnderVoltage {
    pub active: bool,
    /// Rising edges seen since the app started.
    pub count: u32,
}

#[derive(Default)]
struct UvState {
    last: Option<bool>,
    count: u32,
}

/// Snapshot of Pi health figures.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, ToSchema)]
pub struct Stats {
    /// None when the thermal zone is unreadable.
    #[schema(required = true)]
    pub temp_c: Option<f32>,
    pub clock_mhz: f32,
    /// Firmware-set core voltage, not a measurement.
    pub core_volts: Option<f32>,
    pub load_1m: f32,
    pub mem_used_pct: f32,
    pub disk_used_pct: f32,
    /// Raw get_throttled bits. With the rpi_volt hwmon driver the sticky bits 16-19 only cover the last few seconds; the app uses bits 0 and 2.
    pub throttled: Option<u32>,
    pub under_voltage_now: bool,
    pub throttled_now: bool,
    pub uptime_s: u64,
    /// None when the `rpi_volt` hwmon is absent.
    #[schema(required = true)]
    pub undervoltage: Option<UnderVoltage>,
}

pub struct StatsReader {
    root: PathBuf,
    data_dir: PathBuf,
    uv: Mutex<UvState>,
    reinit: AtomicBool,
}

impl StatsReader {
    pub fn new(root: PathBuf, data_dir: PathBuf) -> Self {
        Self {
            root,
            data_dir,
            uv: Mutex::default(),
            reinit: AtomicBool::new(false),
        }
    }

    fn file(&self, rel: &str) -> Option<String> {
        fs::read_to_string(self.root.join(rel)).ok()
    }

    fn num(&self, rel: &str) -> Option<f64> {
        self.file(rel)?.trim().parse().ok()
    }

    fn real_root(&self) -> bool {
        self.root == Path::new("/")
    }

    fn mem_used_pct(&self) -> f32 {
        let Some(s) = self.file("proc/meminfo") else {
            return 0.0;
        };
        let field = |name: &str| -> Option<f64> {
            s.lines()
                .find_map(|l| l.strip_prefix(name)?.strip_prefix(':'))?
                .split_whitespace()
                .next()?
                .parse()
                .ok()
        };
        match (field("MemTotal"), field("MemAvailable")) {
            (Some(t), Some(a)) if t > 0.0 => ((t - a) / t * 100.0) as f32,
            _ => 0.0,
        }
    }

    fn disk_used_pct(&self) -> f32 {
        use std::os::unix::ffi::OsStrExt;
        let Ok(c) = std::ffi::CString::new(self.data_dir.as_os_str().as_bytes()) else {
            return 0.0;
        };
        // SAFETY: zeroed statvfs is a valid out-buffer; c is NUL-terminated.
        let mut v: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(c.as_ptr(), &mut v) } != 0 || v.f_blocks == 0 {
            return 0.0;
        }
        let total = v.f_blocks as f64;
        let used = total - v.f_bfree as f64;
        (used / (used + v.f_bavail as f64) * 100.0) as f32
    }

    fn sysfs_throttled(&self) -> Option<u32> {
        let rd = fs::read_dir(self.root.join("sys/devices/platform/soc")).ok()?;
        rd.flatten().find_map(|e| {
            let s = fs::read_to_string(e.path().join("get_throttled")).ok()?;
            u32::from_str_radix(s.trim().trim_start_matches("0x"), 16).ok()
        })
    }

    /// One firmware property call via /dev/vcio; returns the message buffer.
    fn mailbox(tag: u32, id: u32) -> Option<[u32; 8]> {
        use std::os::fd::AsRawFd;
        let f = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/vcio")
            .ok()?;
        // size, request code, tag, value size, request size, value[0..2], end tag
        let size = if tag == 0x0003_0046 { 4 } else { 8 };
        let mut m: [u32; 8] = [32, 0, tag, size, 0, id, 0, 0];
        // SAFETY: IOCTL_MBOX_PROPERTY = _IOWR(100, 0, char *) with a valid 32-byte buffer.
        let r = unsafe { libc::ioctl(f.as_raw_fd(), 0xC008_6400, m.as_mut_ptr()) };
        (r == 0 && m[1] == 0x8000_0000 && m[4] & 0x8000_0000 != 0).then_some(m)
    }

    fn throttled(&self) -> Option<u32> {
        self.sysfs_throttled().or_else(|| {
            if !self.real_root() {
                return None;
            }
            Self::mailbox(0x0003_0046, 0).map(|m| m[5])
        })
    }

    fn core_volts(&self) -> Option<f32> {
        if !self.real_root() {
            return None;
        }
        // GET_VOLTAGE (0x30003), id 1 = core; value[1] is microvolts.
        Self::mailbox(0x0003_0003, 1)
            .filter(|m| m[6] != 0)
            .map(|m| m[6] as f32 / 1_000_000.0)
    }

    fn uv_alarm(&self) -> Option<bool> {
        let rd = fs::read_dir(self.root.join("sys/class/hwmon")).ok()?;
        rd.flatten().find_map(|e| {
            let n = fs::read_to_string(e.path().join("name")).ok()?;
            if n.trim() != "rpi_volt" {
                return None;
            }
            let v = fs::read_to_string(e.path().join("in0_lcrit_alarm")).ok()?;
            Some(v.trim() == "1")
        })
    }

    /// Reads the alarm and tracks edges: counts 0 to 1, requests a panel reinit on 1 to 0.
    fn undervoltage(&self) -> Option<UnderVoltage> {
        let now = self.uv_alarm()?;
        let mut st = self.uv.lock().unwrap_or_else(PoisonError::into_inner);
        match (st.last, now) {
            (Some(false) | None, true) => {
                st.count += 1;
                eprintln!("pi-matrix: under-voltage detected (count {})", st.count);
            }
            (Some(true), false) => self.reinit.store(true, Relaxed),
            _ => {}
        }
        st.last = Some(now);
        Some(UnderVoltage {
            active: now,
            count: st.count,
        })
    }

    /// True once after an under-voltage ended: the panel chips may have lost their config.
    pub fn take_reinit(&self) -> bool {
        self.reinit.swap(false, Relaxed)
    }

    /// CPU temperature only; None if missing, unparsable or non-finite.
    pub fn temp_c(&self) -> Option<f32> {
        self.num("sys/class/thermal/thermal_zone0/temp")
            .map(|v| v as f32 / 1000.0)
            .filter(|t| t.is_finite())
    }

    pub fn read(&self) -> Stats {
        let throttled = self.throttled();
        Stats {
            temp_c: self.temp_c(),
            clock_mhz: self
                .num("sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq")
                .map_or(0.0, |v| v as f32 / 1000.0),
            core_volts: self.core_volts(),
            load_1m: self
                .file("proc/loadavg")
                .and_then(|s| s.split_whitespace().next()?.parse().ok())
                .unwrap_or(0.0),
            mem_used_pct: self.mem_used_pct(),
            disk_used_pct: self.disk_used_pct(),
            throttled,
            under_voltage_now: throttled.is_some_and(|t| t & 1 != 0),
            throttled_now: throttled.is_some_and(|t| t & 4 != 0),
            uptime_s: self
                .file("proc/uptime")
                .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
                .map_or(0, |u| u as u64),
            undervoltage: self.undervoltage(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, rel: &str, body: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, body).unwrap();
    }

    #[test]
    fn reads_temp_and_clock() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        put(r, "sys/class/thermal/thermal_zone0/temp", "52300\n");
        put(
            r,
            "sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq",
            "1500000\n",
        );
        put(r, "proc/loadavg", "0.42 0.3 0.2 1/100 999\n");
        put(r, "proc/uptime", "123.45 99.0\n");
        put(
            r,
            "proc/meminfo",
            "MemTotal: 1000 kB\nMemAvailable: 250 kB\n",
        );
        let s = StatsReader::new(r.into(), r.into()).read();
        assert!((s.temp_c.unwrap() - 52.3).abs() < 0.01);
        assert_eq!(s.clock_mhz, 1500.0);
        assert!((s.load_1m - 0.42).abs() < 1e-6);
        assert_eq!(s.uptime_s, 123);
        assert!((s.mem_used_pct - 75.0).abs() < 0.01);
        assert!(s.disk_used_pct >= 0.0 && s.disk_used_pct <= 100.0);
        assert_eq!(s.core_volts, None);
        assert_eq!(s.throttled, None);
    }

    #[test]
    fn throttle_bits_decoded() {
        let d = tempfile::tempdir().unwrap();
        put(
            d.path(),
            "sys/devices/platform/soc/soc:firmware/get_throttled",
            "50005\n",
        );
        let s = StatsReader::new(d.path().into(), d.path().into()).read();
        assert_eq!(s.throttled, Some(0x50005));
        assert!(s.under_voltage_now && s.throttled_now);
    }

    #[test]
    fn missing_files_give_defaults_not_panics() {
        let d = tempfile::tempdir().unwrap();
        let s = StatsReader::new(d.path().into(), d.path().join("nope")).read();
        assert_eq!(s.temp_c, None);
        assert_eq!(s.clock_mhz, 0.0);
        assert_eq!(s.load_1m, 0.0);
        assert_eq!(s.mem_used_pct, 0.0);
        assert_eq!(s.disk_used_pct, 0.0);
        assert_eq!(s.uptime_s, 0);
        assert_eq!(s.throttled, None);
        assert!(!s.under_voltage_now && !s.throttled_now);
    }

    #[test]
    fn undervoltage_edges() {
        let d = tempfile::tempdir().unwrap();
        let r = StatsReader::new(d.path().into(), d.path().into());
        assert_eq!(r.read().undervoltage, None);
        put(d.path(), "sys/class/hwmon/hwmon3/name", "rpi_volt\n");
        let set = |v: &str| put(d.path(), "sys/class/hwmon/hwmon3/in0_lcrit_alarm", v);
        set("0\n");
        assert_eq!(
            r.read().undervoltage,
            Some(UnderVoltage {
                active: false,
                count: 0
            })
        );
        set("1\n");
        assert_eq!(
            r.read().undervoltage,
            Some(UnderVoltage {
                active: true,
                count: 1
            })
        );
        assert!(!r.take_reinit());
        set("0\n");
        assert_eq!(
            r.read().undervoltage,
            Some(UnderVoltage {
                active: false,
                count: 1
            })
        );
        assert!(r.take_reinit());
        assert!(!r.take_reinit());
        set("1\n");
        assert_eq!(r.read().undervoltage.unwrap().count, 2);
    }
}
