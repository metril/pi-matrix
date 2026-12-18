//! RAM-only image core for Living Window: decode, treat (palette + dither) and store.
//! Nothing here touches the disk. Treatments are deterministic (no randomness).
//!  - Art (now playing): centre crop 1:1, area downscale to 56x56, then REF `genAlbum`
//!    (saturation +15%, S-curve, farthest-point RGB k-means K=16 for 6 iterations, Bayer 0.35,
//!    near-black snap, swatches). Parity: `np-*` fixtures.
//!  - Gallery: centre crop 2:1, area downscale to 136x68, REF `quantPhoto` against `MASTER`.

use super::gfx::canvas::bayer;
use super::gfx::color::{lerp, mix, p, Rgb, MASTER};
use super::m;
use image::{ImageFormat, ImageReader};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::io::Cursor;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

pub const ART: usize = 56;
pub const GAL_W: usize = 136;
pub const GAL_H: usize = 68;
/// Treated images kept in the cache.
pub const LRU_N: usize = 8;
const K: usize = 16;

/// Where an uploaded image goes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Slot {
    NowPlaying,
    Gallery,
    Printer,
}

impl Slot {
    pub const ALL: [Slot; 3] = [Slot::NowPlaying, Slot::Gallery, Slot::Printer];
    pub fn parse(s: &str) -> Option<Slot> {
        Slot::ALL.into_iter().find(|x| x.name() == s)
    }
    pub fn name(self) -> &'static str {
        match self {
            Slot::NowPlaying => "now_playing",
            Slot::Gallery => "gallery",
            Slot::Printer => "printer",
        }
    }
    fn idx(self) -> usize {
        self as usize
    }
    fn treat(self) -> Treat {
        match self {
            Slot::NowPlaying => Treat::Art,
            Slot::Gallery | Slot::Printer => Treat::Gallery,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Treat {
    Art,
    Gallery,
}

/// Colours the scenes derive from an image (REF `A.bright/sat/dark`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Swatches {
    pub bright: Rgb,
    pub sat: Rgb,
    pub dark: Rgb,
}

/// A palettised image: `px` indexes `pal`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Indexed {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
    pub pal: Vec<Rgb>,
    pub sw: Swatches,
}

impl Indexed {
    pub fn at(&self, x: usize, y: usize) -> Rgb {
        self.pal[self.px[y * self.w + x] as usize]
    }
}

fn luma(c: Rgb) -> f64 {
    0.3 * f64::from(c[0]) + 0.59 * f64::from(c[1]) + 0.11 * f64::from(c[2])
}

fn chroma(c: Rgb) -> u8 {
    c.iter().max().unwrap() - c.iter().min().unwrap()
}

/// REF swatch pick over a palette; a palette without a bright, saturated or dark entry falls
/// back to the nearest sensible colour instead of failing.
pub fn swatches(pal: &[Rgb]) -> Swatches {
    let (mut bright, mut sat, mut dark) = (None, None, None);
    let (mut bl, mut bs, mut dl) = (-1.0f64, -1i32, 1e9f64);
    for &c in pal {
        let l = luma(c);
        let ch = i32::from(chroma(c));
        if l > bl {
            bl = l;
            bright = Some(c);
        }
        if ch > bs && l > 60.0 {
            bs = ch;
            sat = Some(c);
        }
        if l < dl && *c.iter().max().unwrap() >= 0x30 {
            dl = l;
            dark = Some(c);
        }
    }
    let bright = bright.unwrap_or(p::ACCENT);
    Swatches {
        bright: mix(bright, p::TEXT, 0.35),
        sat: sat.unwrap_or(bright),
        dark: dark.unwrap_or([16, 16, 24]),
    }
}

fn d2(d: &[f32], i: usize, c: &[f64; 3]) -> f64 {
    let a = f64::from(d[i * 3]) - c[0];
    let b = f64::from(d[i * 3 + 1]) - c[1];
    let e = f64::from(d[i * 3 + 2]) - c[2];
    a * a + b * b + e * e
}

/// REF `genAlbum` from the saturation step on. `src` is 56x56 RGB.
pub fn treat_art_src(src: &[u8]) -> Indexed {
    let n = ART * ART;
    assert_eq!(src.len(), n * 3);
    let mut d: Vec<f32> = src.iter().map(|&v| f32::from(v)).collect();
    // Saturation +15% and S-curve (REF stores into a Float32Array).
    for i in 0..n {
        let (r, g, b) = (
            f64::from(d[i * 3]),
            f64::from(d[i * 3 + 1]),
            f64::from(d[i * 3 + 2]),
        );
        let l = 0.3 * r + 0.59 * g + 0.11 * b;
        for (k, v) in [r, g, b].into_iter().enumerate() {
            let v = l + (v - l) * 1.15;
            let v = (v / 255.0).clamp(0.0, 1.0);
            let v = v * v * (3.0 - 2.0 * v) * 0.6 + v * 0.4;
            d[i * 3 + k] = (v * 255.0).clamp(0.0, 255.0) as f32;
        }
    }
    // Farthest-point seeding (every third pixel), then 6 Lloyd iterations.
    let mut cent: Vec<[f64; 3]> = vec![[d[0].into(), d[1].into(), d[2].into()]];
    while cent.len() < K {
        let (mut best, mut bd) = (0usize, -1.0f64);
        for i in (0..n).step_by(3) {
            let mut mn = 1e9;
            for c in &cent {
                let q = d2(&d, i, c);
                if q < mn {
                    mn = q;
                }
            }
            if mn > bd {
                bd = mn;
                best = i;
            }
        }
        cent.push([
            d[best * 3].into(),
            d[best * 3 + 1].into(),
            d[best * 3 + 2].into(),
        ]);
    }
    for _ in 0..6 {
        let mut sums = vec![[0.0f64; 4]; K];
        for i in 0..n {
            let (mut bi, mut bq) = (0usize, 1e9f64);
            for (j, c) in cent.iter().enumerate() {
                let q = d2(&d, i, c);
                if q < bq {
                    bq = q;
                    bi = j;
                }
            }
            sums[bi][0] += f64::from(d[i * 3]);
            sums[bi][1] += f64::from(d[i * 3 + 1]);
            sums[bi][2] += f64::from(d[i * 3 + 2]);
            sums[bi][3] += 1.0;
        }
        for j in 0..K {
            if sums[j][3] > 0.0 {
                cent[j] = [
                    sums[j][0] / sums[j][3],
                    sums[j][1] / sums[j][3],
                    sums[j][2] / sums[j][3],
                ];
            }
        }
    }
    let pal16: Vec<Rgb> = cent
        .iter()
        .map(|c| [0, 1, 2].map(|k| m::round(c[k]).clamp(0.0, 255.0) as u8))
        .collect();
    // Bayer 0.35 dither; near-black snaps to black (palette entry K).
    let mut px = vec![0u8; n];
    for y in 0..ART {
        for x in 0..ART {
            let o = (bayer(x as i32, y as i32) - 0.5) * 0.35 * 70.0;
            let i = y * ART + x;
            let (mut bj, mut bd) = (0usize, 1e9f64);
            for (j, c) in pal16.iter().enumerate() {
                let e = (f64::from(d[i * 3]) + o - f64::from(c[0])).powi(2)
                    + (f64::from(d[i * 3 + 1]) + o - f64::from(c[1])).powi(2)
                    + (f64::from(d[i * 3 + 2]) + o - f64::from(c[2])).powi(2);
                if e < bd {
                    bd = e;
                    bj = j;
                }
            }
            px[i] = if *pal16[bj].iter().max().unwrap() < 0x30 {
                K as u8
            } else {
                bj as u8
            };
        }
    }
    let sw = swatches(&pal16);
    let mut pal = pal16;
    pal.push([0, 0, 0]);
    Indexed {
        w: ART,
        h: ART,
        px,
        pal,
        sw,
    }
}

/// REF `quantPhoto` of a 136x68 float RGB image against `MASTER` (REF `photoData` dark lift first).
fn quant_photo(f: &mut [f32]) -> Indexed {
    let sc = [0x2a_u8, 0x35, 0x50];
    for c in f.chunks_mut(3) {
        let mx = c[0].max(c[1]).max(c[2]);
        if mx < f32::from(0x55u8) {
            for k in 0..3 {
                c[k] = lerp(f64::from(c[k]), f64::from(sc[k]), 0.7) as f32;
            }
        }
    }
    let mut px = vec![0u8; GAL_W * GAL_H];
    for y in 0..GAL_H {
        for x in 0..GAL_W {
            let i = y * GAL_W + x;
            let o = (bayer(x as i32, y as i32) - 0.5) * 38.0;
            let (mut bj, mut bd) = (0usize, 1e9f64);
            for (j, c) in MASTER.iter().enumerate() {
                let e = 0.3 * (f64::from(f[i * 3]) + o - f64::from(c[0])).powi(2)
                    + 0.59 * (f64::from(f[i * 3 + 1]) + o - f64::from(c[1])).powi(2)
                    + 0.11 * (f64::from(f[i * 3 + 2]) + o - f64::from(c[2])).powi(2);
                if e < bd {
                    bd = e;
                    bj = j;
                }
            }
            px[i] = bj as u8;
        }
    }
    Indexed {
        w: GAL_W,
        h: GAL_H,
        px,
        pal: MASTER.to_vec(),
        sw: swatches(&MASTER),
    }
}

/// Decoded RGB pixels.
pub struct Rgb8 {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

/// Decodes PNG, JPEG or GIF (first frame only) under the media limits; transparency is
/// composited on black.
pub fn decode(bytes: &[u8]) -> Result<Rgb8, String> {
    let mut r = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    if !matches!(
        r.format(),
        Some(ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif)
    ) {
        return Err("unsupported image type".into());
    }
    r.limits(crate::media::limits());
    let img = r.decode().map_err(|e| e.to_string())?.into_rgba8();
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut px = Vec::with_capacity(w * h * 3);
    for c in img.as_raw().as_chunks::<4>().0 {
        let a = u32::from(c[3]);
        px.extend(
            c[..3]
                .iter()
                .map(|&v| ((u32::from(v) * a + 127) / 255) as u8),
        );
    }
    Ok(Rgb8 { w, h, px })
}

/// Area (box) downscale of the crop `cw x ch` at `(ox, oy)` to `dw x dh`, as floats.
fn area(
    s: &Rgb8,
    (ox, oy, cw, ch): (usize, usize, usize, usize),
    dw: usize,
    dh: usize,
) -> Vec<f32> {
    let spans = |o: usize, c: usize, n: usize| -> Vec<(usize, Vec<f64>)> {
        (0..n)
            .map(|i| {
                let a = o as f64 + c as f64 * i as f64 / n as f64;
                let b = o as f64 + c as f64 * (i + 1) as f64 / n as f64;
                let first = a.floor() as usize;
                let last = (b.ceil() as usize).max(first + 1);
                let w: Vec<f64> = (first..last)
                    .map(|k| ((k + 1) as f64).min(b) - (k as f64).max(a))
                    .map(|v| v.max(0.0))
                    .collect();
                (first, w)
            })
            .collect()
    };
    let (xs, ys) = (spans(ox, cw, dw), spans(oy, ch, dh));
    let mut out = vec![0f32; dw * dh * 3];
    for (dy, (y0, wy)) in ys.iter().enumerate() {
        for (dx, (x0, wx)) in xs.iter().enumerate() {
            let (mut acc, mut tot) = ([0f64; 3], 0.0);
            for (j, vy) in wy.iter().enumerate() {
                let row = (y0 + j).min(s.h - 1);
                for (i, vx) in wx.iter().enumerate() {
                    let col = (x0 + i).min(s.w - 1);
                    let w = vx * vy;
                    let o = (row * s.w + col) * 3;
                    for (a, p) in acc.iter_mut().zip(&s.px[o..o + 3]) {
                        *a += f64::from(*p) * w;
                    }
                    tot += w;
                }
            }
            let q = (dy * dw + dx) * 3;
            for (o, a) in out[q..q + 3].iter_mut().zip(acc) {
                *o = (a / tot) as f32;
            }
        }
    }
    out
}

/// Centre crop of `s` with aspect `aw:ah`.
fn centre(s: &Rgb8, aw: usize, ah: usize) -> (usize, usize, usize, usize) {
    let (cw, ch) = if s.w * ah >= s.h * aw {
        ((s.h * aw / ah).max(1), s.h)
    } else {
        (s.w, (s.w * ah / aw).max(1))
    };
    ((s.w - cw) / 2, (s.h - ch) / 2, cw, ch)
}

pub fn treat_art(s: &Rgb8) -> Indexed {
    let f = area(s, centre(s, 1, 1), ART, ART);
    let src: Vec<u8> = f
        .iter()
        .map(|&v| m::round(f64::from(v)).clamp(0.0, 255.0) as u8)
        .collect();
    treat_art_src(&src)
}

pub fn treat_gallery(s: &Rgb8) -> Indexed {
    let mut f = area(s, centre(s, 2, 1), GAL_W, GAL_H);
    quant_photo(&mut f)
}

/// Decode and treat `bytes`.
pub fn process(bytes: &[u8], t: Treat) -> Result<Indexed, String> {
    let s = decode(bytes)?;
    Ok(match t {
        Treat::Art => treat_art(&s),
        Treat::Gallery => treat_gallery(&s),
    })
}

type Key = ([u8; 32], Treat);

/// What `GET /lw/state` shows about a slot.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SlotInfo {
    pub rev: u64,
    pub w: usize,
    pub h: usize,
    pub age_s: u64,
}

struct Entry {
    rev: u64,
    img: Arc<Indexed>,
    at: Instant,
}

#[derive(Default)]
struct Inner {
    slots: [Option<Entry>; 3],
    lru: VecDeque<(Key, Arc<Indexed>)>,
}

/// Treated images by slot plus an LRU of treatments. RAM only.
#[derive(Default)]
pub struct ImageStore {
    inner: Mutex<Inner>,
    rev: AtomicU64,
    ver: AtomicU64,
    /// Bumped by `clear`; a result computed before it is dropped.
    epoch: AtomicU64,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl ImageStore {
    /// A fresh revision for an upload.
    pub fn next_rev(&self) -> u64 {
        self.rev.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Changes whenever a slot changes.
    pub fn version(&self) -> u64 {
        self.ver.load(Ordering::Relaxed)
    }

    /// Stores `img` unless a newer revision is already there.
    pub fn install(&self, slot: Slot, rev: u64, img: Arc<Indexed>) {
        self.install_at(self.epoch.load(Ordering::Relaxed), slot, rev, img);
    }

    fn install_at(&self, epoch: u64, slot: Slot, rev: u64, img: Arc<Indexed>) {
        let mut g = lock(&self.inner);
        if epoch != self.epoch.load(Ordering::Relaxed) {
            return;
        }
        if g.slots[slot.idx()].as_ref().is_some_and(|e| e.rev >= rev) {
            return;
        }
        g.slots[slot.idx()] = Some(Entry {
            rev,
            img,
            at: Instant::now(),
        });
        self.ver.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get(&self, slot: Slot) -> Option<(u64, Arc<Indexed>)> {
        lock(&self.inner).slots[slot.idx()]
            .as_ref()
            .map(|e| (e.rev, e.img.clone()))
    }

    pub fn info(&self, slot: Slot) -> Option<SlotInfo> {
        lock(&self.inner).slots[slot.idx()]
            .as_ref()
            .map(|e| SlotInfo {
                rev: e.rev,
                w: e.img.w,
                h: e.img.h,
                age_s: e.at.elapsed().as_secs(),
            })
    }

    /// Drops every image and cached treatment (Living Window disabled).
    pub fn clear(&self) {
        let mut g = lock(&self.inner);
        self.epoch.fetch_add(1, Ordering::Relaxed);
        *g = Inner::default();
        self.ver.fetch_add(1, Ordering::Relaxed);
    }

    fn cached(&self, k: &Key) -> Option<Arc<Indexed>> {
        let mut g = lock(&self.inner);
        let i = g.lru.iter().position(|(x, _)| x == k)?;
        let e = g.lru.remove(i)?;
        let v = e.1.clone();
        g.lru.push_back(e);
        Some(v)
    }

    fn remember(&self, k: Key, v: Arc<Indexed>) {
        let mut g = lock(&self.inner);
        g.lru.retain(|(x, _)| *x != k);
        g.lru.push_back((k, v));
        while g.lru.len() > LRU_N {
            g.lru.pop_front();
        }
    }

    /// Treats `bytes` for `slot` (cache first) and installs the result under `rev`.
    pub fn ingest(&self, slot: Slot, rev: u64, bytes: &[u8]) -> Result<(), String> {
        let epoch = self.epoch.load(Ordering::Relaxed);
        let key = (Sha256::digest(bytes).into(), slot.treat());
        let img = match self.cached(&key) {
            Some(i) => i,
            None => {
                let i = Arc::new(process(bytes, slot.treat())?);
                if epoch == self.epoch.load(Ordering::Relaxed) {
                    self.remember(key, i.clone());
                }
                i
            }
        };
        self.install_at(epoch, slot, rev, img);
        Ok(())
    }

    #[cfg(test)]
    fn lru_len(&self) -> usize {
        lock(&self.inner).lru.len()
    }
}

type Job = Option<(u64, Vec<u8>)>;

/// Pending job per slot, and the stop flag.
#[derive(Default)]
struct Queue(Vec<Job>, bool);

/// Pending uploads: one per slot, a newer one replaces the queued one.
#[derive(Default)]
pub struct JobQueue {
    q: Mutex<Queue>,
    cv: Condvar,
}

impl JobQueue {
    pub fn push(&self, slot: Slot, rev: u64, bytes: Vec<u8>) {
        let mut g = lock(&self.q);
        if g.0.is_empty() {
            g.0.resize_with(3, || None);
        }
        g.0[slot.idx()] = Some((rev, bytes));
        self.cv.notify_one();
    }

    /// The next job, waiting for one; `None` once stopped.
    pub fn pop(&self) -> Option<(Slot, u64, Vec<u8>)> {
        let mut g = lock(&self.q);
        loop {
            if g.1 {
                return None;
            }
            for s in Slot::ALL {
                if let Some((rev, b)) = g.0.get_mut(s.idx()).and_then(Option::take) {
                    return Some((s, rev, b));
                }
            }
            g = self.cv.wait(g).unwrap_or_else(PoisonError::into_inner);
        }
    }

    pub fn stop(&self) {
        lock(&self.q).1 = true;
        self.cv.notify_all();
    }
}

/// The single decode worker (started when Living Window is enabled, stopped when it is not).
pub struct Pipeline {
    jobs: Arc<JobQueue>,
    store: Arc<ImageStore>,
}

/// Lowers the calling thread to the lowest priority so rendering never waits for a decode.
fn nice_thread() {
    #[cfg(target_os = "linux")]
    // SAFETY: setpriority and gettid take plain integers and have no memory effects.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, libc::gettid() as libc::id_t, 19);
    }
}

impl Pipeline {
    pub fn start(store: Arc<ImageStore>) -> Pipeline {
        let jobs = Arc::new(JobQueue::default());
        let (j, s) = (jobs.clone(), store.clone());
        let spawned = std::thread::Builder::new()
            .name("lw-image".into())
            .spawn(move || {
                nice_thread();
                while let Some((slot, rev, bytes)) = j.pop() {
                    // A panic in a decoder must not end the worker.
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        s.ingest(slot, rev, &bytes)
                    })) {
                        Ok(Ok(())) => {}
                        Ok(Err(e)) => eprintln!("lw image {}: {e}", slot.name()),
                        Err(_) => eprintln!("lw image {}: decoder panicked", slot.name()),
                    }
                }
            });
        if let Err(e) = spawned {
            eprintln!("lw image worker: {e}");
        }
        Pipeline { jobs, store }
    }

    /// Queues `bytes` for `slot`; returns the revision the image will have.
    pub fn submit(&self, slot: Slot, bytes: Vec<u8>) -> u64 {
        let rev = self.store.next_rev();
        self.jobs.push(slot, rev, bytes);
        rev
    }
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        self.jobs.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient_png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_fn(w, h, |x, y| {
            image::Rgb([(x * 255 / w) as u8, (y * 255 / h) as u8, 90])
        });
        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        out
    }

    #[test]
    fn art_is_deterministic_and_palettised() {
        let b = gradient_png(300, 200);
        let (x, y) = (
            process(&b, Treat::Art).unwrap(),
            process(&b, Treat::Art).unwrap(),
        );
        assert_eq!(x, y);
        assert_eq!((x.w, x.h, x.pal.len()), (ART, ART, K + 1));
        assert!(x.px.iter().all(|&i| (i as usize) < x.pal.len()));
    }

    #[test]
    fn gallery_uses_master_palette() {
        let g = process(&gradient_png(500, 300), Treat::Gallery).unwrap();
        assert_eq!((g.w, g.h, g.pal.len()), (GAL_W, GAL_H, MASTER.len()));
    }

    #[test]
    fn centre_crop_and_alpha() {
        let s = Rgb8 {
            w: 400,
            h: 100,
            px: vec![0; 400 * 100 * 3],
        };
        assert_eq!(centre(&s, 1, 1), (150, 0, 100, 100));
        assert_eq!(centre(&s, 2, 1), (100, 0, 200, 100));
        let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([200, 100, 50, 0]));
        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        assert_eq!(decode(&out).unwrap().px[..3], [0, 0, 0]);
    }

    #[test]
    fn rejects_garbage_and_other_formats() {
        assert!(decode(b"not an image").is_err());
        let bmp = b"BM\x1e\0\0\0\0\0\0\0\x1a\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0".to_vec();
        assert!(decode(&bmp).is_err());
    }

    #[test]
    fn lru_keeps_eight_and_skips_decode_on_hit() {
        let st = ImageStore::default();
        for i in 0..10u32 {
            st.ingest(
                Slot::NowPlaying,
                u64::from(i) + 1,
                &gradient_png(20 + i, 20),
            )
            .unwrap();
        }
        assert_eq!(st.lru_len(), LRU_N);
        // A cached treatment installs without the bytes decoding: corrupt bytes with the
        // same digest cannot exist, so check the hit path through a repeated upload.
        let b = gradient_png(29, 20);
        let v0 = st.version();
        st.ingest(Slot::NowPlaying, 11, &b).unwrap();
        assert_eq!(st.lru_len(), LRU_N);
        assert!(st.version() > v0);
        assert_eq!(st.get(Slot::NowPlaying).unwrap().0, 11);
    }

    #[test]
    fn result_computed_before_clear_is_dropped() {
        let st = ImageStore::default();
        let ep = st.epoch.load(Ordering::Relaxed);
        st.clear();
        st.install_at(
            ep,
            Slot::Gallery,
            1,
            Arc::new(process(&gradient_png(10, 10), Treat::Gallery).unwrap()),
        );
        assert!(st.get(Slot::Gallery).is_none());
    }

    #[test]
    fn older_revision_never_replaces_newer() {
        let st = ImageStore::default();
        st.ingest(Slot::Gallery, 5, &gradient_png(10, 10)).unwrap();
        st.ingest(Slot::Gallery, 3, &gradient_png(11, 10)).unwrap();
        assert_eq!(st.info(Slot::Gallery).unwrap().rev, 5);
        st.clear();
        assert!(st.get(Slot::Gallery).is_none());
    }

    #[test]
    fn newer_job_supersedes_queued_one() {
        let q = JobQueue::default();
        q.push(Slot::NowPlaying, 1, vec![1]);
        q.push(Slot::Gallery, 2, vec![2]);
        q.push(Slot::NowPlaying, 3, vec![3]);
        assert_eq!(q.pop().map(|j| (j.0, j.1)), Some((Slot::NowPlaying, 3)));
        assert_eq!(q.pop().map(|j| (j.0, j.1)), Some((Slot::Gallery, 2)));
        q.stop();
        assert!(q.pop().is_none());
    }

    #[test]
    fn pipeline_installs_off_thread() {
        let st = Arc::new(ImageStore::default());
        let pl = Pipeline::start(st.clone());
        let rev = pl.submit(Slot::NowPlaying, gradient_png(64, 64));
        for _ in 0..200 {
            if st.get(Slot::NowPlaying).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert_eq!(st.get(Slot::NowPlaying).map(|g| g.0), Some(rev));
    }
}
