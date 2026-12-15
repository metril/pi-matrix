//! Real fans: PWM from UART bytes (250000 baud 8N1), tach from falling edges.
use super::FanIo;
use crate::fanlogic::{find_tty, frame_byte, EdgeFilter};
use gpiocdev::line::EdgeDetection;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering::Relaxed};
use std::sync::Arc;
use std::thread::{sleep, spawn, JoinHandle};
use std::time::Duration;

/// (UART address, tach GPIO) per fan.
const FANS: [(&str, u32); 2] = [("fe201a00", 16), ("fe201400", 20)];

fn open_uart(path: &str) -> Result<std::fs::File, String> {
    let f = std::fs::OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(path)
        .map_err(|e| format!("{path}: {e}"))?;
    // SAFETY: plain termios2 ioctls on an fd we own.
    unsafe {
        let mut t: libc::termios2 = std::mem::zeroed();
        if libc::ioctl(f.as_raw_fd(), libc::TCGETS2, &mut t) != 0 {
            return Err(format!("{path}: TCGETS2 failed"));
        }
        t.c_iflag = 0;
        t.c_oflag = 0;
        t.c_lflag = 0;
        t.c_cflag = libc::CS8 | libc::CLOCAL | libc::CREAD | libc::BOTHER;
        t.c_ispeed = 250_000;
        t.c_ospeed = 250_000;
        if libc::ioctl(f.as_raw_fd(), libc::TCSETS2, &t) != 0 {
            return Err(format!("{path}: TCSETS2 (250000 baud) failed"));
        }
    }
    Ok(f)
}

pub fn gpio_chip() -> Option<String> {
    (0..8).map(|n| format!("/dev/gpiochip{n}")).find(|p| {
        gpiocdev::chip::Chip::from_path(p)
            .and_then(|c| c.info())
            .is_ok_and(|i| i.label.contains("2711") || i.label.contains("2835"))
    })
}

pub struct RealFanIo {
    duty: [Arc<AtomicU8>; 2],
    count: [Arc<AtomicU64>; 2],
    stop: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
}

impl RealFanIo {
    /// Both fans start at 100 % (no bytes sent, line idles high).
    pub fn start() -> Result<RealFanIo, String> {
        let chip = gpio_chip().ok_or("no bcm2711 gpio chip")?;
        let mut me = RealFanIo {
            duty: [Arc::new(10.into()), Arc::new(10.into())],
            count: [Arc::new(0.into()), Arc::new(0.into())],
            stop: Arc::new(false.into()),
            threads: vec![],
        };
        for (i, (addr, gpio)) in FANS.into_iter().enumerate() {
            let tty = find_tty(std::path::Path::new("/sys/class/tty"), addr)
                .ok_or(format!("UART {addr} not found"))?;
            let file = open_uart(&tty)?;
            let req = gpiocdev::Request::builder()
                .on_chip(&chip)
                .with_line(gpio)
                .as_input()
                .with_edge_detection(EdgeDetection::FallingEdge)
                .request()
                .map_err(|e| format!("tach gpio {gpio}: {e}"))?;
            let (d, s, c) = (me.duty[i].clone(), me.stop.clone(), me.count[i].clone());
            me.threads.push(spawn(move || pwm_loop(file, &d, &s)));
            let s = me.stop.clone();
            me.threads.push(spawn(move || {
                let mut filt = EdgeFilter::default();
                let mut warned = false;
                let mut warn = |e: &dyn std::fmt::Display| {
                    if !std::mem::replace(&mut warned, true) {
                        eprintln!("tach {gpio}: {e}");
                    }
                };
                while !s.load(Relaxed) {
                    match req.wait_edge_event(Duration::from_millis(100)) {
                        Ok(true) => match req.read_edge_event() {
                            Ok(e) => {
                                if filt.accept(e.timestamp_ns) {
                                    c.fetch_add(1, Relaxed);
                                }
                            }
                            Err(e) => warn(&e),
                        },
                        Ok(false) => {}
                        Err(e) => warn(&e),
                    }
                }
            }));
        }
        Ok(me)
    }
}

impl FanIo for RealFanIo {
    fn set_tenths(&mut self, fan: usize, tenths: u8) {
        self.duty[fan].store(tenths.clamp(1, 10), Relaxed);
    }

    fn pulses(&self, fan: usize) -> u64 {
        self.count[fan].load(Relaxed)
    }
}

impl Drop for RealFanIo {
    fn drop(&mut self) {
        self.duty.iter().for_each(|d| d.store(10, Relaxed));
        self.stop.store(true, Relaxed);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

/// Keeps ~4 KiB (about 160 ms) queued in the kernel TX buffer: the blocking write only
/// returns when everything fits, so short scheduling delays never let the line idle.
fn pwm_loop(file: std::fs::File, duty: &AtomicU8, stop: &AtomicBool) {
    use std::io::Write;
    let mut f = &file;
    let mut idle = true;
    while !stop.load(Relaxed) {
        let d = duty.load(Relaxed);
        if d >= 10 {
            if !idle {
                // SAFETY: drop queued bytes so the line goes high (100 %) at once.
                unsafe { libc::tcflush(file.as_raw_fd(), libc::TCOFLUSH) };
                idle = true;
            }
            sleep(Duration::from_millis(20));
        } else {
            idle = false;
            if f.write_all(&[frame_byte(d); 1024]).is_err() {
                eprintln!("fan UART write failed; exiting so the lines idle high");
                std::process::exit(1);
            }
        }
    }
    // SAFETY: as above.
    unsafe { libc::tcflush(file.as_raw_fd(), libc::TCOFLUSH) };
}
