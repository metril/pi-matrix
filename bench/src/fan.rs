//! Fans: PWM from UART bytes (250000 baud 8N1), tach from falling edges.
use crate::logic::{find_tty, frame_byte, rpm_from};
use gpiocdev::line::EdgeDetection;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering::Relaxed};
use std::sync::Arc;
use std::thread::{sleep, spawn, JoinHandle};
use std::time::{Duration, Instant};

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

/// Drive the shifter OE (GPIO 26) high and hold it while the request lives.
/// The panel library's FM6126A init writes all parallel-chain colour pins and
/// leaves GPIO 26 (regular mapping p2_r2) low, which disables the shifter.
pub fn shifter_oe_high() -> Result<gpiocdev::Request, String> {
    let chip = gpio_chip().ok_or("no bcm2711 gpio chip")?;
    gpiocdev::Request::builder()
        .on_chip(&chip)
        .with_consumer("shifter-oe")
        .with_line(26)
        .as_output(gpiocdev::line::Value::Active)
        .request()
        .map_err(|e| format!("shifter OE gpio 26: {e}"))
}

pub fn ttys() -> [Option<String>; 2] {
    FANS.map(|(a, _)| find_tty(std::path::Path::new("/sys/class/tty"), a))
}

pub struct Fans {
    duty: [Arc<AtomicU8>; 2],
    count: [Arc<AtomicU64>; 2],
    stop: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
}

impl Fans {
    /// Both fans start at 100 % (no bytes sent, line idles high).
    pub fn start() -> Result<Fans, String> {
        let chip = gpio_chip().ok_or("no bcm2711 gpio chip")?;
        let mut me = Fans {
            duty: [Arc::new(10.into()), Arc::new(10.into())],
            count: [Arc::new(0.into()), Arc::new(0.into())],
            stop: Arc::new(false.into()),
            threads: vec![],
        };
        for (i, tty) in ttys().into_iter().enumerate() {
            let tty = tty.ok_or(format!("UART {} not found", FANS[i].0))?;
            let file = open_uart(&tty)?;
            let req = gpiocdev::Request::builder()
                .on_chip(&chip)
                .with_line(FANS[i].1)
                .as_input()
                .with_edge_detection(EdgeDetection::FallingEdge)
                .request()
                .map_err(|e| format!("tach gpio {}: {e}", FANS[i].1))?;
            let (d, s, c) = (me.duty[i].clone(), me.stop.clone(), me.count[i].clone());
            me.threads.push(spawn(move || pwm_loop(file, &d, &s)));
            let s = me.stop.clone();
            me.threads.push(spawn(move || {
                let mut filt = crate::logic::EdgeFilter::default();
                let mut warned = false;
                let mut warn = |e: &dyn std::fmt::Display| {
                    if !std::mem::replace(&mut warned, true) {
                        eprintln!("tach {}: {e}", FANS[i].1);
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

    /// Duty in tenths, 1..=10 (10 = idle line).
    pub fn set(&self, fan: usize, tenths: u8) {
        self.duty[fan].store(tenths.clamp(1, 10), Relaxed);
    }

    pub fn all_full(&self) {
        (0..2).for_each(|i| self.set(i, 10));
    }

    pub fn meter(&self) -> Meter {
        Meter {
            last: [0, 1].map(|i| self.count[i].load(Relaxed)),
            t0: Instant::now(),
            count: self.count.clone(),
        }
    }
}

impl Drop for Fans {
    fn drop(&mut self) {
        self.all_full();
        self.stop.store(true, Relaxed);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

/// RPM since the previous call.
pub struct Meter {
    last: [u64; 2],
    t0: Instant,
    count: [Arc<AtomicU64>; 2],
}

impl Meter {
    pub fn read(&mut self) -> [u32; 2] {
        let dt = self.t0.elapsed().as_secs_f64();
        let now = [0, 1].map(|i| self.count[i].load(Relaxed));
        let r = [0, 1].map(|i| rpm_from(now[i] - self.last[i], dt));
        self.last = now;
        self.t0 = Instant::now();
        r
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
                crate::emergency(1);
            }
        }
    }
    // SAFETY: as above.
    unsafe { libc::tcflush(file.as_raw_fd(), libc::TCOFLUSH) };
}
