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
}

impl DisplayStatus {
    pub fn idle() -> Self {
        Self {
            source: Source::Content,
            page: None,
            playlist: None,
            notification: None,
            queued: 0,
        }
    }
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
}

pub struct Display {
    boot: Instant,
    next_id: u64,
    queue: VecDeque<(u64, Notification)>,
    showing: Option<Showing>,
    /// Start of the first notification of the current run, and end of the latest one.
    pause: Option<(Instant, Instant)>,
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
                // Playlist time does not run while notifications are up.
                if let Some(p) = &mut self.pl {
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
        let status = |page: Option<String>| DisplayStatus {
            source: Source::Playlist,
            page,
            playlist: Some(id.to_string()),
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
            });
        }
        let Some(pl) = &mut self.pl else {
            return (Drawable::Content(Content::Blank), now, status(None));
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
            return (Drawable::Content(Content::Blank), now, status(None));
        }
        let mut elapsed = now.saturating_duration_since(pl.start).as_secs_f64();
        let cycles = (elapsed / total as f64).floor();
        if cycles >= 1.0 {
            pl.start += Duration::from_secs(cycles as u64 * total);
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
            i = (i + 1) % n;
            while dur(i).is_none() {
                i = (i + 1) % n;
            }
        }
        pl.idx = i;
        let page = lib.pages.iter().find(|p| p.id == pl.items[i].page);
        match page {
            Some(p) => (
                Drawable::Page(p.kind.clone()),
                pl.start,
                status(Some(p.id.clone())),
            ),
            None => (Drawable::Content(Content::Blank), now, status(None)),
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
}
