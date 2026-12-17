//! hzeller rpi-rgb-led-matrix driver over its C API.
use super::{fan_io::gpio_chip, tuning::PanelTuning, Panel, PanelOutput};
use crate::curve::build_lut;
use crate::render::{Frame, PANEL_H, PANEL_W};
use gpiocdev::line::Value;
use std::os::raw::{c_char, c_int, c_void};
use std::time::Duration;

#[repr(C, align(8))]
struct Opts([u8; 1024]); // zeroed = library defaults; oversized so we need not mirror the struct

extern "C" {
    fn led_matrix_create_from_options_const_argv(
        o: *mut Opts,
        argc: c_int,
        argv: *mut *mut c_char,
    ) -> *mut c_void;
    fn led_matrix_delete(m: *mut c_void);
    fn led_matrix_set_brightness(m: *mut c_void, b: u8);
    fn pim_set_fm6126_regs(r12: u16, r13: u16, keep: u32);
    fn pim_request_panel_reinit();
    fn pim_set_luminance_correct(m: *mut c_void, on: bool);
    fn pim_set_lut(lut768: *const u16);
    fn led_matrix_get_canvas(m: *mut c_void) -> *mut c_void;
    fn led_matrix_create_offscreen_canvas(m: *mut c_void) -> *mut c_void;
    fn led_matrix_swap_on_vsync(m: *mut c_void, c: *mut c_void) -> *mut c_void;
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

/// Shifter output enable (chain 3 R2 in `regular`): masked out of the FM6126A init
/// (startup and every reinit, which would turn off fans, tach and strip) and held high.
const SHIFTER_OE_GPIO: u32 = 26;
/// HUB75 OE; high = LEDs off.
const HUB75_OE_GPIO: u32 = 18;

fn outputs_high(gpios: &[u32], consumer: &str) -> Result<gpiocdev::Request, String> {
    let chip = gpio_chip().ok_or("no bcm2711 gpio chip")?;
    let mut b = gpiocdev::Request::builder();
    b.on_chip(&chip).with_consumer(consumer);
    for &g in gpios {
        b.with_line(g).as_output(Value::Active);
    }
    b.request().map_err(|e| format!("gpio {gpios:?}: {e}"))
}

pub struct HzellerPanel {
    m: *mut c_void,
    canvas: *mut c_void,
    buf: Vec<u8>,
    last_out: Option<PanelOutput>,
    _oe: gpiocdev::Request,
}

// SAFETY: the raw pointers are only dereferenced through &mut self, and the engine
// moves the panel into its single render thread, so no two threads touch them.
unsafe impl Send for HzellerPanel {}

impl HzellerPanel {
    pub fn new(t: &PanelTuning) -> Result<Self, String> {
        Self::with_extra_flags(t, &[])
    }

    /// As `new`, plus raw `--led-*` flags (used by the sweep tool).
    pub fn with_extra_flags(t: &PanelTuning, extra: &[String]) -> Result<Self, String> {
        let mut flags = t.flags();
        flags.extend_from_slice(extra);
        let mut args: Vec<std::ffi::CString> = std::iter::once("pi-matrix".to_string())
            .chain(flags)
            .filter_map(|s| std::ffi::CString::new(s).ok())
            .collect();
        let mut ptrs: Vec<*mut c_char> =
            args.iter_mut().map(|a| a.as_ptr() as *mut c_char).collect();
        let mut o = Opts([0; 1024]);
        // SAFETY: plain stores to library globals before the matrix exists.
        unsafe { pim_set_fm6126_regs(t.reg12, t.reg13, 1 << SHIFTER_OE_GPIO) };
        // SAFETY: argv outlives the call; the library only reads it.
        let m = unsafe {
            led_matrix_create_from_options_const_argv(
                &mut o,
                ptrs.len() as c_int,
                ptrs.as_mut_ptr(),
            )
        };
        if m.is_null() {
            return Err("panel init failed (root? snd_bcm2835 loaded? bad --led-* flag?)".into());
        }
        // SAFETY: m is valid until led_matrix_delete.
        let canvas = unsafe {
            pim_set_luminance_correct(m, false);
            led_matrix_set_brightness(m, 100);
            led_matrix_create_offscreen_canvas(m)
        };
        if canvas.is_null() {
            // SAFETY: m is valid and not used afterwards.
            unsafe { led_matrix_delete(m) };
            return Err("offscreen canvas creation failed".into());
        }
        let oe = match outputs_high(&[SHIFTER_OE_GPIO], "pi-matrix-shifter-oe") {
            Ok(r) => r,
            Err(e) => {
                // SAFETY: m is valid and not used afterwards.
                unsafe { led_matrix_delete(m) };
                return Err(e);
            }
        };
        Ok(Self {
            m,
            canvas,
            buf: vec![0; PANEL_W * PANEL_H * 3],
            last_out: None,
            _oe: oe,
        })
    }

    fn swap(&mut self) {
        // SAFETY: m and canvas are valid; used from the owning thread only.
        self.canvas = unsafe { led_matrix_swap_on_vsync(self.m, self.canvas) };
    }
}

impl Panel for HzellerPanel {
    fn show(&mut self, f: &Frame, o: &PanelOutput) {
        if self.last_out != Some(*o) {
            let lut = build_lut(o.curve, o.gamma, o.brightness, o.wb);
            // SAFETY: lut is 3 x 256 contiguous u16; the library copies it.
            unsafe { pim_set_lut(lut.as_ptr().cast()) };
            self.last_out = Some(*o);
        }
        for (dst, px) in self.buf.chunks_exact_mut(3).zip(&f.px) {
            dst.copy_from_slice(px);
        }
        // SAFETY: buf holds PANEL_W * PANEL_H RGB pixels; canvas is valid.
        unsafe {
            set_image(
                self.canvas,
                0,
                0,
                self.buf.as_ptr(),
                self.buf.len(),
                PANEL_W as c_int,
                PANEL_H as c_int,
                0,
            );
        }
        self.swap();
    }

    fn reinit(&mut self) {
        // SAFETY: only sets an atomic flag the refresh thread polls.
        unsafe { pim_request_panel_reinit() };
    }

    fn off(&mut self) {
        // SAFETY: canvas is valid.
        unsafe { led_canvas_clear(self.canvas) };
        self.swap();
    }
}

impl Drop for HzellerPanel {
    fn drop(&mut self) {
        self.off();
        self.off();
        // SAFETY: valid handles, never used again.
        unsafe {
            led_canvas_clear(led_matrix_get_canvas(self.m));
            led_matrix_delete(self.m);
        }
    }
}

pub fn panels_off() -> Result<(), String> {
    // Both lines: GPIO 26 (shifter OE) is released when the app dies, so hold it too.
    let _req = outputs_high(&[SHIFTER_OE_GPIO, HUB75_OE_GPIO], "pi-matrix-panels-off")?;
    std::thread::sleep(Duration::from_millis(100));
    Ok(())
}
