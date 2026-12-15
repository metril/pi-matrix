//! rpi_ws281x driver: GPIO 21 (PCM), DMA 10, 46 LEDs, GRB.
use super::Strip;
use crate::render::STRIP_LEDS;
use std::os::raw::{c_int, c_void};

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

pub struct Ws281xStrip(Box<Ws>);

// SAFETY: the struct holds pointers into library-owned memory that only this value
// touches, and the engine moves it into its single render thread.
unsafe impl Send for Ws281xStrip {}

impl Ws281xStrip {
    pub fn new() -> Result<Self, String> {
        let ch = |count, gpio| Chan {
            gpionum: gpio,
            invert: 0,
            count,
            strip_type: 0x0008_1000, // WS2811_STRIP_GRB
            leds: std::ptr::null_mut(),
            brightness: 255,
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
            0 => Ok(Self(w)),
            r => Err(format!("ws2811_init failed ({r})")),
        }
    }

    fn render(&mut self, px: &[[u8; 3]; STRIP_LEDS], brightness: u8) {
        self.0.channel[0].brightness = brightness;
        for (i, p) in px.iter().enumerate() {
            let v = (u32::from(p[0]) << 16) | (u32::from(p[1]) << 8) | u32::from(p[2]);
            // SAFETY: leds has STRIP_LEDS entries after a successful init.
            unsafe { *self.0.channel[0].leds.add(i) = v };
        }
        // SAFETY: initialised device.
        unsafe {
            ws2811_render(&mut *self.0);
            ws2811_wait(&mut *self.0);
        }
    }
}

impl Strip for Ws281xStrip {
    fn show(&mut self, px: &[[u8; 3]; STRIP_LEDS], brightness: u8) {
        self.render(px, brightness);
    }

    fn off(&mut self) {
        self.render(&[[0; 3]; STRIP_LEDS], 0);
    }
}

impl Drop for Ws281xStrip {
    fn drop(&mut self) {
        self.off();
        // SAFETY: matches the successful init.
        unsafe { ws2811_fini(&mut *self.0) }
    }
}
