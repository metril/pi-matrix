//! Display resolver: notification queue, playlist rotation and content priority. Pure; no I/O.

use crate::library::{Library, PageKind, PlaylistItem};
use crate::lw::{LwMode, LwPlaylist};
use crate::models::{Content, FieldError, Rgb};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use thiserror::Error;
use utoipa::ToSchema;

pub const MAX_QUEUE: usize = 16;
const MAX_TEXT: usize = 200;

fn default_duration() -> u16 {
    10
}

fn white() -> Rgb {
    Rgb {
        r: 255,
        g: 255,
        b: 255,
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct Notification {
    pub text: Option<String>,
    #[serde(default = "white")]
    pub color: Rgb,
    pub icon: Option<String>,
    pub image: Option<String>,
    #[serde(default = "default_duration")]
    pub duration_s: u16,
    #[serde(default)]
    pub urgent: bool,
}

impl Notification {
    pub fn validate(&self) -> Result<(), FieldError> {
        if self.text.is_none() && self.image.is_none() {
            return Err(FieldError::new("text", "text or image required"));
        }
        if let Some(t) = &self.text {
            if t.chars().count() > MAX_TEXT {
                return Err(FieldError::new("text", "at most 200 characters"));
            }
            if t.chars().any(char::is_control) {
                return Err(FieldError::new("text", "control characters not allowed"));
            }
        }
        if !(1..=3600).contains(&self.duration_s) {
            return Err(FieldError::new("duration_s", "must be 1-3600"));
        }
        Ok(())
    }
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct NotificationInfo {
    pub id: u64,
    pub notification: Notification,
    /// Milliseconds since the controller started; `None` while still queued.
    pub shown_at: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("notification queue full")]
pub struct QueueFull;

#[derive(Debug, Clone, PartialEq, Error)]
pub enum NotifyError {
    #[error("{0}")]
    Invalid(FieldError),
    #[error(transparent)]
    Full(#[from] QueueFull),
}

/// Built-in Living Window playlist ids.
fn lw_playlist(id: &str) -> Option<LwPlaylist> {
    match id {
        "lw-auto" => Some(LwPlaylist::Auto),
        "lw-home" => Some(LwPlaylist::Home),
        "lw-night" => Some(LwPlaylist::Night),
        "lw-laundry" => Some(LwPlaylist::Laundry),
        "lw-ride" => Some(LwPlaylist::Ride),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum StepDir {
    Next,
    Prev,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum StepResult {
    Notification { id: u64 },
    Page { idx: u32, count: u32, page: String },
    Lw,
    None,
}

/// What the engine draws.
#[derive(Clone, Debug, PartialEq)]
pub enum Drawable {
    Content(Content),
    Page(PageKind),
    Notification(Notification),
    Lw(LwMode),
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Override,
    Notification,
    Page,
    Playlist,
    Content,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct DisplayStatus {
    pub source: Source,
    pub page: Option<String>,
    pub playlist: Option<String>,
    pub notification: Option<u64>,
    pub queued: u32,
    /// Position among the playlist's present pages (0-based) and their count.
    #[serde(default)]
    pub page_index: Option<u32>,
    #[serde(default)]
    pub page_count: Option<u32>,
    /// The user paused the display (playlists and the Living Window hold; notifications still show).
    #[serde(default)]
    pub paused: bool,
    /// Unix seconds when a timed pause ends; absent for an open pause. A past time is never reported.
    #[serde(default)]
    pub paused_until: Option<i64>,
    /// Milliseconds left of the current playlist item, as of this status (frozen while paused).
    /// Only playlists report it. It is not republished as it counts down: clients count on from
    /// the moment the status arrived, and a new status comes with every page change or pause change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item_remaining_ms: Option<u32>,
}

impl DisplayStatus {
    pub fn idle() -> Self {
        Self {
            source: Source::Content,
            page: None,
            playlist: None,
            notification: None,
            queued: 0,
            page_index: None,
            page_count: None,
            paused: false,
            paused_until: None,
            item_remaining_ms: None,
        }
    }
}

/// A user pause: playlist and page clocks stand still until it ends.
/// Jitter or slewing below this many seconds does not change the reported end.
const SHOWN_SLACK_S: i64 = 2;

struct Hold {
    /// The last time the clocks were carried forward.
    last: Instant,
    until: Option<Instant>,
    /// The end last reported; kept while the new one is within `SHOWN_SLACK_S` of it.
    shown: Option<i64>,
}

struct Showing {
    id: u64,
    n: Notification,
    start: Instant,
}

struct PlState {
    id: String,
    items: Vec<PlaylistItem>,
    idx: usize,
    start: Instant,
    /// Time the pause has held `start` back since this item began; the renderer's start is `start - skew`.
    skew: Duration,
}

pub struct Display {
    boot: Instant,
    next_id: u64,
    queue: VecDeque<(u64, Notification)>,
    showing: Option<Showing>,
    /// Start of the first notification of the current run, and end of the latest one.
    pause: Option<(Instant, Instant)>,
    hold: Option<Hold>,
    base: Option<(Content, Instant)>,
    pl: Option<PlState>,
}

impl Default for Display {
    fn default() -> Self {
        Self::new()
    }
}

impl Display {
    pub fn new() -> Self {
        Self {
            boot: Instant::now(),
            next_id: 1,
            queue: VecDeque::new(),
            showing: None,
            pause: None,
            hold: None,
            base: None,
            pl: None,
        }
    }

    fn total(&self) -> usize {
        self.queue.len() + usize::from(self.showing.is_some())
    }

    /// Index after the last urgent entry (urgent items keep FIFO among themselves).
    fn urgent_end(&self) -> usize {
        self.queue.iter().take_while(|(_, n)| n.urgent).count()
    }

    pub fn notify(&mut self, n: Notification) -> Result<u64, QueueFull> {
        if self.total() >= MAX_QUEUE {
            return Err(QueueFull);
        }
        let id = self.next_id;
        self.next_id += 1;
        if n.urgent {
            if self.showing.as_ref().is_some_and(|s| !s.n.urgent) {
                if let Some(s) = self.showing.take() {
                    let at = self.urgent_end();
                    self.queue.insert(at, (s.id, s.n));
                }
            }
            let at = self.urgent_end();
            self.queue.insert(at, (id, n));
        } else {
            self.queue.push_back((id, n));
        }
        Ok(id)
    }

    pub fn dismiss(&mut self, id: u64) -> bool {
        self.dismiss_at(Instant::now(), id)
    }

    pub fn dismiss_at(&mut self, now: Instant, id: u64) -> bool {
        if self.showing.as_ref().is_some_and(|s| s.id == id) {
            self.finish_showing(now);
            return true;
        }
        let before = self.queue.len();
        self.queue.retain(|(i, _)| *i != id);
        self.queue.len() != before
    }

    pub fn clear(&mut self) {
        self.clear_at(Instant::now());
    }

    pub fn clear_at(&mut self, now: Instant) {
        self.queue.clear();
        if self.showing.is_some() {
            self.finish_showing(now);
        }
    }

    /// Ends the showing notification; the playlist pause ends at `now`, or at the planned end if earlier.
    fn finish_showing(&mut self, now: Instant) {
        if let Some(s) = self.showing.take() {
            let planned = s.start + Duration::from_secs(u64::from(s.n.duration_s));
            let end = planned.min(now.max(s.start));
            if let Some(p) = &mut self.pause {
                p.1 = end;
            }
        }
    }

    /// Carries the playlist and page clocks forward while paused, and ends a timed pause that is due.
    /// The one place a pause expires.
    pub fn hold_tick(&mut self, now: Instant) {
        let Some(h) = &mut self.hold else { return };
        let d = now.saturating_duration_since(h.last);
        h.last = h.last.max(now);
        let due = h.until.is_some_and(|t| now >= t);
        if let Some(p) = &mut self.pl {
            p.start += d;
            p.skew += d;
        }
        if due {
            self.hold = None;
            if let Some(p) = &mut self.pause {
                p.0 = now;
            }
        }
    }

    /// Starts or ends the user pause. `minutes` (already validated) bounds it.
    pub fn set_hold(&mut self, now: Instant, on: bool, minutes: Option<u32>) {
        self.hold_tick(now);
        if !on {
            if self.hold.take().is_some() {
                if let Some(p) = &mut self.pause {
                    p.0 = now;
                }
            }
            return;
        }
        let until = minutes.map(|m| now + Duration::from_secs(u64::from(m) * 60));
        if let Some(h) = &mut self.hold {
            h.until = until;
            h.shown = None;
            return;
        }
        // Settle the notification freeze first, so the hold neither double-counts nor drops it.
        if self.showing.is_some() {
            if let Some(p) = &mut self.pause {
                if let Some(pl) = &mut self.pl {
                    pl.start += now.saturating_duration_since(p.0);
                }
                p.0 = now;
            }
        } else if let Some((from, to)) = self.pause.take() {
            if let Some(pl) = &mut self.pl {
                pl.start += to.saturating_duration_since(from);
            }
        }
        self.hold = Some(Hold {
            last: now,
            until,
            shown: None,
        });
    }

    /// Moves the end of a timed pause by `delta_min` minutes from the time left, keeping the
    /// result within 1-1440 minutes. Returns false (nothing changed) unless a timed pause runs.
    pub fn adjust_hold(&mut self, now: Instant, delta_min: i32) -> bool {
        self.hold_tick(now);
        let Some(h) = &mut self.hold else {
            return false;
        };
        let Some(until) = h.until else {
            return false;
        };
        let d = Duration::from_secs(u64::from(delta_min.unsigned_abs()) * 60);
        let moved = if delta_min >= 0 {
            until + d
        } else {
            until.checked_sub(d).unwrap_or(now)
        };
        h.until = Some(moved.clamp(
            now + Duration::from_secs(60),
            now + Duration::from_secs(1440 * 60),
        ));
        h.shown = None;
        true
    }

    /// Whether the display is paused, and the wall-clock end of a timed pause still ahead.
    /// The end is the time left on the monotonic clock added to the wall clock now, so it
    /// corrects itself once the clock syncs; a time not in the future is never reported.
    pub fn held(&mut self, now: Instant, utc: f64) -> (bool, Option<i64>) {
        let Some(h) = &mut self.hold else {
            return (false, None);
        };
        let end = h.until.and_then(|t| {
            let left = t.checked_duration_since(now)?;
            let at = (utc + left.as_secs_f64()).round() as i64;
            (at > utc as i64).then_some(at)
        });
        // Keep the last reported end unless the clock really moved, so frames do not flip it.
        h.shown = match (end, h.shown) {
            (Some(e), Some(p)) if (e - p).abs() <= SHOWN_SLACK_S && p > utc as i64 => Some(p),
            _ => end,
        };
        (true, h.shown)
    }

    /// Notifications waiting (not the one showing).
    pub fn pending(&self) -> u32 {
        self.queue.len() as u32
    }

    pub fn queue(&self) -> Vec<NotificationInfo> {
        let ms = |t: Instant| t.saturating_duration_since(self.boot).as_millis() as u64;
        self.showing
            .iter()
            .map(|s| NotificationInfo {
                id: s.id,
                notification: s.n.clone(),
                shown_at: Some(ms(s.start)),
            })
            .chain(self.queue.iter().map(|(id, n)| NotificationInfo {
                id: *id,
                notification: n.clone(),
                shown_at: None,
            }))
            .collect()
    }

    pub fn resolve(
        &mut self,
        now: Instant,
        base: &Content,
        lib: &Library,
        lw_enabled: bool,
    ) -> (Drawable, Instant, DisplayStatus) {
        self.hold_tick(now);
        if let Some(s) = &self.showing {
            if now >= s.start + Duration::from_secs(u64::from(s.n.duration_s)) {
                self.finish_showing(now);
            }
        }
        if self.showing.is_none() {
            if let Some((id, n)) = self.queue.pop_front() {
                self.pause.get_or_insert((now, now));
                self.showing = Some(Showing { id, n, start: now });
            } else if let Some((from, to)) = self.pause.take() {
                // Playlist time does not run while notifications are up (a user pause already holds it).
                if let (Some(p), None) = (&mut self.pl, &self.hold) {
                    p.start += to.saturating_duration_since(from);
                }
            }
        }
        let queued = self.queue.len() as u32;
        if let Some(s) = &self.showing {
            return (
                Drawable::Notification(s.n.clone()),
                s.start,
                DisplayStatus {
                    source: Source::Notification,
                    notification: Some(s.id),
                    queued,
                    ..DisplayStatus::idle()
                },
            );
        }
        let (d, t0, mut st) = self.resolve_base(now, base, lib, lw_enabled);
        st.queued = queued;
        (d, t0, st)
    }

    /// Manual step. Notifications: next dismisses, prev does nothing. Classic playlists move one
    /// present page (wrapping) and restart the dwell. Living Window playlists are the scheduler's.
    pub fn step(
        &mut self,
        now: Instant,
        dir: StepDir,
        base: &Content,
        lib: &Library,
        lw_enabled: bool,
    ) -> StepResult {
        self.hold_tick(now);
        if let Some(s) = &self.showing {
            let id = s.id;
            if dir == StepDir::Prev {
                return StepResult::None;
            }
            self.finish_showing(now);
            return StepResult::Notification { id };
        }
        let Content::Playlist { id } = base else {
            return StepResult::None;
        };
        if lw_playlist(id).is_some() && lw_enabled {
            return StepResult::Lw;
        }
        let (_, _, st) = self.resolve_playlist(now, id, lib);
        let Some(pl) = &mut self.pl else {
            return StepResult::None;
        };
        let count = st.page_count.unwrap_or(0);
        if count < 2 {
            return StepResult::None;
        }
        let n = pl.items.len();
        let present = |i: usize| lib.pages.iter().any(|p| p.id == pl.items[i].page);
        let mut i = pl.idx % n;
        loop {
            i = match dir {
                StepDir::Next => (i + 1) % n,
                StepDir::Prev => (i + n - 1) % n,
            };
            if present(i) {
                break;
            }
        }
        pl.idx = i;
        pl.start = now;
        pl.skew = Duration::ZERO;
        let page = pl.items[i].page.clone();
        let idx = (0..i).filter(|&j| present(j)).count() as u32;
        StepResult::Page { idx, count, page }
    }

    fn base_start(&mut self, now: Instant, base: &Content) -> Instant {
        match &self.base {
            Some((c, t)) if c == base => *t,
            _ => {
                self.base = Some((base.clone(), now));
                now
            }
        }
    }

    fn resolve_base(
        &mut self,
        now: Instant,
        base: &Content,
        lib: &Library,
        lw_enabled: bool,
    ) -> (Drawable, Instant, DisplayStatus) {
        let t0 = self.base_start(now, base);
        if !matches!(base, Content::Playlist { .. }) {
            self.pl = None;
        }
        let blank = |source, page, playlist| {
            (
                Drawable::Content(Content::Blank),
                t0,
                DisplayStatus {
                    source,
                    page,
                    playlist,
                    ..DisplayStatus::idle()
                },
            )
        };
        match base {
            Content::Page { id } => match lib.pages.iter().find(|p| p.id == *id) {
                Some(p) => (
                    Drawable::Page(p.kind.clone()),
                    t0,
                    DisplayStatus {
                        source: Source::Page,
                        page: Some(id.clone()),
                        ..DisplayStatus::idle()
                    },
                ),
                None => blank(Source::Page, Some(id.clone()), None),
            },
            Content::Playlist { id } => match lw_playlist(id).filter(|_| lw_enabled) {
                Some(p) => (
                    Drawable::Lw(LwMode::Playlist(p)),
                    t0,
                    DisplayStatus {
                        source: Source::Playlist,
                        playlist: Some(id.clone()),
                        ..DisplayStatus::idle()
                    },
                ),
                None => self.resolve_playlist(now, id, lib),
            },
            c => (Drawable::Content(c.clone()), t0, DisplayStatus::idle()),
        }
    }

    fn resolve_playlist(
        &mut self,
        now: Instant,
        id: &str,
        lib: &Library,
    ) -> (Drawable, Instant, DisplayStatus) {
        let status =
            |page: Option<String>, pos: Option<(u32, u32)>, left: Option<u32>| DisplayStatus {
                source: Source::Playlist,
                page,
                playlist: Some(id.to_string()),
                page_index: pos.map(|p| p.0),
                page_count: pos.map(|p| p.1),
                item_remaining_ms: left,
                ..DisplayStatus::idle()
            };
        let items: &[PlaylistItem] = lib
            .playlists
            .iter()
            .find(|p| p.id == id)
            .map_or(&[], |p| &p.items);
        let stale = self
            .pl
            .as_ref()
            .is_none_or(|p| p.id != id || p.items != items);
        if stale {
            self.pl = Some(PlState {
                id: id.to_string(),
                items: items.to_vec(),
                idx: 0,
                start: now,
                skew: Duration::ZERO,
            });
        }
        let Some(pl) = &mut self.pl else {
            return (
                Drawable::Content(Content::Blank),
                now,
                status(None, None, None),
            );
        };
        // (index, page, seconds) of items whose page exists.
        let dur = |i: usize| -> Option<u64> {
            let it = &pl.items[i];
            lib.pages
                .iter()
                .find(|p| p.id == it.page)
                .map(|p| u64::from(it.duration_s.unwrap_or(p.duration_s).max(1)))
        };
        let n = pl.items.len();
        let total: u64 = (0..n).filter_map(dur).sum();
        if total == 0 {
            pl.start = now;
            pl.skew = Duration::ZERO;
            return (
                Drawable::Content(Content::Blank),
                now,
                status(None, None, None),
            );
        }
        let mut elapsed = now.saturating_duration_since(pl.start).as_secs_f64();
        let cycles = (elapsed / total as f64).floor();
        if cycles >= 1.0 {
            pl.start += Duration::from_secs(cycles as u64 * total);
            pl.skew = Duration::ZERO;
            elapsed -= cycles * total as f64;
        }
        // First present item at or after the cursor.
        let mut i = pl.idx % n;
        while dur(i).is_none() {
            i = (i + 1) % n;
        }
        loop {
            let d = dur(i).unwrap_or(1);
            if elapsed < d as f64 {
                break;
            }
            elapsed -= d as f64;
            pl.start += Duration::from_secs(d);
            pl.skew = Duration::ZERO;
            i = (i + 1) % n;
            while dur(i).is_none() {
                i = (i + 1) % n;
            }
        }
        pl.idx = i;
        let pos = (0..i).filter(|&j| dur(j).is_some()).count() as u32;
        let count = (0..n).filter(|&j| dur(j).is_some()).count() as u32;
        let page = lib.pages.iter().find(|p| p.id == pl.items[i].page);
        match page {
            Some(p) => (
                Drawable::Page(p.kind.clone()),
                // The animation clock runs on while the dwell is held.
                pl.start.checked_sub(pl.skew).unwrap_or(pl.start),
                status(
                    Some(p.id.clone()),
                    Some((pos, count)),
                    Some(((dur(i).unwrap_or(1) as f64 - elapsed).max(0.0) * 1000.0).round() as u32),
                ),
            ),
            None => (
                Drawable::Content(Content::Blank),
                now,
                status(None, None, None),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{Page, Playlist};

    fn page(id: &str, dur: u16) -> Page {
        Page {
            id: id.into(),
            name: id.into(),
            duration_s: dur,
            kind: PageKind::Text {
                text: id.into(),
                color: white(),
                icon: None,
            },
        }
    }

    fn lib(items: &[(&str, Option<u16>)], pages: &[(&str, u16)]) -> Library {
        Library {
            pages: pages.iter().map(|(i, d)| page(i, *d)).collect(),
            playlists: vec![Playlist {
                id: "pl".into(),
                name: "pl".into(),
                items: items
                    .iter()
                    .map(|(p, d)| PlaylistItem {
                        page: (*p).into(),
                        duration_s: *d,
                    })
                    .collect(),
                ha: false,
            }],
        }
    }

    fn pl() -> Content {
        Content::Playlist { id: "pl".into() }
    }

    fn note(t: &str, secs: u16, urgent: bool) -> Notification {
        Notification {
            text: Some(t.into()),
            color: white(),
            icon: None,
            image: None,
            duration_s: secs,
            urgent,
        }
    }

    fn shown_text(d: &Drawable) -> String {
        match d {
            Drawable::Notification(n) => n.text.clone().unwrap(),
            Drawable::Page(PageKind::Text { text, .. }) => text.clone(),
            other => panic!("unexpected {other:?}"),
        }
    }

    fn at(t0: Instant, s: u64) -> Instant {
        t0 + Duration::from_secs(s)
    }

    #[test]
    fn playlist_advances_by_duration() {
        let l = lib(&[("a", None), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        let r = d.resolve(t0, &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "a");
        assert_eq!(r.2.playlist.as_deref(), Some("pl"));
        assert_eq!(r.2.page.as_deref(), Some("a"));
        let r = d.resolve(at(t0, 9), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "a");
        let r = d.resolve(at(t0, 10), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "b");
        assert_eq!(r.1, at(t0, 10));
        let r = d.resolve(at(t0, 20), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "a");
        assert_eq!(r.1, at(t0, 20));
        // long gap wraps by whole cycles
        let r = d.resolve(at(t0, 1000 * 20 + 12), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "b");
    }

    #[test]
    fn item_duration_overrides_page() {
        let l = lib(&[("a", Some(3)), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        assert_eq!(shown_text(&d.resolve(at(t0, 2), &pl(), &l, false).0), "a");
        assert_eq!(shown_text(&d.resolve(at(t0, 3), &pl(), &l, false).0), "b");
        assert_eq!(shown_text(&d.resolve(at(t0, 13), &pl(), &l, false).0), "a");
    }

    #[test]
    fn missing_page_skipped_empty_blank() {
        let l = lib(&[("gone", None), ("b", Some(5))], &[("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        assert_eq!(shown_text(&d.resolve(t0, &pl(), &l, false).0), "b");
        assert_eq!(shown_text(&d.resolve(at(t0, 6), &pl(), &l, false).0), "b");
        let l = lib(&[("gone", None)], &[]);
        let r = d.resolve(at(t0, 7), &pl(), &l, false);
        assert_eq!(r.0, Drawable::Content(Content::Blank));
        let l = lib(&[], &[]);
        assert_eq!(
            d.resolve(at(t0, 8), &pl(), &l, false).0,
            Drawable::Content(Content::Blank)
        );
        let r = d.resolve(at(t0, 8), &Content::Page { id: "x".into() }, &l, false);
        assert_eq!(r.0, Drawable::Content(Content::Blank));
    }

    #[test]
    fn playlist_restarts_when_items_change() {
        let l = lib(&[("a", None), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        assert_eq!(shown_text(&d.resolve(at(t0, 12), &pl(), &l, false).0), "b");
        let l2 = lib(&[("b", None), ("a", None)], &[("a", 10), ("b", 10)]);
        assert_eq!(shown_text(&d.resolve(at(t0, 13), &pl(), &l2, false).0), "b");
        assert_eq!(shown_text(&d.resolve(at(t0, 22), &pl(), &l2, false).0), "b");
        assert_eq!(shown_text(&d.resolve(at(t0, 23), &pl(), &l2, false).0), "a");
    }

    #[test]
    fn notification_beats_playlist_then_returns() {
        let l = lib(&[("a", None), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        let id = d.notify(note("hey", 3, false)).unwrap();
        let r = d.resolve(at(t0, 5), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "hey");
        assert_eq!(r.2.source, Source::Notification);
        assert_eq!(r.2.notification, Some(id));
        assert!(d.queue()[0].shown_at.is_some());
        // after it ends the playlist is still on item a, with its remaining time
        let r = d.resolve(at(t0, 8), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "a");
        assert_eq!(r.2.source, Source::Playlist);
        assert_eq!(shown_text(&d.resolve(at(t0, 12), &pl(), &l, false).0), "a");
        assert_eq!(shown_text(&d.resolve(at(t0, 13), &pl(), &l, false).0), "b");
    }

    #[test]
    fn early_dismiss_resumes_playlist_immediately() {
        let l = lib(&[("a", None), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        let id = d.notify(note("long", 60, false)).unwrap();
        d.resolve(at(t0, 2), &pl(), &l, false);
        assert!(d.dismiss_at(at(t0, 3), id));
        // playlist was 2 s into item a; paused 1 s -> a until t=11, b from 11
        assert_eq!(shown_text(&d.resolve(at(t0, 4), &pl(), &l, false).0), "a");
        assert_eq!(shown_text(&d.resolve(at(t0, 10), &pl(), &l, false).0), "a");
        let r = d.resolve(at(t0, 11), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "b");
        // clear behaves the same
        let id2 = d.notify(note("long", 60, false)).unwrap();
        d.resolve(at(t0, 12), &pl(), &l, false);
        let _ = id2;
        d.clear_at(at(t0, 13));
        let r = d.resolve(at(t0, 14), &pl(), &l, false);
        assert_eq!(r.2.source, Source::Playlist);
        assert_eq!(r.1, at(t0, 12));
    }

    #[test]
    fn notifications_fifo() {
        let l = Library::default();
        let (mut d, t0) = (Display::new(), Instant::now());
        for t in ["one", "two", "three"] {
            d.notify(note(t, 2, false)).unwrap();
        }
        assert_eq!(d.queue().len(), 3);
        assert_eq!(
            shown_text(&d.resolve(t0, &Content::Blank, &l, false).0),
            "one"
        );
        let r = d.resolve(at(t0, 1), &Content::Blank, &l, false);
        assert_eq!(r.2.queued, 2);
        assert_eq!(
            shown_text(&d.resolve(at(t0, 2), &Content::Blank, &l, false).0),
            "two"
        );
        assert_eq!(
            shown_text(&d.resolve(at(t0, 4), &Content::Blank, &l, false).0),
            "three"
        );
        let r = d.resolve(at(t0, 6), &Content::Blank, &l, false);
        assert_eq!(r.0, Drawable::Content(Content::Blank));
        assert_eq!(r.2, DisplayStatus::idle());
    }

    #[test]
    fn urgent_jumps_and_preempts() {
        let l = Library::default();
        let (mut d, t0) = (Display::new(), Instant::now());
        d.notify(note("a", 5, false)).unwrap();
        d.notify(note("b", 5, false)).unwrap();
        assert_eq!(
            shown_text(&d.resolve(t0, &Content::Blank, &l, false).0),
            "a"
        );
        d.notify(note("u1", 5, true)).unwrap();
        d.notify(note("u2", 5, true)).unwrap();
        // u1 preempts a; a is requeued ahead of b, behind urgents
        assert_eq!(
            shown_text(&d.resolve(at(t0, 1), &Content::Blank, &l, false).0),
            "u1"
        );
        let order: Vec<_> = d
            .queue()
            .iter()
            .map(|i| i.notification.text.clone().unwrap())
            .collect();
        assert_eq!(order, ["u1", "u2", "a", "b"]);
        // an urgent showing is not preempted
        d.notify(note("u3", 5, true)).unwrap();
        assert_eq!(
            shown_text(&d.resolve(at(t0, 2), &Content::Blank, &l, false).0),
            "u1"
        );
        let seq: Vec<_> = (0..4)
            .map(|k| shown_text(&d.resolve(at(t0, 7 + 5 * k), &Content::Blank, &l, false).0))
            .collect();
        assert_eq!(seq, ["u2", "u3", "a", "b"]);
    }

    #[test]
    fn queue_full_at_17_and_drains_in_order() {
        let l = Library::default();
        let (mut d, t0) = (Display::new(), Instant::now());
        for i in 0..16 {
            d.notify(note(&format!("n{i}"), 1, i == 15)).unwrap();
        }
        assert_eq!(d.notify(note("x", 1, false)), Err(QueueFull));
        assert_eq!(d.notify(note("x", 1, true)), Err(QueueFull));
        assert_eq!(d.queue().len(), 16);
        let mut seen = vec![];
        for k in 0..16 {
            seen.push(shown_text(
                &d.resolve(at(t0, k), &Content::Blank, &l, false).0,
            ));
        }
        assert_eq!(seen[0], "n15");
        assert_eq!(seen[1], "n0");
        assert_eq!(seen[15], "n14");
        // preempting a showing one does not grow the queue
        let mut d = Display::new();
        for _ in 0..15 {
            d.notify(note("a", 1, false)).unwrap();
        }
        d.resolve(t0, &Content::Blank, &l, false);
        d.notify(note("u", 1, true)).unwrap();
        assert_eq!(d.queue().len(), 16);
    }

    #[test]
    fn dismiss_and_clear() {
        let l = Library::default();
        let (mut d, t0) = (Display::new(), Instant::now());
        let a = d.notify(note("a", 5, false)).unwrap();
        let b = d.notify(note("b", 5, false)).unwrap();
        d.resolve(t0, &Content::Blank, &l, false);
        assert!(d.dismiss(a));
        assert!(!d.dismiss(a));
        assert_eq!(
            shown_text(&d.resolve(at(t0, 1), &Content::Blank, &l, false).0),
            "b"
        );
        assert!(d.dismiss(b));
        d.notify(note("c", 5, false)).unwrap();
        d.clear();
        assert!(d.queue().is_empty());
    }

    #[test]
    fn validate_rules() {
        assert!(note("a", 10, false).validate().is_ok());
        let mut n = note("a", 10, false);
        n.text = None;
        assert!(n.validate().is_err());
        n.image = Some("m".into());
        assert!(n.validate().is_ok());
        assert!(note("a", 0, false).validate().is_err());
        assert!(note("a", 3601, false).validate().is_err());
        assert!(note(&"x".repeat(201), 5, false).validate().is_err());
    }

    #[test]
    fn lw_playlists_resolve_only_when_enabled() {
        let l = lib(&[("a", None)], &[("a", 10)]);
        let t0 = Instant::now();
        for (id, want) in [
            ("lw-auto", LwPlaylist::Auto),
            ("lw-home", LwPlaylist::Home),
            ("lw-night", LwPlaylist::Night),
            ("lw-laundry", LwPlaylist::Laundry),
            ("lw-ride", LwPlaylist::Ride),
        ] {
            let base = Content::Playlist { id: id.into() };
            let mut d = Display::new();
            let r = d.resolve(t0, &base, &l, true);
            assert_eq!(r.0, Drawable::Lw(LwMode::Playlist(want)));
            assert_eq!(r.2.playlist.as_deref(), Some(id));
            let mut d = Display::new();
            let r = d.resolve(t0, &base, &l, false);
            assert_eq!(r.0, Drawable::Content(Content::Blank));
        }
        // Notifications still preempt.
        let mut d = Display::new();
        d.notify(note("hi", 5, false)).unwrap();
        let base = Content::Playlist {
            id: "lw-auto".into(),
        };
        let r = d.resolve(t0, &base, &l, true);
        assert!(matches!(r.0, Drawable::Notification(_)));
    }

    #[test]
    fn step_wraps_skips_missing_and_resets_dwell() {
        let l = lib(
            &[("a", None), ("x", None), ("b", None), ("c", None)],
            &[("a", 10), ("b", 10), ("c", 10)],
        );
        let (mut d, t0) = (Display::new(), Instant::now());
        let r = d.resolve(t0, &pl(), &l, false);
        assert_eq!((r.2.page_index, r.2.page_count), (Some(0), Some(3)));
        let s = d.step(at(t0, 4), StepDir::Next, &pl(), &l, false);
        assert_eq!(
            s,
            StepResult::Page {
                idx: 1,
                count: 3,
                page: "b".into()
            }
        );
        // Dwell restarted at the step, not at t0.
        let r = d.resolve(at(t0, 13), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "b");
        let r = d.resolve(at(t0, 14), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "c");
        let s = d.step(at(t0, 14), StepDir::Next, &pl(), &l, false);
        assert!(matches!(s, StepResult::Page { idx: 0, .. }));
        let s = d.step(at(t0, 14), StepDir::Prev, &pl(), &l, false);
        assert!(matches!(s, StepResult::Page { idx: 2, .. }));
    }

    #[test]
    fn step_single_page_and_static_do_nothing() {
        let l = lib(&[("a", None)], &[("a", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        assert_eq!(
            d.step(t0, StepDir::Next, &pl(), &l, false),
            StepResult::None
        );
        let page = Content::Page { id: "a".into() };
        assert_eq!(
            d.step(t0, StepDir::Next, &page, &l, false),
            StepResult::None
        );
    }

    #[test]
    fn step_notification_next_dismisses_prev_ignored() {
        let l = lib(&[("a", None), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.notify(note("n", 30, false)).unwrap();
        let r = d.resolve(t0, &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "n");
        assert_eq!(
            d.step(t0, StepDir::Prev, &pl(), &l, false),
            StepResult::None
        );
        let s = d.step(at(t0, 1), StepDir::Next, &pl(), &l, false);
        assert!(matches!(s, StepResult::Notification { .. }));
        let r = d.resolve(at(t0, 1), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "a");
    }

    #[test]
    fn step_lw_playlist_is_lw() {
        let l = lib(&[], &[]);
        let mut d = Display::new();
        let c = Content::Playlist {
            id: "lw-auto".into(),
        };
        assert_eq!(
            d.step(Instant::now(), StepDir::Next, &c, &l, true),
            StepResult::Lw
        );
    }

    #[test]
    fn paused_playlist_does_not_advance_and_resumes_where_it_was() {
        let l = lib(&[("a", None), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        d.set_hold(at(t0, 4), true, None);
        assert_eq!(
            d.held(at(t0, 4), 1000.0),
            (true, None),
            "an open pause is reported"
        );
        for t in [5, 20, 100] {
            let r = d.resolve(at(t0, t), &pl(), &l, false);
            assert_eq!(shown_text(&r.0), "a", "held at t={t}");
        }
        d.set_hold(at(t0, 100), false, None);
        assert_eq!(d.held(at(t0, 100), 1100.0), (false, None));
        // 4 s into a when paused: 6 s of a remain.
        assert_eq!(shown_text(&d.resolve(at(t0, 105), &pl(), &l, false).0), "a");
        assert_eq!(shown_text(&d.resolve(at(t0, 106), &pl(), &l, false).0), "b");
    }

    #[test]
    fn item_remaining_counts_down_and_freezes_while_paused() {
        let l = lib(&[("a", None), ("b", Some(4))], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        let left =
            |d: &mut Display, s: u64| d.resolve(at(t0, s), &pl(), &l, false).2.item_remaining_ms;
        assert_eq!(left(&mut d, 0), Some(10_000));
        assert_eq!(left(&mut d, 3), Some(7_000));
        d.set_hold(at(t0, 4), true, None);
        assert_eq!(left(&mut d, 4), Some(6_000));
        assert_eq!(left(&mut d, 50), Some(6_000), "frozen while paused");
        d.set_hold(at(t0, 50), false, None);
        assert_eq!(left(&mut d, 52), Some(4_000));
        assert_eq!(left(&mut d, 56), Some(4_000), "b starts, 4 s item");
        assert_eq!(left(&mut d, 58), Some(2_000));
        let single = d.resolve(at(t0, 58), &Content::Page { id: "a".into() }, &l, false);
        assert_eq!(single.2.item_remaining_ms, None);
    }

    #[test]
    fn timed_pause_expires_once_and_past_time_is_never_reported() {
        let l = lib(&[("a", None), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        d.set_hold(at(t0, 2), true, Some(1));
        assert_eq!(d.held(at(t0, 2), 1000.0), (true, Some(1060)));
        assert_eq!(
            d.held(at(t0, 62), 1060.0),
            (true, None),
            "past end time is hidden"
        );
        d.resolve(at(t0, 40), &pl(), &l, false);
        assert!(d.held(at(t0, 40), 1038.0).0);
        // Expires at 2 + 60 = 62; 2 s were played, so a ends 8 s later.
        assert_eq!(shown_text(&d.resolve(at(t0, 62), &pl(), &l, false).0), "a");
        assert!(!d.held(at(t0, 62), 1062.0).0);
        assert_eq!(shown_text(&d.resolve(at(t0, 69), &pl(), &l, false).0), "a");
        assert_eq!(shown_text(&d.resolve(at(t0, 70), &pl(), &l, false).0), "b");
    }

    #[test]
    fn notification_shows_while_paused_and_the_held_item_returns() {
        let l = lib(&[("a", None), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        d.set_hold(at(t0, 3), true, None);
        d.notify(note("hi", 5, false)).unwrap();
        let r = d.resolve(at(t0, 20), &pl(), &l, false);
        assert_eq!(shown_text(&r.0), "hi");
        let r = d.resolve(at(t0, 25), &pl(), &l, false);
        assert_eq!(r.2.source, Source::Playlist);
        assert_eq!(shown_text(&r.0), "a", "back to the held item");
        assert!(d.held(at(t0, 25), 1000.0).0, "still paused");
        assert_eq!(shown_text(&d.resolve(at(t0, 500), &pl(), &l, false).0), "a");
        // A notification raised before the pause starts is not counted twice.
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        d.notify(note("hi", 60, false)).unwrap();
        d.resolve(at(t0, 2), &pl(), &l, false);
        d.set_hold(at(t0, 5), true, None);
        d.resolve(at(t0, 30), &pl(), &l, false);
        d.set_hold(at(t0, 30), false, None);
        d.dismiss_at(at(t0, 31), 1);
        // a was 2 s in; frozen throughout, so 8 s remain from the dismissal.
        assert_eq!(shown_text(&d.resolve(at(t0, 32), &pl(), &l, false).0), "a");
        assert_eq!(shown_text(&d.resolve(at(t0, 40), &pl(), &l, false).0), "b");
    }

    #[test]
    fn step_while_paused_moves_one_page_and_stays_paused() {
        let l = lib(
            &[("a", None), ("b", None), ("c", None)],
            &[("a", 10), ("b", 10), ("c", 10)],
        );
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        d.set_hold(at(t0, 1), true, None);
        let s = d.step(at(t0, 50), StepDir::Next, &pl(), &l, false);
        assert!(matches!(s, StepResult::Page { idx: 1, .. }));
        assert_eq!(shown_text(&d.resolve(at(t0, 300), &pl(), &l, false).0), "b");
        let s = d.step(at(t0, 301), StepDir::Prev, &pl(), &l, false);
        assert!(matches!(s, StepResult::Page { idx: 0, .. }));
        assert_eq!(shown_text(&d.resolve(at(t0, 900), &pl(), &l, false).0), "a");
        assert!(d.held(at(t0, 900), 1000.0).0);
    }

    #[test]
    fn animation_clock_runs_while_the_dwell_is_held() {
        let l = lib(&[("a", None), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        let (_, s0, _) = d.resolve(t0, &pl(), &l, false);
        d.set_hold(at(t0, 4), true, None);
        let mut starts = vec![];
        for t in [5, 20, 100] {
            let (dr, s, _) = d.resolve(at(t0, t), &pl(), &l, false);
            assert_eq!(shown_text(&dr), "a", "dwell held at t={t}");
            starts.push(s);
        }
        // The item began at t0 and the renderer still counts from there.
        assert!(
            starts.iter().all(|s| *s == s0),
            "animation start is the real item start"
        );
        // After resume the item finishes its remaining 6 s, still from the same start.
        d.set_hold(at(t0, 100), false, None);
        let (_, s, _) = d.resolve(at(t0, 101), &pl(), &l, false);
        assert_eq!(s, s0);
        assert_eq!(shown_text(&d.resolve(at(t0, 106), &pl(), &l, false).0), "b");
    }

    #[test]
    fn single_page_keeps_animating_while_paused() {
        let l = lib(&[("a", None)], &[]);
        let page = Content::Page { id: "a".into() };
        let (mut d, t0) = (Display::new(), Instant::now());
        let (_, s0, _) = d.resolve(t0, &page, &l, false);
        d.set_hold(at(t0, 1), true, None);
        for t in [5, 50, 500] {
            assert_eq!(d.resolve(at(t0, t), &page, &l, false).1, s0);
        }
    }

    #[test]
    fn paused_until_follows_the_wall_clock_and_hides_past_times() {
        let l = lib(&[("a", None)], &[("a", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        d.set_hold(at(t0, 0), true, Some(1));
        assert_eq!(d.held(at(t0, 0), 1000.0), (true, Some(1060)));
        // The wall clock was wrong when pressed; once it syncs the end follows.
        assert_eq!(d.held(at(t0, 10), 5000.0), (true, Some(5050)));
        // Left unchanged by a steady clock from one frame to the next.
        assert_eq!(d.held(at(t0, 20), 5010.0), (true, Some(5050)));
        assert_eq!(d.held(at(t0, 60), 5050.0), (true, None));
    }

    #[test]
    fn pause_after_a_dismissed_notification_keeps_the_freeze() {
        let l = lib(&[("a", None), ("b", None)], &[("a", 10), ("b", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        d.notify(note("hi", 60, false)).unwrap();
        d.resolve(at(t0, 2), &pl(), &l, false);
        // Dismissed at 8 and paused at 8, before the next frame: 6 s were frozen.
        d.dismiss_at(at(t0, 8), 1);
        d.set_hold(at(t0, 8), true, None);
        d.resolve(at(t0, 50), &pl(), &l, false);
        d.set_hold(at(t0, 50), false, None);
        // a was 2 s in: 8 s remain from the resume.
        assert_eq!(shown_text(&d.resolve(at(t0, 57), &pl(), &l, false).0), "a");
        assert_eq!(shown_text(&d.resolve(at(t0, 58), &pl(), &l, false).0), "b");
    }

    #[test]
    fn adjust_hold_moves_a_timed_pause_only() {
        let l = lib(&[("a", None)], &[("a", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        assert!(!d.adjust_hold(t0, 5), "not paused");
        d.set_hold(t0, true, None);
        assert!(!d.adjust_hold(t0, 5), "no limit");
        d.set_hold(t0, true, Some(10));
        assert!(d.adjust_hold(at(t0, 60), 15));
        assert_eq!(d.held(at(t0, 60), 1060.0), (true, Some(1060 + 24 * 60)));
        // Exact: a fractional-second remainder is kept.
        let t = t0 + Duration::from_millis(500);
        d.set_hold(t, true, Some(10));
        let before = d.hold.as_ref().unwrap().until.unwrap();
        assert!(d.adjust_hold(t, 15));
        assert_eq!(
            d.hold.as_ref().unwrap().until.unwrap() - before,
            Duration::from_secs(900)
        );
        d.set_hold(t0, true, Some(10));
        d.hold_tick(at(t0, 60));
        assert!(d.adjust_hold(at(t0, 60), 15));
        assert!(d.adjust_hold(at(t0, 60), -1000));
        assert_eq!(d.held(at(t0, 60), 1060.0), (true, Some(1120)));
        assert!(d.adjust_hold(at(t0, 60), 5000));
        assert_eq!(d.held(at(t0, 60), 1060.0), (true, Some(1060 + 86400)));
    }

    #[test]
    fn paused_until_is_stable_across_jitter_and_follows_a_step() {
        let l = lib(&[("a", None)], &[("a", 10)]);
        let (mut d, t0) = (Display::new(), Instant::now());
        d.resolve(t0, &pl(), &l, false);
        d.set_hold(t0, true, Some(10));
        assert_eq!(d.held(t0, 1000.0), (true, Some(1600)));
        for (t, utc) in [(1, 1001.4), (2, 1001.6), (3, 1003.4), (4, 1003.6)] {
            assert_eq!(d.held(at(t0, t), utc), (true, Some(1600)), "jitter at {t}");
        }
        // A late NTP sync steps the clock by a lot: the end follows.
        assert_eq!(d.held(at(t0, 5), 9005.0), (true, Some(9600)));
    }
}
