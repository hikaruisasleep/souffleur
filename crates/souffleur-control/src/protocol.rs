//! Typed serializable protocol messages for the souffleur Control-Surface API.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use souffleur_core::clock::MonotonicInstant;
use souffleur_core::i18n::{LocaleMetadata, TextDirection};
use souffleur_core::ids::GroupId;

use crate::schema::SchemaCatalog;

/// Current version of the typed Control-Surface protocol.
pub const PROTOCOL_VERSION: u32 = 1;

/// Independent compositor and playback layers.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayerKind {
    Background,
    Slide,
    Overlays,
    Audio,
}

/// Typed mutating commands routed through [`crate::ControlSurface`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum Command {
    Ping,
    NextSlide,
    PreviousSlide,
    JumpToSlide { slide_index: usize },
    JumpToGroup { group_id: GroupId },
    ClearLayer { layer: LayerKind },
    ClearAll,
    SetOutputLock { locked: bool },
    SendStageMessage { text: String, flash: bool },
    ClearStageMessage,
    SetLocale { locale_code: String },
    Undo,
    Redo,
}

/// Typed read-only queries routed through [`crate::ControlSurface`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum Query {
    GetStatus,
    GetLiveState,
    GetSchemaCatalog,
    GetLocaleInfo,
}

/// Live state of an individual compositor/audio layer.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerLiveState {
    pub active: bool,
    pub cleared_at: Option<MonotonicInstant>,
}

/// Active operator message displayed on stage confidence monitors.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageMessageState {
    pub text: String,
    pub flash: bool,
    pub sent_at: MonotonicInstant,
}

/// Snapshot of the live presentation surface.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiveStateSnapshot {
    pub output_locked: bool,
    pub current_slide_index: Option<usize>,
    pub background: LayerLiveState,
    pub slide: LayerLiveState,
    pub overlays: LayerLiveState,
    pub audio: LayerLiveState,
    pub stage_message: Option<StageMessageState>,
    pub timestamp: MonotonicInstant,
}

/// High-level runtime status snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusSnapshot {
    pub protocol_version: u32,
    pub uptime_micros: u64,
    pub active_locale: String,
    pub text_direction: TextDirection,
    pub output_locked: bool,
    pub event_count: u64,
}

/// Localization status and registered locale list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocaleInfoSnapshot {
    pub active_code: String,
    pub direction: TextDirection,
    pub available_locales: Vec<LocaleMetadata>,
}

/// Typed response returned by [`crate::ControlSurface::query`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum QueryResponse {
    Status(StatusSnapshot),
    LiveState(LiveStateSnapshot),
    SchemaCatalog(SchemaCatalog),
    LocaleInfo(LocaleInfoSnapshot),
}

/// Monotonically sequenced event envelope emitted by the runtime.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub seq: u64,
    pub timestamp: MonotonicInstant,
    pub event: Event,
}

/// Typed events emitted after commands complete.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum Event {
    Pong,
    SlideChanged {
        slide_index: usize,
    },
    LayerCleared {
        layer: LayerKind,
    },
    AllLayersCleared,
    OutputLockChanged {
        locked: bool,
    },
    StageMessageChanged {
        message: Option<StageMessageState>,
    },
    LocaleChanged {
        locale_code: String,
        direction: TextDirection,
    },
}

/// Typed errors returned by [`crate::ControlSurface`] and transport dispatchers.
#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "message", rename_all = "snake_case")]
pub enum ControlError {
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid state: {0}")]
    InvalidState(String),
    #[error("operation not supported yet: {0}")]
    NotSupportedYet(String),
    #[error("internal fallback triggered: {0}")]
    InternalFallback(String),
}
