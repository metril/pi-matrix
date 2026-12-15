//! Panel and strip drivers over the two C libraries (feature `hw`).
use crate::logic::{self, Scene, PANEL_H, PANEL_W, STRIP_LEDS};
use std::os::raw::{c_char, c_int, c_void};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{sleep, spawn, JoinHandle};
use std::time::{Duration, Instant};

/// Live panel/strip handles; `emergency` waits for this to reach 0 before exiting.
pub static LIVE: AtomicUsize = AtomicUsize::new(0);

#[repr(C, align(8))]
struct Opts([u8; 1024]); // zeroed = library defaults; oversized so we need not mirror the struct

extern "C" {
    fn led_matrix_create_from_options_const_argv(
        o: *mut Opts,
        argc: c_int,
        argv: *mut *mut c_char,
    ) -> *mut c_void;
    fn led_matrix_delete(m: *mut c_void);
    fn led_matrix_get_brightness(m: *mut c_void) -> u8;
    fn led_matrix_set_brightness(m: *mut c_void, b: u8);
    fn bench_set_luminance_correct(m: *mut c_void, on: bool);
    fn led_matrix_get_canvas(m: *mut c_void) -> *mut c_void;
    fn led_matrix_create_offscreen_canvas(m: *mut c_void) -> *mut c_void;
    fn led_matrix_swap_on_vsync(m: *mut c_void, c: *mut c_void) -> *mut c_void;
    fn led_canvas_get_size(c: *const c_void, w: *mut c_int, h: *mut c_int);
    fn led_canvas_clear(c: *mut c_void);
    fn set_image(
        c: *mut c_void,
        x: c_int,
        y: c_int,
        buf: *const u8,
        len: usize,
        w: c_int,
        h: c_int,
        bgr: c_char,
    );
}

pub struct Panels {
    handle: JoinHandle<()>,
    /// One entry per second of moving pattern.
    pub fps: Arc<Mutex<Vec<f32>>>,
}

impl Panels {
    pub fn finished(&self) -> bool {
        self.handle.is_finished()
    }
    pub fn join(self) {
        let _ = self.handle.join();
    }
}

/// `script` scenes run once, then the moving pattern for `moving` (None = until stopped).
pub fn start_panels(
    flags: Vec<String>,
    script: Vec<(Scene, Duration)>,
    moving: Option<Duration>,
    stop: Arc<AtomicBool>,
) -> Result<Panels, String> {
    let fps = Arc::new(Mutex::new(Vec::new()));
    let (tx, rx) = mpsc::channel();
    let fps2 = fps.clone();
    let handle = spawn(move || {
        let mut args: Vec<std::ffi::CString> = std::iter::once("bench".to_string())
            .chain(flags)
            .filter_map(|s| std::ffi::CString::new(s).ok())
            .collect();
        let mut ptrs: Vec<*mut c_char> =
            args.iter_mut().map(|a| a.as_ptr() as *mut c_char).collect();
        let mut o = Opts([0; 1024]);
        // SAFETY: argv outlives the call; the library only reads it.
        let m = unsafe {
            led_matrix_create_from_options_const_argv(
                &mut o,
                ptrs.len() as c_int,
                ptrs.as_mut_ptr(),
            )
        };
        if m.is_null() {
            let _ = tx.send(Err(
                "panel init failed (root? snd_bcm2835 loaded? bad --led-* flag?)".to_string(),
            ));
            return;
        }
        LIVE.fetch_add(1, Relaxed);
        let _ = tx.send(Ok(()));
        // SAFETY: m is valid until led_matrix_delete; all calls stay on this thread.
        unsafe {
            // Hard cap, whatever the flags said.
            let b = led_matrix_get_brightness(m);
            if u32::from(b) > logic::brightness_max() {
                led_matrix_set_brightness(m, logic::brightness_max() as u8);
            }
            // Linear output by default (CIE curve crushes mixes); BENCH_CIE=1 restores it.
            if std::env::var("BENCH_CIE").is_ok_and(|v| v == "1") {
                println!("panels: CIE luminance correction on");
            } else {
                bench_set_luminance_correct(m, false);
            }
            let (mut w, mut h) = (0, 0);
            let mut cv = led_matrix_create_offscreen_canvas(m);
            led_canvas_get_size(cv, &mut w, &mut h);
            let mut buf = vec![0u8; PANEL_W * PANEL_H * 3];
            let t0 = Instant::now();
            let (mut frame, mut n, mut tick) = (0u32, 0u32, Instant::now());
            let step = Duration::from_micros(16_667);
            let mut next = Instant::now();
            while !stop.load(Relaxed) {
                let el = t0.elapsed();
                let mut acc = Duration::ZERO;
                let mut scene = None;
                for (s, d) in &script {
                    acc += *d;
                    if el < acc {
                        scene = Some(*s);
                        break;
                    }
                }
                let moving_now = scene.is_none();
                if moving_now && moving.is_some_and(|m| el >= acc + m) {
                    break;
                }
                logic::render(scene.unwrap_or(Scene::Moving), frame, &mut buf);
                set_image(
                    cv,
                    0,
                    0,
                    buf.as_ptr(),
                    buf.len(),
                    PANEL_W as c_int,
                    PANEL_H as c_int,
                    0,
                );
                cv = led_matrix_swap_on_vsync(m, cv);
                frame += 1;
                n += 1;
                if tick.elapsed() >= Duration::from_secs(1) {
                    if moving_now {
                        fps2.lock()
                            .unwrap()
                            .push(n as f32 / tick.elapsed().as_secs_f32());
                    }
                    n = 0;
                    tick = Instant::now();
                }
                next += step;
                if let Some(d) = next.checked_duration_since(Instant::now()) {
                    sleep(d);
                } else {
                    next = Instant::now();
                }
            }
            for _ in 0..2 {
                led_canvas_clear(cv);
                cv = led_matrix_swap_on_vsync(m, cv);
            }
            led_canvas_clear(led_matrix_get_canvas(m));
            led_matrix_delete(m);
        }
        LIVE.fetch_sub(1, Relaxed);
    });
    rx.recv().map_err(|_| "panel thread died".to_string())??;
    Ok(Panels { handle, fps })
}

#[repr(C)]
struct Chan {
    gpionum: c_int,
    invert: c_int,
    count: c_int,
    strip_type: c_int,
    leds: *mut u32,
    brightness: u8,
    wshift: u8,
    rshift: u8,
    gshift: u8,
    bshift: u8,
    gamma: *mut u8,
}

#[repr(C)]
struct Ws {
    render_wait_time: u64,
    device: *mut c_void,
    rpi_hw: *const c_void,
    freq: u32,
    dmanum: c_int,
    channel: [Chan; 2],
}

extern "C" {
    fn ws2811_init(w: *mut Ws) -> c_int;
    fn ws2811_fini(w: *mut Ws);
    fn ws2811_render(w: *mut Ws) -> c_int;
    fn ws2811_wait(w: *mut Ws) -> c_int;
}

pub struct Strip(Box<Ws>);

impl Strip {
    /// GPIO 21 (PCM), DMA 10, 46 LEDs, GRB.
    pub fn new(brightness: u8) -> Result<Strip, String> {
        let ch = |count, gpio| Chan {
            gpionum: gpio,
            invert: 0,
            count,
            strip_type: 0x0008_1000, // WS2811_STRIP_GRB
            leds: std::ptr::null_mut(),
            brightness,
            wshift: 0,
            rshift: 0,
            gshift: 0,
            bshift: 0,
            gamma: std::ptr::null_mut(),
        };
        let mut w = Box::new(Ws {
            render_wait_time: 0,
            device: std::ptr::null_mut(),
            rpi_hw: std::ptr::null(),
            freq: 800_000,
            dmanum: 10,
            channel: [ch(STRIP_LEDS as c_int, 21), ch(0, 0)],
        });
        // SAFETY: w is a valid, zero-initialised ws2811_t mirror.
        match unsafe { ws2811_init(&mut *w) } {
            0 => {
                LIVE.fetch_add(1, Relaxed);
                Ok(Strip(w))
            }
            r => Err(format!("ws2811_init failed ({r})")),
        }
    }
    pub fn set(&mut self, i: usize, rgb: u32) {
        // SAFETY: leds has STRIP_LEDS entries after init.
        unsafe { *self.0.channel[0].leds.add(i) = rgb }
    }
    pub fn fill(&mut self, rgb: u32) {
        (0..STRIP_LEDS).for_each(|i| self.set(i, rgb));
    }
    pub fn show(&mut self) {
        // SAFETY: initialised device.
        unsafe {
            ws2811_render(&mut *self.0);
            ws2811_wait(&mut *self.0);
        }
    }
}

impl Drop for Strip {
    fn drop(&mut self) {
        self.fill(0);
        self.show();
        // SAFETY: matches the successful init.
        unsafe { ws2811_fini(&mut *self.0) }
        LIVE.fetch_sub(1, Relaxed);
    }
}
