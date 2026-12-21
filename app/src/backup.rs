//! Settings, library and media backup. Holds no tokens, Wi-Fi credentials or SSH keys.

use crate::library::{validate_library, LibError, Library};
use crate::media::{MediaError, MediaInfo};
use crate::models::{Content, FieldError, Settings, Validate};
use crate::settings::SettingsError;
use crate::state::AppState;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use thiserror::Error;
use utoipa::ToSchema;

/// Streamed tar: `manifest.json`, then `media/<id>.<ext>` files.
pub const FORMAT: u32 = 2;
/// One JSON document with base64 media; still accepted on restore.
pub const LEGACY_FORMAT: u32 = 1;
/// Biggest manifest (settings, library, media list) read into memory.
const MAX_MANIFEST: u64 = 8 << 20;
const MANIFEST: &str = "manifest.json";

/// Format 1, kept so old backup files still restore.
#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq)]
pub struct BackupMedia {
    pub info: MediaInfo,
    /// The stored file (PNG or GIF), base64.
    pub data_b64: String,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq)]
pub struct Backup {
    /// 1.
    pub format: u32,
    pub app_version: String,
    #[serde(deserialize_with = "crate::settings::deserialize_migrated")]
    pub settings: Settings,
    pub library: Library,
    /// Persistent media only.
    pub media: Vec<BackupMedia>,
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum BackupError {
    #[error("{0}")]
    Invalid(FieldError),
    #[error("storage full")]
    Full,
    #[error("too large")]
    TooLarge,
    #[error("{0}")]
    Io(String),
}

fn bad(field: &str, msg: &str) -> BackupError {
    BackupError::Invalid(FieldError::new(field, msg))
}

impl From<MediaError> for BackupError {
    fn from(e: MediaError) -> Self {
        match e {
            MediaError::Invalid(f) => Self::Invalid(f),
            MediaError::TooLarge => Self::TooLarge,
            MediaError::Full => Self::Full,
            MediaError::NotFound => Self::Io("media vanished".into()),
            MediaError::Io(m) => Self::Io(m),
        }
    }
}

impl From<LibError> for BackupError {
    fn from(e: LibError) -> Self {
        match e {
            LibError::Invalid(mut f) => {
                f.field = format!("library.{}", f.field);
                Self::Invalid(f)
            }
            LibError::Full => Self::Full,
            LibError::NotFound | LibError::InUse(_) => Self::Io(e.to_string()),
            LibError::Io(m) => Self::Io(m),
        }
    }
}

impl From<SettingsError> for BackupError {
    fn from(e: SettingsError) -> Self {
        match e {
            SettingsError::Invalid(f) => Self::Invalid(f),
            SettingsError::Io(m) => Self::Io(m),
        }
    }
}

/// Format 2 `manifest.json`: everything but the media bytes, which follow as tar entries.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Manifest {
    pub format: u32,
    pub app_version: String,
    #[serde(deserialize_with = "crate::settings::deserialize_migrated")]
    pub settings: Settings,
    pub library: Library,
    pub media: Vec<MediaInfo>,
}

fn io_err(e: io::Error) -> BackupError {
    BackupError::Io(e.to_string())
}

/// One consistent view: documents in memory, media as open files (read while streaming).
pub struct Snapshot {
    manifest: Manifest,
    files: Vec<(MediaInfo, File)>,
}

/// Blocking and quick: takes the setter lock only to copy documents and open files.
pub fn snapshot(s: &AppState) -> Snapshot {
    let (settings, library, files) = s.backup_snapshot();
    Snapshot {
        manifest: Manifest {
            format: FORMAT,
            app_version: env!("CARGO_PKG_VERSION").into(),
            settings,
            library,
            media: files.iter().map(|(i, _)| i.clone()).collect(),
        },
        files,
    }
}

impl Snapshot {
    /// Blocking: writes the tar, holding one media file's worth of buffer at a time.
    pub fn write_to<W: Write>(self, w: W) -> io::Result<()> {
        let mut t = tar::Builder::new(w);
        let json = serde_json::to_vec(&self.manifest).map_err(io::Error::other)?;
        append(&mut t, MANIFEST, json.len() as u64, &mut json.as_slice())?;
        for (info, mut f) in self.files {
            let len = f.metadata()?.len();
            append(
                &mut t,
                &format!("media/{}.{}", info.id, info.ext()),
                len,
                &mut f,
            )?;
        }
        t.into_inner()?.flush()
    }
}

fn append<W: Write>(
    t: &mut tar::Builder<W>,
    name: &str,
    len: u64,
    data: &mut impl Read,
) -> io::Result<()> {
    let mut h = tar::Header::new_gnu();
    h.set_size(len);
    h.set_mode(0o644);
    h.set_mtime(0);
    t.append_data(&mut h, name, data)
}

/// Blocking: restore from an uploaded file in either format (told apart by the tar magic).
pub fn import_file(s: &AppState, path: &Path) -> Result<(), BackupError> {
    let mut f = File::open(path).map_err(io_err)?;
    let mut head = [0u8; 512];
    let n = f.read(&mut head).map_err(io_err)?;
    let is_tar = n >= 262 && &head[257..262] == b"ustar";
    io::Seek::rewind(&mut f).map_err(io_err)?;
    if is_tar {
        import_tar(s, io::BufReader::new(f))
    } else {
        let b: Backup = serde_json::from_reader(io::BufReader::new(f))
            .map_err(|e| bad("body", &e.to_string()))?;
        import(s, b)
    }
}

/// Blocking. Streams the archive: one source file in memory at a time, plus the re-encoded
/// media (hard-capped at 128 MiB and by free space) until the swap.
pub fn import_tar<R: Read>(s: &AppState, r: R) -> Result<(), BackupError> {
    let mut ar = tar::Archive::new(r);
    let mut entries = ar
        .entries()
        .map_err(|_| bad("body", "not a backup archive"))?;
    let first = entries
        .next()
        .ok_or_else(|| bad("body", "empty backup"))?
        .map_err(|_| bad("body", "not a backup archive"))?;
    if first.path().ok().as_deref() != Some(Path::new(MANIFEST)) {
        return Err(bad("body", "manifest.json must come first"));
    }
    let mut raw = Vec::new();
    first
        .take(MAX_MANIFEST + 1)
        .read_to_end(&mut raw)
        .map_err(io_err)?;
    if raw.len() as u64 > MAX_MANIFEST {
        return Err(BackupError::TooLarge);
    }
    let m: Manifest = serde_json::from_slice(&raw).map_err(|e| bad("manifest", &e.to_string()))?;
    drop(raw);
    if m.format != FORMAT {
        return Err(bad("format", "unsupported backup format"));
    }
    validate_settings(&m.settings)?;
    let mut want: HashMap<String, MediaInfo> = HashMap::new();
    for i in m.media {
        if want.insert(i.id.clone(), i).is_some() {
            return Err(bad("media", "duplicate id"));
        }
    }
    let files = entries.map(|e| -> Result<(MediaInfo, Vec<u8>), MediaError> {
        let e = e.map_err(|_| MediaError::Invalid(FieldError::new("body", "damaged archive")))?;
        let name = e.path().ok().and_then(|p| p.to_str().map(str::to_owned));
        let id = name
            .as_deref()
            .and_then(|n| n.strip_prefix("media/"))
            .and_then(|n| n.rsplit_once('.'))
            .map(|(id, _)| id.to_owned());
        let info = id.and_then(|id| want.remove(&id));
        let Some(info) = info else {
            return Err(MediaError::Invalid(FieldError::new(
                "media",
                "unexpected or duplicate file in archive",
            )));
        };
        let mut bytes = Vec::new();
        e.take(crate::media::MAX_UPLOAD as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| MediaError::Io(e.to_string()))?;
        Ok((info, bytes))
    });
    let prepared = s.media.prepare(files)?;
    if !want.is_empty() {
        return Err(bad(
            "media",
            "a listed media file is missing from the archive",
        ));
    }
    apply(s, m.settings, m.library, prepared)
}

fn validate_settings(s: &Settings) -> Result<(), BackupError> {
    s.validate().map_err(|mut f| {
        f.field = format!("settings.{}", f.field);
        BackupError::Invalid(f)
    })
}

/// Blocking. Format 1: validates everything first; on any error nothing changes.
pub fn import(s: &AppState, b: Backup) -> Result<(), BackupError> {
    if b.format != LEGACY_FORMAT {
        return Err(bad("format", "unsupported backup format"));
    }
    validate_settings(&b.settings)?;
    let mut files = Vec::with_capacity(b.media.len());
    for (n, m) in b.media.into_iter().enumerate() {
        let bytes = STANDARD
            .decode(m.data_b64.as_bytes())
            .map_err(|_| bad(&format!("media.{n}"), "invalid base64"))?;
        files.push(Ok((m.info, bytes)));
    }
    let prepared = s.media.prepare(files)?;
    apply(s, b.settings, b.library, prepared)
}

fn apply(
    s: &AppState,
    settings: Settings,
    library: Library,
    prepared: crate::media::Prepared,
) -> Result<(), BackupError> {
    let ids = prepared.ids();
    validate_library(&library, &|m| ids.contains(m))?;
    if let Content::Page { id } | Content::Playlist { id } = &settings.panel.content {
        let found = match &settings.panel.content {
            Content::Page { .. } => library.pages.iter().any(|p| p.id == *id),
            _ => library.playlists.iter().any(|p| p.id == *id),
        };
        if !found {
            return Err(bad("settings.panel.content.id", "no such page or playlist"));
        }
    }
    s.restore(settings, library, prepared)
}
