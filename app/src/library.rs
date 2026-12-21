//! Pages, playlists and their persistent store.

use crate::models::{FieldError, Rgb};
use crate::settings::write_json_atomic;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use thiserror::Error;
use utoipa::ToSchema;

const FILE: &str = "library.json";
/// The serialized library may not grow past this (it is loaded whole and rewritten on every edit).
pub const MAX_LIBRARY_BYTES: usize = 4 << 20;
pub const MAX_POINTS: usize = 128;
pub const PAGE_TYPES: [&str; 7] = [
    "text", "value", "icon", "image", "progress", "graph", "clock",
];

fn default_true() -> bool {
    true
}

fn default_duration() -> u16 {
    10
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PageKind {
    Text {
        text: String,
        color: Rgb,
        icon: Option<String>,
    },
    Value {
        label: String,
        value: String,
        unit: String,
        color: Rgb,
        icon: Option<String>,
    },
    Icon {
        icon: String,
        text: Option<String>,
        color: Rgb,
    },
    Image {
        media: String,
    },
    Progress {
        label: String,
        percent: f32,
        color: Rgb,
        bar: Rgb,
    },
    Graph {
        label: String,
        points: Vec<f32>,
        color: Rgb,
        min: Option<f32>,
        max: Option<f32>,
    },
    Clock {
        h24: bool,
        seconds: bool,
        date: bool,
        color: Rgb,
    },
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct Page {
    pub id: String,
    pub name: String,
    #[serde(default = "default_duration")]
    pub duration_s: u16,
    #[serde(flatten)]
    pub kind: PageKind,
}

/// Live data pushed into a page without a full rewrite.
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
pub struct PageData {
    pub text: Option<String>,
    pub value: Option<String>,
    pub percent: Option<f32>,
    pub points: Option<Vec<f32>>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct PlaylistItem {
    pub page: String,
    pub duration_s: Option<u16>,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub items: Vec<PlaylistItem>,
    /// Listed in Home Assistant's playlist select. Playlists saved before this field existed count as shown.
    #[serde(default = "default_true")]
    pub ha: bool,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug, Default)]
#[serde(default)]
pub struct Library {
    pub pages: Vec<Page>,
    pub playlists: Vec<Playlist>,
}

pub enum Ref<'a> {
    Media(&'a str),
    Page(&'a str),
}

impl PageKind {
    /// Media ids the page draws: the image and any icon.
    pub fn media_ids(&self) -> Vec<&str> {
        match self {
            PageKind::Image { media } => vec![media.as_str()],
            PageKind::Icon { icon, .. } => vec![icon.as_str()],
            PageKind::Text { icon, .. } | PageKind::Value { icon, .. } => {
                icon.as_deref().into_iter().collect()
            }
            _ => Vec::new(),
        }
    }
}

impl Library {
    pub fn media_refs(&self) -> BTreeSet<String> {
        self.pages
            .iter()
            .flat_map(|p| p.kind.media_ids())
            .map(String::from)
            .collect()
    }

    /// Ids of the pages (for media) or playlists (for a page) that use `what`.
    pub fn referrers(&self, what: Ref) -> Vec<String> {
        match what {
            Ref::Media(m) => self
                .pages
                .iter()
                .filter(|p| p.kind.media_ids().contains(&m))
                .map(|p| p.id.clone())
                .collect(),
            Ref::Page(id) => self
                .playlists
                .iter()
                .filter(|l| l.items.iter().any(|i| i.page == id))
                .map(|l| l.id.clone())
                .collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum LibError {
    #[error("{0}")]
    Invalid(FieldError),
    #[error("not found")]
    NotFound,
    #[error("in use by {0:?}")]
    InUse(Vec<String>),
    #[error("library full")]
    Full,
    #[error("cannot persist library: {0}")]
    Io(String),
}

fn bad(field: &str, msg: &str) -> LibError {
    LibError::Invalid(FieldError::new(field, msg))
}

fn check_id(id: &str) -> Result<(), LibError> {
    let ok = (1..=32).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-');
    if ok {
        Ok(())
    } else {
        Err(bad("id", "must match [a-z0-9_-]{1,32}"))
    }
}

fn check_len(field: &str, s: &str, max: usize) -> Result<(), LibError> {
    check_len_nl(field, s, max, false)
}

fn check_len_nl(field: &str, s: &str, max: usize, nl: bool) -> Result<(), LibError> {
    if s.chars().count() > max {
        return Err(bad(field, &format!("at most {max} characters")));
    }
    if s.chars().any(|c| c.is_control() && !(nl && c == '\n')) {
        return Err(bad(field, "control characters not allowed"));
    }
    Ok(())
}

fn check_icon(icon: &str, exists: &dyn Fn(&str) -> bool) -> Result<(), LibError> {
    if icon.is_empty() || icon.chars().count() > 32 {
        return Err(bad("icon", "1-32 characters"));
    }
    if !exists(icon) {
        return Err(bad("icon", "unknown media"));
    }
    Ok(())
}

fn check_opt_icon(icon: &Option<String>, exists: &dyn Fn(&str) -> bool) -> Result<(), LibError> {
    icon.as_deref().map_or(Ok(()), |i| check_icon(i, exists))
}

fn check_points(points: &[f32]) -> Result<(), LibError> {
    if points.len() > MAX_POINTS {
        return Err(bad("points", "at most 128 points"));
    }
    if points.iter().any(|p| !p.is_finite()) {
        return Err(bad("points", "must be finite"));
    }
    Ok(())
}

fn check_percent(p: f32) -> Result<(), LibError> {
    if !p.is_finite() || !(0.0..=100.0).contains(&p) {
        return Err(bad("percent", "must be 0-100"));
    }
    Ok(())
}

fn check_duration(field: &str, d: u16) -> Result<(), LibError> {
    if !(1..=3600).contains(&d) {
        return Err(bad(field, "must be 1-3600"));
    }
    Ok(())
}

pub fn validate_page(p: &Page, media_exists: &dyn Fn(&str) -> bool) -> Result<(), LibError> {
    check_id(&p.id)?;
    if p.name.chars().count() > 64 || p.name.chars().any(char::is_control) {
        return Err(bad("name", "at most 64 characters, no control characters"));
    }
    check_duration("duration_s", p.duration_s)?;
    match &p.kind {
        PageKind::Text { text, icon, .. } => {
            check_len_nl("text", text, 200, true)?;
            check_opt_icon(icon, media_exists)
        }
        PageKind::Value {
            label,
            value,
            unit,
            icon,
            ..
        } => {
            check_len("label", label, 32)?;
            check_len("value", value, 16)?;
            check_len("unit", unit, 8)?;
            check_opt_icon(icon, media_exists)
        }
        PageKind::Icon { icon, text, .. } => {
            check_icon(icon, media_exists)?;
            text.as_deref()
                .map_or(Ok(()), |t| check_len_nl("text", t, 64, true))
        }
        PageKind::Image { media } => {
            if media_exists(media) {
                Ok(())
            } else {
                Err(bad("media", "unknown media"))
            }
        }
        PageKind::Progress { label, percent, .. } => {
            check_len("label", label, 32)?;
            check_percent(*percent)
        }
        PageKind::Graph {
            label,
            points,
            min,
            max,
            ..
        } => {
            check_len("label", label, 32)?;
            check_points(points)?;
            if min.is_some_and(|v| !v.is_finite()) {
                return Err(bad("min", "must be finite"));
            }
            if max.is_some_and(|v| !v.is_finite()) {
                return Err(bad("max", "must be finite"));
            }
            if matches!((min, max), (Some(lo), Some(hi)) if lo >= hi) {
                return Err(bad("max", "must be greater than min"));
            }
            Ok(())
        }
        PageKind::Clock { .. } => Ok(()),
    }
}

fn validate_playlist(l: &Playlist, lib: &Library) -> Result<(), LibError> {
    check_id(&l.id)?;
    if l.name.chars().count() > 64 || l.name.chars().any(char::is_control) {
        return Err(bad("name", "at most 64 characters, no control characters"));
    }
    if l.items.is_empty() {
        return Err(bad("items", "at least 1 item"));
    }
    for (i, it) in l.items.iter().enumerate() {
        if let Some(d) = it.duration_s {
            check_duration(&format!("items.{i}.duration_s"), d)?;
        }
        if !lib.pages.iter().any(|p| p.id == it.page) {
            return Err(bad(&format!("items.{i}.page"), "unknown page"));
        }
    }
    Ok(())
}

pub fn validate_library(l: &Library, media_exists: &dyn Fn(&str) -> bool) -> Result<(), LibError> {
    for p in &l.pages {
        validate_page(p, media_exists)?;
    }
    for pl in &l.playlists {
        validate_playlist(pl, l)?;
    }
    Ok(())
}

struct Inner {
    lib: Arc<Library>,
    /// The library as last loaded or committed (live data patches do not touch it).
    saved: Arc<Library>,
    revision: u64,
}

/// The live-patchable data of a page: `(text, value, percent, points)` as one comparable value.
fn data_of(k: &PageKind) -> Option<PageData> {
    let mut d = PageData::default();
    match k {
        PageKind::Text { text, .. } => d.text = Some(text.clone()),
        PageKind::Icon { text, .. } => d.text = text.clone(),
        PageKind::Value { value, .. } => d.value = Some(value.clone()),
        PageKind::Progress { percent, .. } => d.percent = Some(*percent),
        PageKind::Graph { points, .. } => d.points = Some(points.clone()),
        PageKind::Image { .. } | PageKind::Clock { .. } => return None,
    }
    Some(d)
}

/// Copies `from`'s live data into `to` (same page type only).
fn copy_data(to: &mut PageKind, from: &PageKind) {
    match (to, from) {
        (PageKind::Text { text: a, .. }, PageKind::Text { text: b, .. }) => a.clone_from(b),
        (PageKind::Icon { text: a, .. }, PageKind::Icon { text: b, .. }) => a.clone_from(b),
        (PageKind::Value { value: a, .. }, PageKind::Value { value: b, .. }) => a.clone_from(b),
        (PageKind::Progress { percent: a, .. }, PageKind::Progress { percent: b, .. }) => *a = *b,
        (PageKind::Graph { points: a, .. }, PageKind::Graph { points: b, .. }) => a.clone_from(b),
        _ => {}
    }
}

pub struct LibraryStore {
    dir: PathBuf,
    inner: Mutex<Inner>,
    /// Serialises file writes; `inner` is held only to read or swap.
    write: Mutex<()>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl LibraryStore {
    pub fn open(dir: &Path) -> Self {
        let path = dir.join(FILE);
        let lib = match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<Library>(&bytes)
                .ok()
                .filter(|l| validate_library(l, &|_| true).is_ok())
                .unwrap_or_else(|| {
                    eprintln!("library: invalid {}, moving to .bad", path.display());
                    if let Err(e) = fs::rename(&path, dir.join("library.json.bad")) {
                        eprintln!("library: cannot move bad file: {e}");
                    }
                    Library::default()
                }),
            Err(e) => {
                if e.kind() != io::ErrorKind::NotFound {
                    eprintln!("library: cannot read {}: {e}", path.display());
                }
                Library::default()
            }
        };
        Self {
            dir: dir.to_path_buf(),
            write: Mutex::new(()),
            inner: Mutex::new(Inner {
                saved: Arc::new(lib.clone()),
                lib: Arc::new(lib),
                revision: 0,
            }),
        }
    }

    pub fn get(&self) -> Arc<Library> {
        lock(&self.inner).lib.clone()
    }

    /// Count a change made outside the library (media added or removed).
    pub fn bump(&self) {
        lock(&self.inner).revision += 1;
    }

    pub fn revision(&self) -> u64 {
        lock(&self.inner).revision
    }

    /// Apply `f` to a copy, persist atomically, then publish. `inner` is not held
    /// across the write; a `patch_data` landing meanwhile is carried over.
    fn commit(&self, f: impl FnOnce(&mut Library) -> Result<(), LibError>) -> Result<(), LibError> {
        let _w = lock(&self.write);
        let base = lock(&self.inner).lib.clone();
        let mut next = (*base).clone();
        f(&mut next)?;
        // A change that shrinks the library is always allowed, so a full one can be trimmed.
        let size = |l: &Library| serde_json::to_vec(l).map_or(0, |b| b.len());
        let grown = size(&next);
        if grown > MAX_LIBRARY_BYTES && grown > size(&base) {
            return Err(LibError::Full);
        }
        write_json_atomic(&self.dir, FILE, &next).map_err(|e| {
            eprintln!("library: write failed: {e}");
            LibError::Io(e.to_string())
        })?;
        let mut g = lock(&self.inner);
        g.saved = Arc::new(next.clone());
        if !Arc::ptr_eq(&g.lib, &base) {
            // Keep pages patched during the write, unless this commit changed them too.
            for cur in &g.lib.pages {
                let old = base.pages.iter().find(|p| p.id == cur.id);
                if old.is_some_and(|o| o != cur) {
                    if let Some(slot) = next.pages.iter_mut().find(|p| p.id == cur.id) {
                        if Some(&*slot) == old {
                            *slot = cur.clone();
                        }
                    }
                }
            }
        }
        g.lib = Arc::new(next);
        g.revision += 1;
        Ok(())
    }

    /// A PUT whose data fields equal the last saved ones (an editor echoing what it loaded)
    /// keeps the page's current live data; data that differs from the saved data is taken.
    pub fn put_page(
        &self,
        mut page: Page,
        media_exists: &dyn Fn(&str) -> bool,
    ) -> Result<(), LibError> {
        {
            let g = lock(&self.inner);
            let find = |l: &Library| l.pages.iter().find(|p| p.id == page.id).cloned();
            if let (Some(live), Some(saved)) = (find(&g.lib), find(&g.saved)) {
                let sent = data_of(&page.kind);
                if sent.is_some() && sent == data_of(&saved.kind) {
                    copy_data(&mut page.kind, &live.kind);
                }
            }
        }
        validate_page(&page, media_exists)?;
        self.commit(|lib| {
            match lib.pages.iter().position(|p| p.id == page.id) {
                Some(i) => lib.pages[i] = page,
                None => lib.pages.push(page),
            }
            Ok(())
        })
    }

    /// Replace everything with an already validated library.
    pub fn replace(&self, lib: Library) -> Result<(), LibError> {
        self.commit(|l| {
            *l = lib;
            Ok(())
        })
    }

    pub fn delete_page(&self, id: &str) -> Result<(), LibError> {
        self.commit(|lib| {
            if !lib.pages.iter().any(|p| p.id == id) {
                return Err(LibError::NotFound);
            }
            let users = lib.referrers(Ref::Page(id));
            if !users.is_empty() {
                return Err(LibError::InUse(users));
            }
            lib.pages.retain(|p| p.id != id);
            Ok(())
        })
    }

    pub fn put_playlist(&self, pl: Playlist) -> Result<(), LibError> {
        self.commit(|lib| {
            validate_playlist(&pl, lib)?;
            match lib.playlists.iter().position(|p| p.id == pl.id) {
                Some(i) => lib.playlists[i] = pl,
                None => lib.playlists.push(pl),
            }
            Ok(())
        })
    }

    pub fn delete_playlist(&self, id: &str) -> Result<(), LibError> {
        self.commit(|lib| {
            if !lib.playlists.iter().any(|p| p.id == id) {
                return Err(LibError::NotFound);
            }
            lib.playlists.retain(|p| p.id != id);
            Ok(())
        })
    }

    /// Update live data in memory only (no revision bump, event or write).
    pub fn patch_data(&self, id: &str, data: PageData) -> Result<Page, LibError> {
        let mut g = lock(&self.inner);
        let mut page = g
            .lib
            .pages
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .ok_or(LibError::NotFound)?;
        if data == PageData::default() {
            return Ok(page);
        }
        let lacks = |f: &str| bad(f, "not applicable to this page type");
        if let Some(t) = data.text {
            match &mut page.kind {
                PageKind::Text { text, .. } => *text = t,
                PageKind::Icon { text, .. } => *text = Some(t),
                _ => return Err(lacks("text")),
            }
        }
        if let Some(v) = data.value {
            match &mut page.kind {
                PageKind::Value { value, .. } => *value = v,
                _ => return Err(lacks("value")),
            }
        }
        if let Some(p) = data.percent {
            match &mut page.kind {
                PageKind::Progress { percent, .. } => *percent = p,
                _ => return Err(lacks("percent")),
            }
        }
        if let Some(pts) = data.points {
            match &mut page.kind {
                PageKind::Graph { points, .. } => *points = pts,
                _ => return Err(lacks("points")),
            }
        }
        validate_page(&page, &|_| true)?;
        let mut next = (*g.lib).clone();
        if let Some(slot) = next.pages.iter_mut().find(|p| p.id == id) {
            *slot = page.clone();
        }
        // RAM only: no revision bump, no library event, no SD write. The next structural
        // commit saves the then-current values; a restart before that restores the last saved ones.
        g.lib = Arc::new(next);
        Ok(page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: Rgb = Rgb { r: 1, g: 2, b: 3 };

    fn page(id: &str, kind: PageKind) -> Page {
        Page {
            id: id.into(),
            name: id.into(),
            duration_s: 10,
            kind,
        }
    }
    fn text(id: &str) -> Page {
        page(
            id,
            PageKind::Text {
                text: "hi\nthere".into(),
                color: C,
                icon: None,
            },
        )
    }
    fn progress(p: f32) -> Page {
        page(
            "p",
            PageKind::Progress {
                label: "l".into(),
                percent: p,
                color: C,
                bar: C,
            },
        )
    }
    fn graph(points: Vec<f32>) -> Page {
        page(
            "g",
            PageKind::Graph {
                label: "l".into(),
                points,
                color: C,
                min: None,
                max: None,
            },
        )
    }
    fn pl(id: &str, pages: &[&str]) -> Playlist {
        Playlist {
            id: id.into(),
            name: id.into(),
            items: pages
                .iter()
                .map(|p| PlaylistItem {
                    page: (*p).into(),
                    duration_s: None,
                })
                .collect(),
            ha: false,
        }
    }
    fn any(_: &str) -> bool {
        true
    }
    fn field(e: LibError) -> String {
        match e {
            LibError::Invalid(f) => f.field,
            e => panic!("{e:?}"),
        }
    }
    fn store() -> (tempfile::TempDir, LibraryStore) {
        let d = tempfile::tempdir().unwrap();
        let s = LibraryStore::open(d.path());
        (d, s)
    }

    #[test]
    fn page_kinds_roundtrip_json() {
        let kinds = [
            PageKind::Text {
                text: "t".into(),
                color: C,
                icon: Some("sun".into()),
            },
            PageKind::Value {
                label: "l".into(),
                value: "1".into(),
                unit: "C".into(),
                color: C,
                icon: None,
            },
            PageKind::Icon {
                icon: "sun".into(),
                text: None,
                color: C,
            },
            PageKind::Image { media: "m".into() },
            PageKind::Progress {
                label: "l".into(),
                percent: 5.0,
                color: C,
                bar: C,
            },
            PageKind::Graph {
                label: "l".into(),
                points: vec![1.0],
                color: C,
                min: None,
                max: Some(2.0),
            },
            PageKind::Clock {
                h24: true,
                seconds: false,
                date: true,
                color: C,
            },
        ];
        assert_eq!(kinds.len(), PAGE_TYPES.len());
        for (i, k) in kinds.into_iter().enumerate() {
            let p = page("x", k);
            let v = serde_json::to_value(&p).unwrap();
            assert_eq!(v["type"], PAGE_TYPES[i]);
            assert_eq!(serde_json::from_value::<Page>(v).unwrap(), p);
        }
    }

    #[test]
    fn limits_rejected() {
        let (_d, s) = store();
        assert_eq!(field(s.put_page(text("A b"), &any).unwrap_err()), "id");
        let long = page(
            "x",
            PageKind::Progress {
                label: "a".repeat(33),
                percent: 1.0,
                color: C,
                bar: C,
            },
        );
        assert_eq!(field(s.put_page(long, &any).unwrap_err()), "label");
        assert_eq!(
            field(s.put_page(graph(vec![0.0; 129]), &any).unwrap_err()),
            "points"
        );
        assert_eq!(
            field(s.put_page(graph(vec![f32::NAN]), &any).unwrap_err()),
            "points"
        );
        assert_eq!(
            field(s.put_page(progress(101.0), &any).unwrap_err()),
            "percent"
        );
        let mut z = text("z");
        z.duration_s = 0;
        assert_eq!(field(s.put_page(z, &any).unwrap_err()), "duration_s");
        s.put_page(text("a"), &any).unwrap();
        assert_eq!(field(s.put_playlist(pl("l", &[])).unwrap_err()), "items");
        assert_eq!(s.get().pages.len(), 1);
    }

    #[test]
    fn unknown_media_rejected() {
        let (_d, s) = store();
        let p = page("i", PageKind::Image { media: "m".into() });
        assert_eq!(
            field(s.put_page(p.clone(), &|_| false).unwrap_err()),
            "media"
        );
        s.put_page(p, &any).unwrap();
        assert_eq!(s.get().media_refs().into_iter().collect::<Vec<_>>(), ["m"]);
        assert_eq!(s.get().referrers(Ref::Media("m")), ["i"]);
    }

    #[test]
    fn playlist_needs_existing_pages() {
        let (_d, s) = store();
        let e = s.put_playlist(pl("l", &["nope"])).unwrap_err();
        assert_eq!(field(e), "items.0.page");
        s.put_page(text("a"), &any).unwrap();
        s.put_playlist(pl("l", &["a"])).unwrap();
    }

    #[test]
    fn delete_page_in_playlist_in_use() {
        let (_d, s) = store();
        s.put_page(text("a"), &any).unwrap();
        s.put_playlist(pl("l", &["a"])).unwrap();
        assert_eq!(
            s.delete_page("a").unwrap_err(),
            LibError::InUse(vec!["l".into()])
        );
        assert_eq!(s.delete_page("zz").unwrap_err(), LibError::NotFound);
        s.delete_playlist("l").unwrap();
        s.delete_page("a").unwrap();
        assert!(s.get().pages.is_empty());
    }

    #[test]
    fn patch_wrong_field_rejected() {
        let (_d, s) = store();
        s.put_page(text("a"), &any).unwrap();
        let before = s.revision();
        let d = PageData {
            percent: Some(5.0),
            ..Default::default()
        };
        assert_eq!(field(s.patch_data("a", d).unwrap_err()), "percent");
        assert_eq!(s.revision(), before);
        let d = PageData {
            text: Some("new".into()),
            ..Default::default()
        };
        let p = s.patch_data("a", d).unwrap();
        assert!(matches!(p.kind, PageKind::Text { ref text, .. } if text == "new"));
        let d = PageData {
            text: Some("x".into()),
            ..Default::default()
        };
        assert_eq!(s.patch_data("nope", d).unwrap_err(), LibError::NotFound);
    }

    #[test]
    fn patch_is_ram_only() {
        let (d, s) = store();
        s.put_page(progress(1.0), &any).unwrap();
        let f = d.path().join(FILE);
        let before = fs::read(&f).unwrap();
        let rev = s.revision();
        let data = PageData {
            percent: Some(50.0),
            ..Default::default()
        };
        s.patch_data("p", data).unwrap();
        assert_eq!(s.revision(), rev);
        assert_eq!(fs::read(&f).unwrap(), before);
        assert!(
            matches!(s.get().pages[0].kind, PageKind::Progress { percent, .. } if percent == 50.0)
        );
        // A structural change bumps the revision and saves the current values.
        s.put_page(text("a"), &any).unwrap();
        assert_eq!(s.revision(), rev + 1);
        assert_ne!(fs::read(&f).unwrap(), before);
    }

    #[test]
    fn put_keeps_live_data_unless_data_was_edited() {
        let (_d, s) = store();
        s.put_page(progress(1.0), &any).unwrap();
        let live = PageData {
            percent: Some(50.0),
            ..Default::default()
        };
        s.patch_data("p", live).unwrap();
        let pct = |s: &LibraryStore| match s.get().pages[0].kind {
            PageKind::Progress { percent, .. } => percent,
            _ => unreachable!(),
        };
        // A stale copy (saved data) with a new name: the name changes, live data stays.
        let mut renamed = progress(1.0);
        renamed.name = "renamed".into();
        s.put_page(renamed, &any).unwrap();
        assert_eq!(s.get().pages[0].name, "renamed");
        assert_eq!(pct(&s), 50.0);
        // The commit saved 50, so now 50 is the baseline; an edited value is taken.
        s.put_page(progress(70.0), &any).unwrap();
        assert_eq!(pct(&s), 70.0);
    }

    #[test]
    fn reopen_roundtrip() {
        let (d, s) = store();
        s.put_page(text("a"), &any).unwrap();
        s.put_playlist(pl("l", &["a"])).unwrap();
        let again = LibraryStore::open(d.path());
        assert_eq!(*again.get(), *s.get());
    }

    #[test]
    fn corrupt_file_falls_back() {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join(FILE), "{").unwrap();
        let s = LibraryStore::open(d.path());
        assert_eq!(*s.get(), Library::default());
        assert!(d.path().join("library.json.bad").exists());
    }

    #[test]
    fn revision_increments_on_change() {
        let (_d, s) = store();
        assert_eq!(s.revision(), 0);
        s.put_page(text("a"), &any).unwrap();
        assert_eq!(s.revision(), 1);
        assert!(s.put_page(text("A"), &any).is_err());
        assert_eq!(s.revision(), 1);
        s.delete_page("a").unwrap();
        assert_eq!(s.revision(), 2);
    }

    #[test]
    fn counts_are_not_limited() {
        let (_d, s) = store();
        for i in 0..120 {
            s.put_page(text(&format!("p{i}")), &any).unwrap();
        }
        for i in 0..40 {
            s.put_playlist(pl(&format!("l{i}"), &["p0"])).unwrap();
        }
        let many: Vec<&str> = (0..100).map(|_| "p0").collect();
        s.put_playlist(pl("big", &many)).unwrap();
        assert_eq!(s.get().pages.len(), 120);
        assert_eq!(s.get().playlists.len(), 41);
    }

    #[test]
    fn library_size_guard_is_library_full() {
        let (_d, s) = store();
        let mut big = text("b");
        if let PageKind::Text { text, .. } = &mut big.kind {
            *text = "x".repeat(200);
        }
        let lib = Library {
            pages: (0..MAX_LIBRARY_BYTES / 150)
                .map(|i| Page {
                    id: format!("p{i}"),
                    ..big.clone()
                })
                .collect(),
            playlists: vec![],
        };
        assert_eq!(s.replace(lib).unwrap_err(), LibError::Full);
        assert!(s.get().pages.is_empty());
        s.put_page(text("a"), &any).unwrap();
    }

    #[test]
    fn ha_flag_defaults_true_when_missing_and_roundtrips() {
        let old: Playlist = serde_json::from_str(
            r#"{"id":"a","name":"A","items":[{"page":"p","duration_s":null}]}"#,
        )
        .unwrap();
        assert!(old.ha);
        let lib: Library =
            serde_json::from_str(r#"{"pages":[],"playlists":[{"id":"a","name":"A","items":[]}]}"#)
                .unwrap();
        assert!(lib.playlists[0].ha);
        let (_d, s) = store();
        s.put_page(text("a"), &any).unwrap();
        s.put_playlist(pl("x", &["a"])).unwrap();
        assert!(!s.get().playlists[0].ha);
        let mut p = pl("x", &["a"]);
        p.ha = true;
        s.put_playlist(p).unwrap();
        assert!(s.get().playlists[0].ha);
    }

    #[test]
    fn oversized_file_treated_as_corrupt() {
        let d = tempfile::tempdir().unwrap();
        let lib = Library {
            pages: vec![text("A b")],
            playlists: vec![],
        };
        fs::write(d.path().join(FILE), serde_json::to_vec(&lib).unwrap()).unwrap();
        let s = LibraryStore::open(d.path());
        assert!(s.get().pages.is_empty());
        assert!(d.path().join("library.json.bad").exists());
    }

    #[test]
    fn single_line_fields_and_graph_bounds() {
        let (_d, s) = store();
        let mut p = progress(1.0);
        if let PageKind::Progress { label, .. } = &mut p.kind {
            *label = "a\nb".into();
        }
        assert_eq!(field(s.put_page(p, &any).unwrap_err()), "label");
        let mut g = graph(vec![]);
        if let PageKind::Graph { min, max, .. } = &mut g.kind {
            *min = Some(5.0);
            *max = Some(5.0);
        }
        assert_eq!(field(s.put_page(g, &any).unwrap_err()), "max");
    }
}
