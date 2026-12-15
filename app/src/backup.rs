//! Settings, library and media backup. Holds no tokens, Wi-Fi credentials or SSH keys.

use crate::library::{validate_library, LibError, Library};
use crate::media::{MediaError, MediaInfo};
use crate::models::{Content, FieldError, Settings, Validate};
use crate::settings::SettingsError;
use crate::state::AppState;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use utoipa::ToSchema;

pub const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq)]
pub struct BackupMedia {
    pub info: MediaInfo,
    /// The stored file (PNG or GIF), base64.
    pub data_b64: String,
}

#[derive(Serialize, Deserialize, ToSchema, Clone, Debug, PartialEq)]
pub struct Backup {
    /// Always 1.
    pub format: u32,
    pub app_version: String,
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

/// Blocking: reads media files from disk.
pub fn export(s: &AppState) -> Backup {
    let media = s
        .media
        .list()
        .into_iter()
        .filter(|i| !i.temporary)
        .filter_map(|info| {
            let (bytes, _) = s.media.file(&info.id)?;
            Some(BackupMedia {
                data_b64: STANDARD.encode(bytes),
                info,
            })
        })
        .collect();
    Backup {
        format: FORMAT,
        app_version: env!("CARGO_PKG_VERSION").into(),
        settings: s.settings.get(),
        library: (*s.library.get()).clone(),
        media,
    }
}

/// Blocking. Validates everything first; on any error nothing changes.
pub fn import(s: &AppState, b: Backup) -> Result<(), BackupError> {
    if b.format != FORMAT {
        return Err(bad("format", "unsupported backup format"));
    }
    b.settings.validate().map_err(|mut f| {
        f.field = format!("settings.{}", f.field);
        BackupError::Invalid(f)
    })?;
    let mut files = Vec::with_capacity(b.media.len());
    for (n, m) in b.media.into_iter().enumerate() {
        let bytes = STANDARD
            .decode(m.data_b64.as_bytes())
            .map_err(|_| bad(&format!("media.{n}"), "invalid base64"))?;
        files.push((m.info, bytes));
    }
    let prepared = s.media.prepare(files)?;
    let ids = prepared.ids();
    validate_library(&b.library, &|m| ids.contains(m))?;
    if let Content::Page { id } | Content::Playlist { id } = &b.settings.panel.content {
        let l = &b.library;
        let found = match &b.settings.panel.content {
            Content::Page { .. } => l.pages.iter().any(|p| p.id == *id),
            _ => l.playlists.iter().any(|p| p.id == *id),
        };
        if !found {
            return Err(bad("settings.panel.content.id", "no such page or playlist"));
        }
    }
    s.restore(b.settings, b.library, prepared)
}
