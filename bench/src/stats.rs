use std::fs;

fn num(p: &str) -> Option<f64> {
    fs::read_to_string(p).ok()?.trim().parse().ok()
}

pub fn temp_c() -> f32 {
    num("/sys/class/thermal/thermal_zone0/temp").map_or(f32::NAN, |v| v as f32 / 1000.0)
}

pub fn clock_mhz() -> f32 {
    num("/sys/devices/system/cpu/cpu0/cpufreq/scaling_cur_freq").map_or(0.0, |v| v as f32 / 1000.0)
}

/// get_throttled bits: sysfs first, then the firmware mailbox via /dev/vcio.
pub fn throttled() -> Option<u32> {
    if let Ok(rd) = fs::read_dir("/sys/devices/platform/soc") {
        for e in rd.flatten() {
            if let Ok(s) = fs::read_to_string(e.path().join("get_throttled")) {
                let s = s.trim().trim_start_matches("0x");
                if let Ok(v) = u32::from_str_radix(s, 16) {
                    return Some(v);
                }
            }
        }
    }
    use std::os::fd::AsRawFd;
    let f = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/vcio")
        .ok()?;
    // size, request code, tag GET_THROTTLED, value size, request size, value, end tag
    let mut m: [u32; 8] = [32, 0, 0x0003_0046, 4, 0, 0, 0, 0];
    // SAFETY: IOCTL_MBOX_PROPERTY = _IOWR(100, 0, char *) with a valid 32-byte buffer.
    let r = unsafe { libc::ioctl(f.as_raw_fd(), 0xC008_6400, m.as_mut_ptr()) };
    (r == 0 && m[1] == 0x8000_0000).then_some(m[5])
}

pub fn module_loaded(name: &str) -> bool {
    fs::read_to_string("/proc/modules")
        .is_ok_and(|s| s.lines().any(|l| l.split(' ').next() == Some(name)))
}
