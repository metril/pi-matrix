//! Uploaded images: validated, downscaled, stored on disk, decoded by a background worker.

use crate::models::FieldError;
use crate::settings::write_json_atomic;
use image::codecs::gif::{GifDecoder, GifEncoder, Repeat};
use image::imageops::{self, FilterType};
use image::{AnimationDecoder, Delay, Frame, ImageDecoder, ImageFormat, Limits, RgbaImage};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::io::{self, Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use thiserror::Error;
use utoipa::ToSchema;

const INDEX: &str = "index.json";
pub const MAX_UPLOAD: usize = 4 << 20;
pub const MAX_SOURCE_DIM: u32 = 4096;
pub const MAX_FRAMES: usize = 128;
pub const MAX_ALLOC: u64 = 64 << 20;
/// Most pixels (width x height x frames) a source may decode to.
pub const MAX_PIXELS: u64 = 32_000_000;
pub const PANEL_W: u32 = 128;
pub const PANEL_H: u32 = 64;
pub const MAX_TEMPORARY: usize = 8;
pub const CACHE_BYTES: usize = 64 << 20;

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct MediaInfo {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub frames: u32,
    pub bytes: u64,
    pub animated: bool,
    pub temporary: bool,
}

impl MediaInfo {
    pub(crate) fn ext(&self) -> &'static str {
        if self.animated {
            "gif"
        } else {
            "png"
        }
    }
}

/// Free space that persistent uploads must leave on the data volume.
pub const SPACE_RESERVE: u64 = 64 << 20;

/// Hard cap on the re-encoded media a restore may hold in memory.
const MAX_RESTORE_MEDIA: u64 = 128 << 20;

/// Free bytes on the volume holding `path`; `None` when it cannot be read.
pub fn free_space(path: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: zeroed statvfs is a valid out-buffer; c is NUL-terminated.
    let mut v: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(c.as_ptr(), &mut v) } != 0 {
        return None;
    }
    // Both are u64 on the 64-bit Linux targets we build for.
    let (avail, frsize): (u64, u64) = (v.f_bavail, v.f_frsize);
    Some(avail.saturating_mul(frsize))
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum MediaError {
    #[error("{0}")]
    Invalid(FieldError),
    #[error("upload too large")]
    TooLarge,
    #[error("media storage full")]
    Full,
    #[error("not found")]
    NotFound,
    #[error("cannot persist media: {0}")]
    Io(String),
}

fn bad(msg: &str) -> MediaError {
    MediaError::Invalid(FieldError::new("body", msg))
}

fn io_err(e: io::Error) -> MediaError {
    if e.kind() == io::ErrorKind::StorageFull || e.raw_os_error() == Some(28) {
        return MediaError::Full;
    }
    MediaError::Io(e.to_string())
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Decoded frames with their display time in ms.
pub struct Decoded {
    pub frames: Vec<(RgbaImage, u32)>,
    pub total_ms: u32,
}

impl Decoded {
    fn new(frames: Vec<(RgbaImage, u32)>) -> Self {
        let total_ms = frames.iter().map(|f| f.1).sum();
        Self { frames, total_ms }
    }

    pub fn frame_at(&self, t_ms: u64) -> &RgbaImage {
        if self.frames.len() == 1 || self.total_ms == 0 {
            return &self.frames[0].0;
        }
        let mut t = (t_ms % u64::from(self.total_ms)) as u32;
        for (img, d) in &self.frames {
            if t < *d {
                return img;
            }
            t -= d;
        }
        &self.frames[0].0
    }

    fn size(&self) -> usize {
        self.frames
            .iter()
            .map(|(i, _)| i.as_raw().len())
            .sum::<usize>()
            .max(1)
    }
}

pub(crate) fn limits() -> Limits {
    let mut l = Limits::default();
    l.max_image_width = Some(MAX_SOURCE_DIM);
    l.max_image_height = Some(MAX_SOURCE_DIM);
    l.max_alloc = Some(MAX_ALLOC);
    l
}

fn fit(w: u32, h: u32) -> (u32, u32) {
    if w <= PANEL_W && h <= PANEL_H {
        (w, h)
    } else if u64::from(w) * u64::from(PANEL_H) >= u64::from(h) * u64::from(PANEL_W) {
        let nh = (u64::from(h) * u64::from(PANEL_W) * 2 + u64::from(w)) / (2 * u64::from(w));
        (PANEL_W, (nh as u32).max(1))
    } else {
        let nw = (u64::from(w) * u64::from(PANEL_H) * 2 + u64::from(h)) / (2 * u64::from(h));
        ((nw as u32).max(1), PANEL_H)
    }
}

fn shrink(img: RgbaImage) -> RgbaImage {
    let (w, h) = fit(img.width(), img.height());
    if (w, h) == (img.width(), img.height()) {
        img
    } else {
        imageops::resize(&img, w, h, FilterType::Triangle)
    }
}

/// Walks a GIF's blocks without decoding: (screen width, screen height, frame count).
/// Stops counting past `MAX_FRAMES`. None if the header is not a GIF.
fn gif_shape(b: &[u8]) -> Option<(u32, u32, usize)> {
    if b.len() < 13 || !(b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a")) {
        return None;
    }
    let w = u32::from(u16::from_le_bytes([b[6], b[7]]));
    let h = u32::from(u16::from_le_bytes([b[8], b[9]]));
    let table = |flags: u8| {
        if flags & 0x80 != 0 {
            3usize << ((flags & 7) + 1)
        } else {
            0
        }
    };
    let skip = |mut pos: usize| -> Option<usize> {
        loop {
            let len = usize::from(*b.get(pos)?);
            pos += 1 + len;
            if len == 0 {
                return Some(pos);
            }
        }
    };
    let mut pos = 13 + table(b[10]);
    let mut frames = 0;
    while let Some(&tag) = b.get(pos) {
        match tag {
            0x21 => match skip(pos + 2) {
                Some(p) => pos = p,
                None => break,
            },
            0x2C => {
                frames += 1;
                if frames > MAX_FRAMES {
                    break;
                }
                let Some(&fl) = b.get(pos + 9) else { break };
                match skip(pos + 10 + table(fl) + 1) {
                    Some(p) => pos = p,
                    None => break,
                }
            }
            _ => break,
        }
    }
    Some((w, h, frames))
}

/// Rejects an oversized source from its headers, before any pixel buffer is allocated.
fn check_pixels(bytes: &[u8], format: Option<ImageFormat>) -> Result<(), MediaError> {
    let (w, h, frames) = match format {
        Some(ImageFormat::Gif) => gif_shape(bytes).ok_or_else(|| bad("invalid GIF"))?,
        _ => {
            let (w, h) = image::ImageReader::new(Cursor::new(bytes))
                .with_guessed_format()
                .ok()
                .and_then(|r| r.into_dimensions().ok())
                .ok_or_else(|| bad("invalid, truncated or too large image"))?;
            (w, h, 1)
        }
    };
    if frames > MAX_FRAMES {
        return Err(bad("at most 128 frames"));
    }
    if w > MAX_SOURCE_DIM || h > MAX_SOURCE_DIM {
        return Err(bad("image too large"));
    }
    if u64::from(w) * u64::from(h) * frames.max(1) as u64 > MAX_PIXELS {
        return Err(bad("image too large (over 32 megapixels in total)"));
    }
    Ok(())
}

/// Decode and downscale, enforcing every limit. Frames of an animation share one size.
fn decode(bytes: &[u8]) -> Result<Vec<(RgbaImage, u32)>, MediaError> {
    let reader = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| bad("not a supported image"))?;
    if matches!(
        reader.format(),
        Some(ImageFormat::Gif | ImageFormat::Png | ImageFormat::Jpeg)
    ) {
        check_pixels(bytes, reader.format())?;
    }
    match reader.format() {
        Some(ImageFormat::Gif) => {
            let mut dec = GifDecoder::new(Cursor::new(bytes)).map_err(|_| bad("invalid GIF"))?;
            dec.set_limits(limits())
                .map_err(|_| bad("image too large"))?;
            let mut out = Vec::new();
            for f in dec.into_frames() {
                if out.len() >= MAX_FRAMES {
                    return Err(bad("at most 128 frames"));
                }
                let f = f.map_err(|_| bad("invalid or truncated GIF"))?;
                let (n, d) = f.delay().numer_denom_ms();
                let ms = n.checked_div(d).unwrap_or(0);
                out.push((shrink(f.into_buffer()), if ms < 20 { 100 } else { ms }));
            }
            if out.is_empty() {
                return Err(bad("GIF has no frames"));
            }
            Ok(out)
        }
        Some(ImageFormat::Png | ImageFormat::Jpeg) => {
            let mut reader = reader;
            reader.limits(limits());
            let img = reader
                .decode()
                .map_err(|_| bad("invalid, truncated or too large image"))?;
            Ok(vec![(shrink(img.into_rgba8()), 0)])
        }
        _ => Err(bad("only PNG, JPEG and GIF are supported")),
    }
}

/// Re-derive index entries from the media files on disk; unreadable files are skipped.
fn rebuild(dir: &Path) -> Vec<MediaInfo> {
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        let (Some(stem), Some(ext)) = (
            p.file_stem().and_then(|s| s.to_str()),
            p.extension().and_then(|s| s.to_str()),
        ) else {
            continue;
        };
        if ext != "png" && ext != "gif" {
            continue;
        }
        let Ok(bytes) = fs::read(&p) else { continue };
        let Ok(frames) = decode(&bytes) else { continue };
        let info = MediaInfo {
            id: stem.to_string(),
            name: stem.to_string(),
            width: frames[0].0.width(),
            height: frames[0].0.height(),
            frames: frames.len() as u32,
            bytes: bytes.len() as u64,
            animated: frames.len() > 1,
            temporary: false,
        };
        // The extension must match what `ext()` will look up.
        if info.ext() == ext {
            out.push(info);
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

fn encode(frames: &[(RgbaImage, u32)]) -> Result<Vec<u8>, MediaError> {
    let mut out = Vec::new();
    if frames.len() == 1 {
        frames[0]
            .0
            .write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .map_err(|e| MediaError::Io(e.to_string()))?;
    } else {
        let mut enc = GifEncoder::new_with_speed(&mut out, 20);
        enc.set_repeat(Repeat::Infinite)
            .map_err(|e| MediaError::Io(e.to_string()))?;
        let it = frames.iter().map(|(img, ms)| {
            Frame::from_parts(img.clone(), 0, 0, Delay::from_numer_denom_ms(*ms, 1))
        });
        enc.encode_frames(it)
            .map_err(|e| MediaError::Io(e.to_string()))?;
    }
    Ok(out)
}

struct Inner {
    items: Vec<MediaInfo>,
    temps: VecDeque<(MediaInfo, Arc<Vec<u8>>)>,
}

#[derive(Default)]
struct Cache {
    entries: VecDeque<(String, Arc<Decoded>)>,
    bytes: usize,
    pending: HashSet<String>,
    failed: HashSet<String>,
}

impl Cache {
    fn remove(&mut self, id: &str) {
        if let Some(i) = self.entries.iter().position(|e| e.0 == id) {
            if let Some((_, d)) = self.entries.remove(i) {
                self.bytes -= d.size();
            }
        }
        self.failed.remove(id);
    }
}

struct Shared {
    dir: PathBuf,
    inner: Mutex<Inner>,
    cache: Mutex<Cache>,
}

impl Shared {
    fn exists(&self, id: &str) -> bool {
        let g = lock(&self.inner);
        g.items.iter().any(|i| i.id == id) || g.temps.iter().any(|t| t.0.id == id)
    }

    fn read(&self, id: &str) -> Option<(Vec<u8>, &'static str)> {
        let (animated, tmp) = {
            let g = lock(&self.inner);
            if let Some((i, b)) = g.temps.iter().find(|(i, _)| i.id == id) {
                (i.animated, Some(b.clone()))
            } else {
                (g.items.iter().find(|i| i.id == id)?.animated, None)
            }
        };
        let mime = if animated { "image/gif" } else { "image/png" };
        let bytes = match tmp {
            Some(b) => b.to_vec(),
            None => fs::read(
                self.dir
                    .join(format!("{id}.{}", if animated { "gif" } else { "png" })),
            )
            .ok()?,
        };
        Some((bytes, mime))
    }

    fn decode_job(&self, id: &str) {
        let decoded = match self.read(id) {
            Some((b, _)) => decode(&b).ok().map(Decoded::new),
            None => {
                // Transient read error: allow a later retry.
                lock(&self.cache).pending.remove(id);
                return;
            }
        };
        let mut c = lock(&self.cache);
        c.pending.remove(id);
        match decoded {
            Some(d) => {
                // Dropped meanwhile?
                if !self.exists(id) {
                    return;
                }
                c.bytes += d.size();
                c.entries.push_back((id.to_string(), Arc::new(d)));
                while c.bytes > CACHE_BYTES && c.entries.len() > 1 {
                    if let Some((_, old)) = c.entries.pop_front() {
                        c.bytes -= old.size();
                    }
                }
            }
            None => {
                c.failed.insert(id.to_string());
            }
        }
    }
}

/// Media checked by `MediaStore::prepare`, ready for `replace`.
pub struct Prepared(Vec<(MediaInfo, Vec<u8>)>);

impl Prepared {
    pub fn ids(&self) -> HashSet<String> {
        self.0.iter().map(|(i, _)| i.id.clone()).collect()
    }
}

/// New media files written but not yet live; see `MediaStore::stage`.
pub struct Staged<'a> {
    store: &'a MediaStore,
    _w: MutexGuard<'a, ()>,
    fresh: Vec<String>,
    old: Vec<MediaInfo>,
    items: Vec<MediaInfo>,
}

impl Staged<'_> {
    /// Remove the files this stage wrote.
    pub fn abort(self) {
        for n in &self.fresh {
            let _ = fs::remove_file(self.store.shared.dir.join(n));
        }
    }

    /// Commit an index listing old and new items, so a crash before `finish` keeps every file
    /// either library could reference. Memory and old files are untouched.
    pub fn publish(&self) -> Result<(), MediaError> {
        let mut all = self.old.clone();
        for i in &self.items {
            if !all.iter().any(|o| o.id == i.id) {
                all.push(i.clone());
            }
        }
        self.store.write_index(&all).map_err(io_err)
    }

    /// Undo `publish`: restore the old index (best effort) and remove the new files.
    pub fn rollback(self) {
        if let Err(e) = self.store.write_index(&self.old) {
            eprintln!("media: cannot restore index: {e}");
        }
        self.abort();
    }

    /// Switch to the new index, then delete the old files last. On error nothing live changed;
    /// call `rollback`.
    pub fn finish(&self) -> Result<(), MediaError> {
        self.store.write_index(&self.items).map_err(io_err)?;
        let sh = &self.store.shared;
        lock(&sh.inner).items = self.items.clone();
        let keep: HashSet<String> = self
            .items
            .iter()
            .map(|i| format!("{}.{}", i.id, i.ext()))
            .collect();
        let mut c = lock(&sh.cache);
        for i in self.old.iter().chain(&self.items) {
            c.remove(&i.id);
            let n = format!("{}.{}", i.id, i.ext());
            if !keep.contains(&n) {
                let _ = fs::remove_file(sh.dir.join(n));
            }
        }
        Ok(())
    }
}

pub struct MediaStore {
    shared: Arc<Shared>,
    /// Volume whose free space is checked, and the space an upload must leave.
    space: (PathBuf, u64),
    /// Serialises disk writes; `inner` is held only to read or swap.
    write: Mutex<()>,
    /// Bounds peak decode memory to one upload at a time.
    decode: Mutex<()>,
    #[cfg(test)]
    fault: Mutex<Option<(u8, io::ErrorKind)>>,
    tx: Sender<String>,
}

impl MediaStore {
    pub fn open(dir: &Path) -> Self {
        Self::open_with(dir, SPACE_RESERVE)
    }

    /// `reserve`: free bytes on the volume holding `dir` that uploads must leave untouched.
    pub fn open_with(dir: &Path, reserve: u64) -> Self {
        let space = (dir.to_path_buf(), reserve);
        let dir = dir.join("media");
        let _ = fs::create_dir_all(&dir);
        let parsed: Option<Vec<MediaInfo>> = fs::read(dir.join(INDEX))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok());
        // A present but unreadable index must not cost us the files: sweep only *.tmp.
        let corrupt = parsed.is_none() && dir.join(INDEX).exists();
        let mut items = match parsed {
            Some(v) => v,
            None if corrupt => {
                let v = rebuild(&dir);
                let _ = write_json_atomic(&dir, INDEX, &v);
                v
            }
            None => Vec::new(),
        };
        let n0 = items.len();
        items.retain(|i| dir.join(format!("{}.{}", i.id, i.ext())).is_file());
        if items.len() != n0 {
            let _ = write_json_atomic(&dir, INDEX, &items);
        }
        let keep: HashSet<String> = items
            .iter()
            .map(|i| format!("{}.{}", i.id, i.ext()))
            .collect();
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().into_owned();
                let stale = if corrupt {
                    n.ends_with(".tmp")
                } else {
                    n != INDEX && !keep.contains(&n)
                };
                if stale {
                    let _ = fs::remove_file(e.path());
                }
            }
        }
        let shared = Arc::new(Shared {
            dir,
            inner: Mutex::new(Inner {
                items,
                temps: VecDeque::new(),
            }),
            cache: Mutex::new(Cache::default()),
        });
        let (tx, rx) = channel::<String>();
        let w = shared.clone();
        std::thread::spawn(move || {
            while let Ok(id) = rx.recv() {
                w.decode_job(&id);
            }
        });
        Self {
            shared,
            space,
            write: Mutex::new(()),
            decode: Mutex::new(()),
            #[cfg(test)]
            fault: Mutex::new(None),
            tx,
        }
    }

    pub fn add(&self, bytes: &[u8], name: &str, temporary: bool) -> Result<MediaInfo, MediaError> {
        if bytes.len() > MAX_UPLOAD {
            return Err(MediaError::TooLarge);
        }
        let id = hex::encode(Sha256::digest(bytes))[..32].to_string();
        if let Some(i) = self.find(&id, temporary) {
            return Ok(i);
        }
        let (frames, stored) = {
            let _d = lock(&self.decode);
            let frames = decode(bytes)?;
            let stored = encode(&frames)?;
            (frames, stored)
        };
        let info = MediaInfo {
            id: id.clone(),
            name: name.chars().filter(|c| !c.is_control()).take(64).collect(),
            width: frames[0].0.width(),
            height: frames[0].0.height(),
            frames: frames.len() as u32,
            bytes: stored.len() as u64,
            animated: frames.len() > 1,
            temporary,
        };
        if temporary {
            let mut g = lock(&self.shared.inner);
            g.temps.push_back((info.clone(), Arc::new(stored)));
            let mut evicted = Vec::new();
            while g.temps.len() > MAX_TEMPORARY {
                if let Some((i, _)) = g.temps.pop_front() {
                    evicted.push(i.id);
                }
            }
            drop(g);
            let mut c = lock(&self.shared.cache);
            for e in evicted {
                c.remove(&e);
            }
            return Ok(info);
        }

        let _w = lock(&self.write);
        let items = {
            let g = lock(&self.shared.inner);
            if let Some(i) = g.items.iter().find(|i| i.id == id) {
                return Ok(i.clone());
            }
            if !self.fits(info.bytes, 0) {
                return Err(MediaError::Full);
            }
            let mut v = g.items.clone();
            v.push(info.clone());
            v
        };
        let file = format!("{id}.{}", info.ext());
        self.write_file(&file, &stored)?;
        if let Err(e) = self.write_index(&items) {
            let _ = fs::remove_file(self.shared.dir.join(&file));
            return Err(io_err(e));
        }
        let mut g = lock(&self.shared.inner);
        g.items = items;
        g.temps.retain(|(i, _)| i.id != id);
        Ok(info)
    }

    fn find(&self, id: &str, temporary: bool) -> Option<MediaInfo> {
        let mut g = lock(&self.shared.inner);
        if temporary && !g.items.iter().any(|i| i.id == id) {
            if let Some(p) = g.temps.iter().position(|t| t.0.id == id) {
                let e = g.temps.remove(p)?;
                g.temps.push_back(e);
            }
        }
        g.items
            .iter()
            .find(|i| i.id == id)
            .or_else(|| {
                g.temps
                    .iter()
                    .map(|t| &t.0)
                    .find(|i| temporary && i.id == id)
            })
            .cloned()
    }

    fn write_index(&self, items: &[MediaInfo]) -> io::Result<()> {
        self.inject(1)?;
        write_json_atomic(&self.shared.dir, INDEX, &items.to_vec())
    }

    #[cfg(test)]
    fn inject(&self, stage: u8) -> io::Result<()> {
        match *lock(&self.fault) {
            Some((s, k)) if s == stage => Err(io::Error::from(k)),
            _ => Ok(()),
        }
    }

    #[cfg(not(test))]
    fn inject(&self, _stage: u8) -> io::Result<()> {
        Ok(())
    }

    fn write_file(&self, name: &str, data: &[u8]) -> Result<(), MediaError> {
        let tmp = self.shared.dir.join(format!("{name}.tmp"));
        let r = (|| {
            let _ = fs::remove_file(&tmp);
            let mut f = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)?;
            f.write_all(data)?;
            f.sync_all()?;
            drop(f);
            self.inject(0)?;
            fs::rename(&tmp, self.shared.dir.join(name))?;
            fs::File::open(&self.shared.dir)?.sync_all()
        })();
        r.map_err(|e| {
            let _ = fs::remove_file(&tmp);
            io_err(e)
        })
    }

    pub fn list(&self) -> Vec<MediaInfo> {
        let g = lock(&self.shared.inner);
        g.items
            .iter()
            .cloned()
            .chain(g.temps.iter().map(|t| t.0.clone()))
            .collect()
    }

    pub fn file(&self, id: &str) -> Option<(Vec<u8>, &'static str)> {
        self.shared.read(id)
    }

    /// `file` bytes for another thread.
    pub fn reader(&self) -> impl Fn(&str) -> Option<Vec<u8>> + Send + Sync + 'static {
        let s = self.shared.clone();
        move |id| s.read(id).map(|f| f.0)
    }

    /// Exists and is stored on disk (not temporary).
    pub fn exists_persistent(&self, id: &str) -> bool {
        lock(&self.shared.inner).items.iter().any(|i| i.id == id)
    }

    pub fn exists(&self, id: &str) -> bool {
        self.shared.exists(id)
    }

    /// Free bytes on the data volume.
    pub fn free_bytes(&self) -> Option<u64> {
        free_space(&self.space.0)
    }

    /// Free bytes available to uploads: free space minus the reserve.
    pub fn usable_free_bytes(&self) -> Option<u64> {
        self.free_bytes().map(|f| f.saturating_sub(self.space.1))
    }

    /// Whether `add` more bytes (while `freed` bytes go) still leave the reserve free.
    fn fits(&self, add: u64, freed: u64) -> bool {
        self.free_bytes()
            .is_none_or(|f| f.saturating_add(freed) >= add.saturating_add(self.space.1))
    }

    pub fn usage(&self) -> (u32, u64) {
        let g = lock(&self.shared.inner);
        (g.items.len() as u32, g.items.iter().map(|i| i.bytes).sum())
    }

    pub fn delete(&self, id: &str) -> Result<(), MediaError> {
        let _w = lock(&self.write);
        let (items, info) = {
            let g = lock(&self.shared.inner);
            match g.items.iter().find(|i| i.id == id) {
                Some(i) => (
                    g.items
                        .iter()
                        .filter(|i| i.id != id)
                        .cloned()
                        .collect::<Vec<_>>(),
                    Some(i.clone()),
                ),
                None if g.temps.iter().any(|t| t.0.id == id) => (g.items.clone(), None),
                None => return Err(MediaError::NotFound),
            }
        };
        if let Some(i) = info {
            self.write_index(&items).map_err(io_err)?;
            lock(&self.shared.inner).items = items;
            let _ = fs::remove_file(self.shared.dir.join(format!("{}.{}", i.id, i.ext())));
        } else {
            lock(&self.shared.inner).temps.retain(|t| t.0.id != id);
        }
        lock(&self.shared.cache).remove(id);
        Ok(())
    }

    /// Validated media for `replace`: decoded and re-encoded, ids kept.
    pub fn prepare(
        &self,
        items: impl IntoIterator<Item = Result<(MediaInfo, Vec<u8>), MediaError>>,
    ) -> Result<Prepared, MediaError> {
        let mut seen = HashSet::new();
        let mut total = 0u64;
        let mut fresh = 0u64;
        let live: HashSet<String> = lock(&self.shared.inner)
            .items
            .iter()
            .map(|i| format!("{}.{}", i.id, i.ext()))
            .collect();
        let mut out = Vec::new();
        for (n, item) in items.into_iter().enumerate() {
            let (info, bytes) = item?;
            let at = |m: &str| MediaError::Invalid(FieldError::new(&format!("media.{n}"), m));
            let id_ok = info.id.len() == 32
                && info
                    .id
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
            if !id_ok {
                return Err(at("id must be 32 lowercase hex characters"));
            }
            if !seen.insert(info.id.clone()) {
                return Err(at("duplicate id"));
            }
            if bytes.len() > MAX_UPLOAD {
                return Err(at("file too large"));
            }
            let stored = {
                let _d = lock(&self.decode);
                let frames = decode(&bytes).map_err(|e| match e {
                    MediaError::Invalid(f) => at(&f.message),
                    e => e,
                })?;
                let stored = encode(&frames)?;
                let i = MediaInfo {
                    id: info.id,
                    name: info
                        .name
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(64)
                        .collect(),
                    width: frames[0].0.width(),
                    height: frames[0].0.height(),
                    frames: frames.len() as u32,
                    bytes: stored.len() as u64,
                    animated: frames.len() > 1,
                    temporary: false,
                };
                (i, stored)
            };
            total += stored.0.bytes;
            if total > MAX_RESTORE_MEDIA {
                return Err(MediaError::TooLarge);
            }
            // Old files are removed only at commit, so nothing is freed; files that are
            // already live are not rewritten.
            if !live.contains(&format!("{}.{}", stored.0.id, stored.0.ext())) {
                fresh += stored.0.bytes;
                if !self.fits(fresh, 0) {
                    return Err(MediaError::Full);
                }
            }
            out.push(stored);
        }
        Ok(Prepared(out))
    }

    /// Write the new files (nothing old is touched or deleted) and hold the write lock until
    /// `Staged::commit` or `Staged::abort`.
    pub fn stage(&self, p: Prepared) -> Result<Staged<'_>, MediaError> {
        let w = lock(&self.write);
        let old = lock(&self.shared.inner).items.clone();
        let file = |i: &MediaInfo| format!("{}.{}", i.id, i.ext());
        let old_files: HashSet<String> = old.iter().map(file).collect();
        let mut st = Staged {
            store: self,
            _w: w,
            fresh: Vec::new(),
            old,
            items: p.0.iter().map(|(i, _)| i.clone()).collect(),
        };
        for (i, b) in &p.0 {
            let name = file(i);
            let is_new = !old_files.contains(&name);
            // Ids are content hashes: a file that is already live is never rewritten.
            if !is_new {
                continue;
            }
            if let Err(e) = self.write_file(&name, b) {
                st.abort();
                return Err(e);
            }
            {
                st.fresh.push(name);
            }
        }
        Ok(st)
    }

    /// Persistent items with their file bytes, read under the write lock so no delete races.
    pub fn snapshot(&self) -> Vec<(MediaInfo, Vec<u8>)> {
        let _w = lock(&self.write);
        let items = lock(&self.shared.inner).items.clone();
        items
            .into_iter()
            .filter_map(|i| {
                let (b, _) = self.shared.read(&i.id)?;
                Some((i, b))
            })
            .collect()
    }

    /// Persistent items with open file handles, taken under the write lock so no delete races:
    /// an open file survives a later delete, so the lock is not held while it is read.
    pub fn snapshot_files(&self) -> Vec<(MediaInfo, fs::File)> {
        let _w = lock(&self.write);
        let items = lock(&self.shared.inner).items.clone();
        items
            .into_iter()
            .filter_map(|i| {
                let f =
                    fs::File::open(self.shared.dir.join(format!("{}.{}", i.id, i.ext()))).ok()?;
                Some((i, f))
            })
            .collect()
    }

    /// Decode now (bypassing the background queue and the cache), for one-off previews.
    pub fn get_blocking(&self, id: &str) -> Option<Arc<Decoded>> {
        let (bytes, _) = self.shared.read(id)?;
        let _d = lock(&self.decode);
        decode(&bytes).ok().map(|f| Arc::new(Decoded::new(f)))
    }

    /// Cached decode, or `None` while a background decode is queued.
    pub fn get(&self, id: &str) -> Option<Arc<Decoded>> {
        let mut c = lock(&self.shared.cache);
        if let Some(i) = c.entries.iter().position(|e| e.0 == id) {
            let e = c.entries.remove(i)?;
            let d = e.1.clone();
            c.entries.push_back(e);
            return Some(d);
        }
        if c.failed.contains(id) || c.pending.contains(id) || !self.exists(id) {
            return None;
        }
        c.pending.insert(id.to_string());
        if self.tx.send(id.to_string()).is_err() {
            c.pending.remove(id);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};
    use std::time::{Duration, Instant};

    /// A GIF whose frames are 1x1 on a `w` x `h` screen; only the block structure is valid.
    fn fake_gif(w: u16, h: u16, frames: usize) -> Vec<u8> {
        let mut b = b"GIF89a".to_vec();
        b.extend([w as u8, (w >> 8) as u8, h as u8, (h >> 8) as u8, 0, 0, 0]);
        for _ in 0..frames {
            b.extend([0x2C, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 0x01, 0]);
        }
        b.push(0x3B);
        b
    }

    #[test]
    fn gif_shape_counts_frames_without_decoding() {
        assert_eq!(gif_shape(&fake_gif(4000, 3000, 7)), Some((4000, 3000, 7)));
        assert_eq!(gif_shape(b"not a gif at all"), None);
        assert!(gif_shape(&fake_gif(10, 10, 500)).unwrap().2 > MAX_FRAMES);
    }

    #[test]
    fn oversized_total_pixels_rejected_before_decode() {
        // 4000 x 4000 x 3 = 48 MP, though each limit alone passes.
        let e = decode(&fake_gif(4000, 4000, 3)).unwrap_err();
        assert!(matches!(e, MediaError::Invalid(ref f) if f.message.contains("megapixels")));
        // 4000 x 2000 x 4 = 32 MP is allowed through the header check.
        assert!(check_pixels(&fake_gif(4000, 2000, 4), Some(ImageFormat::Gif)).is_ok());
        let e = decode(&fake_gif(10, 10, 200)).unwrap_err();
        assert!(matches!(e, MediaError::Invalid(f) if f.message.contains("128")));
    }

    fn png(w: u32, h: u32, seed: u8) -> Vec<u8> {
        let img = RgbaImage::from_fn(w, h, |x, y| Rgba([x as u8, y as u8, seed, 255]));
        let mut out = Vec::new();
        img.write_to(&mut Cursor::new(&mut out), ImageFormat::Png)
            .unwrap();
        out
    }

    fn gif(delays: &[u32]) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = GifEncoder::new(&mut out);
            let fr = delays.iter().enumerate().map(|(i, d)| {
                let img =
                    RgbaImage::from_pixel(8, 8, Rgba([(i as u8).wrapping_mul(40), 0, 0, 255]));
                Frame::from_parts(img, 0, 0, Delay::from_numer_denom_ms(*d, 1))
            });
            enc.encode_frames(fr).unwrap();
        }
        out
    }

    fn crc32(data: &[u8]) -> u32 {
        let mut c = !0u32;
        for b in data {
            c ^= u32::from(*b);
            for _ in 0..8 {
                c = if c & 1 == 1 {
                    (c >> 1) ^ 0xEDB8_8320
                } else {
                    c >> 1
                };
            }
        }
        !c
    }

    fn media_files(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(dir.join("media"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|n| n != INDEX)
            .collect();
        v.sort();
        v
    }

    fn store() -> (tempfile::TempDir, MediaStore) {
        let d = tempfile::tempdir().unwrap();
        let s = MediaStore::open(d.path());
        (d, s)
    }

    #[test]
    fn png_scaled_to_fit() {
        let (_d, s) = store();
        let i = s.add(&png(300, 100, 1), "wide", false).unwrap();
        assert_eq!(
            (i.width, i.height, i.frames, i.animated),
            (128, 43, 1, false)
        );
        let (b, mime) = s.file(&i.id).unwrap();
        assert_eq!(mime, "image/png");
        assert_eq!(b.len() as u64, i.bytes);
    }

    #[test]
    fn small_icon_not_upscaled() {
        let (_d, s) = store();
        let i = s.add(&png(16, 16, 1), "icon", false).unwrap();
        assert_eq!((i.width, i.height), (16, 16));
    }

    #[test]
    fn gif_frames_and_delays() {
        let (_d, s) = store();
        let i = s.add(&gif(&[0, 50, 200]), "anim", false).unwrap();
        assert!(i.animated && i.frames == 3);
        let mut got = None;
        let end = Instant::now() + Duration::from_secs(2);
        while got.is_none() && Instant::now() < end {
            got = s.get(&i.id);
            std::thread::sleep(Duration::from_millis(10));
        }
        let d = got.unwrap();
        let delays: Vec<u32> = d.frames.iter().map(|f| f.1).collect();
        assert_eq!(delays, vec![100, 50, 200]);
        assert_eq!(d.total_ms, 350);
        assert_eq!(
            d.frame_at(120).get_pixel(0, 0),
            d.frames[1].0.get_pixel(0, 0)
        );
        assert_eq!(
            d.frame_at(350 + 10).get_pixel(0, 0),
            d.frames[0].0.get_pixel(0, 0)
        );
    }

    #[test]
    fn same_bytes_same_id() {
        let (d, s) = store();
        let a = s.add(&png(20, 20, 1), "a", false).unwrap();
        let b = s.add(&png(20, 20, 1), "b", false).unwrap();
        assert_eq!(a.id, b.id);
        assert_eq!(s.list().len(), 1);
        assert_eq!(media_files(d.path()).len(), 1);
    }

    #[test]
    fn bomb_header_rejected() {
        let (d, s) = store();
        let mut p = png(1, 1, 0);
        p[16..20].copy_from_slice(&100_000u32.to_be_bytes());
        p[20..24].copy_from_slice(&100_000u32.to_be_bytes());
        let crc = crc32(&p[12..29]);
        p[29..33].copy_from_slice(&crc.to_be_bytes());
        let r = s.add(&p, "bomb", false);
        assert!(
            matches!(r, Err(MediaError::Invalid(ref e)) if e.field == "body"),
            "{r:?}"
        );
        assert!(media_files(d.path()).is_empty());
        assert!(s.list().is_empty());
    }

    #[test]
    fn too_many_frames_rejected() {
        let (d, s) = store();
        let r = s.add(&gif(&vec![50; 129]), "long", false);
        assert!(matches!(r, Err(MediaError::Invalid(_))), "{r:?}");
        assert!(media_files(d.path()).is_empty());
        assert!(s.add(&gif(&vec![50; 128]), "ok", false).is_ok());
    }

    #[test]
    fn garbage_truncated_and_oversize_rejected() {
        let (d, s) = store();
        assert!(matches!(
            s.add(b"hello world, not an image", "t", false),
            Err(MediaError::Invalid(_))
        ));
        let p = png(64, 64, 3);
        assert!(matches!(
            s.add(&p[..p.len() / 2], "t", false),
            Err(MediaError::Invalid(_))
        ));
        let g = gif(&[50, 50, 50]);
        assert!(matches!(
            s.add(&g[..g.len() - 20], "t", false),
            Err(MediaError::Invalid(_))
        ));
        assert_eq!(
            s.add(&vec![0u8; MAX_UPLOAD + 1], "t", false),
            Err(MediaError::TooLarge)
        );
        assert!(media_files(d.path()).is_empty());
    }

    #[test]
    fn space_reserve_refuses_upload_and_leaves_state() {
        let d = tempfile::tempdir().unwrap();
        let s = MediaStore::open_with(d.path(), 0);
        s.add(&png(10, 10, 1), "a", false).unwrap();
        s.add(&png(10, 10, 2), "b", false).unwrap();
        assert_eq!(s.usage().0, 2, "no item count limit");
        let before = media_files(d.path());
        let index = fs::read(d.path().join("media").join(INDEX)).unwrap();
        let s2 = MediaStore::open_with(d.path(), u64::MAX);
        assert_eq!(s2.add(&png(10, 10, 3), "c", false), Err(MediaError::Full));
        assert_eq!(media_files(d.path()), before);
        assert_eq!(fs::read(d.path().join("media").join(INDEX)).unwrap(), index);
        assert_eq!(s2.usage().0, 2);
        assert!(
            s2.add(&png(10, 10, 4), "t", true).is_ok(),
            "temporary media needs no disk"
        );
        assert!(s.free_bytes().is_some());
    }

    #[test]
    fn write_failure_leaves_no_file_or_index_change() {
        let (d, s) = store();
        s.add(&png(10, 10, 1), "a", false).unwrap();
        let before = s.list();
        fs::remove_dir_all(d.path().join("media")).unwrap();
        assert!(matches!(
            s.add(&png(10, 10, 2), "b", false),
            Err(MediaError::Io(_))
        ));
        assert_eq!(s.list(), before);
    }

    #[test]
    fn gif_bomb_header_rejected() {
        let (d, s) = store();
        let mut g = gif(&[50, 50]);
        // Logical screen descriptor: width/height at bytes 6..10.
        g[6..8].copy_from_slice(&60000u16.to_le_bytes());
        g[8..10].copy_from_slice(&60000u16.to_le_bytes());
        assert!(matches!(s.add(&g, "b", false), Err(MediaError::Invalid(_))));
        assert!(media_files(d.path()).is_empty());
    }

    #[test]
    fn enospc_maps_to_full_and_leaves_nothing() {
        for stage in [0u8, 1] {
            let (d, s) = store();
            s.add(&png(10, 10, 1), "a", false).unwrap();
            let before = s.list();
            let idx = fs::read(d.path().join("media").join(INDEX)).unwrap();
            let files = media_files(d.path());
            *lock(&s.fault) = Some((stage, io::ErrorKind::StorageFull));
            assert_eq!(s.add(&png(10, 10, 2), "b", false), Err(MediaError::Full));
            *lock(&s.fault) = None;
            assert_eq!(s.list(), before);
            assert_eq!(media_files(d.path()), files);
            assert_eq!(fs::read(d.path().join("media").join(INDEX)).unwrap(), idx);
        }
    }

    #[test]
    fn corrupt_index_keeps_files() {
        let d = tempfile::tempdir().unwrap();
        let s = MediaStore::open(d.path());
        let i = s.add(&png(10, 10, 1), "a", false).unwrap();
        drop(s);
        let m = d.path().join("media");
        fs::write(m.join(INDEX), b"{not json").unwrap();
        fs::write(m.join("x.png.tmp"), b"x").unwrap();
        let s = MediaStore::open(d.path());
        assert_eq!(media_files(d.path()), vec![format!("{}.png", i.id)]);
        assert_eq!(s.list().len(), 1);
        let n = s.add(&png(12, 12, 2), "new", false).unwrap();
        drop(s);
        let s = MediaStore::open(d.path());
        let ids: Vec<String> = s.list().into_iter().map(|x| x.id).collect();
        assert!(ids.contains(&i.id) && ids.contains(&n.id) && ids.len() == 2);
        assert_eq!(media_files(d.path()).len(), 2);
        let old = s.list().into_iter().find(|x| x.id == i.id).unwrap();
        assert_eq!((old.width, old.height, old.frames), (10, 10, 1));
    }

    #[test]
    fn temporary_not_on_disk_and_lru_8() {
        let (d, s) = store();
        let ids: Vec<String> = (0..9)
            .map(|i| s.add(&png(10, 10, i), "t", true).unwrap().id)
            .collect();
        assert!(media_files(d.path()).is_empty());
        assert!(!s.exists(&ids[0]));
        assert!(ids[1..].iter().all(|i| s.exists(i)));
        assert_eq!(s.list().len(), 8);
        assert_eq!(s.usage(), (0, 0));
        assert!(s.file(&ids[8]).is_some());
    }

    #[test]
    fn get_miss_then_hit() {
        let (_d, s) = store();
        let i = s.add(&png(10, 10, 1), "a", false).unwrap();
        assert!(s.get(&i.id).is_none());
        let end = Instant::now() + Duration::from_secs(1);
        let mut hit = None;
        while hit.is_none() && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(5));
            hit = s.get(&i.id);
        }
        assert_eq!(hit.unwrap().frames.len(), 1);
        assert!(s.get("nope").is_none());
    }

    #[test]
    fn reopen_lists_same() {
        let d = tempfile::tempdir().unwrap();
        let s = MediaStore::open(d.path());
        s.add(&png(10, 10, 1), "a", false).unwrap();
        s.add(&gif(&[50, 50]), "b", false).unwrap();
        s.add(&png(10, 10, 9), "t", true).unwrap();
        let persisted: Vec<_> = s.list().into_iter().filter(|i| !i.temporary).collect();
        drop(s);
        let s = MediaStore::open(d.path());
        assert_eq!(s.list(), persisted);
        assert_eq!(s.usage().0, 2);
    }

    #[test]
    fn leftover_tmp_cleaned() {
        let d = tempfile::tempdir().unwrap();
        let s = MediaStore::open(d.path());
        let i = s.add(&png(10, 10, 1), "a", false).unwrap();
        drop(s);
        let m = d.path().join("media");
        fs::write(m.join("abc.png.tmp"), b"x").unwrap();
        fs::write(m.join("index.json.tmp"), b"x").unwrap();
        fs::write(m.join("orphan.png"), b"x").unwrap();
        let s = MediaStore::open(d.path());
        assert_eq!(media_files(d.path()), vec![format!("{}.png", i.id)]);
        assert_eq!(s.list().len(), 1);
    }

    #[test]
    fn delete_removes_file_and_cache() {
        let (d, s) = store();
        let i = s.add(&png(10, 10, 1), "a", false).unwrap();
        s.delete(&i.id).unwrap();
        assert!(media_files(d.path()).is_empty());
        assert!(!s.exists(&i.id));
        assert_eq!(s.delete(&i.id), Err(MediaError::NotFound));
    }

    #[test]
    fn crash_between_publish_and_finish_keeps_old_and_new_files() {
        let (da, a) = store();
        let old = a.add(&png(10, 10, 1), "old", false).unwrap();
        let (_db, b) = store();
        let new = b.add(&png(12, 12, 2), "new", false).unwrap();
        let prepared = a.prepare(b.snapshot().into_iter().map(Ok)).unwrap();
        let staged = a.stage(prepared).unwrap();
        staged.publish().unwrap();
        // Power loss here: the library write has not happened or has completed, unknown.
        drop(staged);
        drop(a);
        let again = MediaStore::open(da.path());
        assert!(again.exists(&old.id) && again.exists(&new.id));
        assert_eq!(media_files(da.path()).len(), 2);
    }
}
