//! Typed serializable protocol messages for the souffleur Control-Surface API.

use serde::{Deserialize, Serialize};
use thiserror::Error;

use souffleur_core::clock::MonotonicInstant;
use souffleur_core::i18n::{LocaleMetadata, TextDirection};
use souffleur_core::ids::{
    FolderId, GroupId, ItemId, LayoutId, OverlayId, ProjectId, ShowId, SlideId, TemplateId,
};
use souffleur_domain::overlay::Overlay;
use souffleur_domain::project::{Project, ProjectItemKind};
use souffleur_domain::show::{Show, ShowSummary};
use souffleur_domain::template::Template;
use souffleur_media::audio::{AudioPlayerState, AudioPlaylist};
use souffleur_media::transport::{MediaLayerTarget, MediaTransportState, PlaybackState};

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
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum Command {
    Ping,
    NextSlide,
    PreviousSlide,
    JumpToSlide {
        slide_index: usize,
    },
    JumpToGroup {
        group_id: GroupId,
    },
    ClearLayer {
        layer: LayerKind,
    },
    ClearAll,
    SetOutputLock {
        locked: bool,
    },
    SendStageMessage {
        text: String,
        flash: bool,
    },
    ClearStageMessage,
    SetLocale {
        locale_code: String,
    },
    Undo,
    Redo,
    CreateFolder {
        name: String,
        parent_id: Option<FolderId>,
    },
    RenameFolder {
        folder_id: FolderId,
        name: String,
    },
    DeleteFolder {
        folder_id: FolderId,
    },
    CreateProject {
        name: String,
        folder_id: Option<FolderId>,
    },
    AddProjectItem {
        project_id: ProjectId,
        item: ProjectItemKind,
    },
    CreateShow {
        title: String,
        category: String,
    },
    DuplicateShow {
        show_id: ShowId,
    },
    DeleteShow {
        show_id: ShowId,
    },
    UpdateSlideText {
        show_id: ShowId,
        group_id: GroupId,
        slide_id: SlideId,
        item_id: ItemId,
        text: String,
    },
    UpsertTemplate {
        template: Template,
    },
    ApplyTemplateToShow {
        show_id: ShowId,
        template_id: TemplateId,
    },
    UpsertOverlay {
        overlay: Overlay,
    },
    TriggerOverlay {
        overlay_id: OverlayId,
    },
    SetOverlayLocked {
        overlay_id: OverlayId,
        locked: bool,
    },
    ActivateShow {
        show_id: ShowId,
        layout_override: Option<LayoutId>,
        project_item_id: Option<ItemId>,
    },
    ImportPlainTextLyrics {
        title: String,
        category: String,
        text: String,
    },
    LoadMedia {
        layer: MediaLayerTarget,
        path: String,
        is_video: bool,
        duration_ms: u64,
        loop_playback: bool,
    },
    SetMediaPlayback {
        layer: MediaLayerTarget,
        playing: bool,
    },
    ScrubMedia {
        layer: MediaLayerTarget,
        position_ms: u64,
    },
    SetMediaLoop {
        layer: MediaLayerTarget,
        loop_playback: bool,
    },
    SetMediaMute {
        layer: MediaLayerTarget,
        muted: bool,
    },
    SetMediaVolume {
        layer: MediaLayerTarget,
        volume: f32,
    },
    PlayAudioTrack {
        path: String,
        title: String,
        duration_ms: u64,
    },
    PlayAudioPlaylist {
        playlist: AudioPlaylist,
        start_index: usize,
    },
    SetAudioPlayback {
        playing: bool,
    },
    StopAudio {
        fade_ms: u64,
    },
    SetAudioVolume {
        volume: f32,
    },
    SetAudioMute {
        muted: bool,
    },
    TickPlayback,
}

/// Typed read-only queries routed through [`crate::ControlSurface`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum Query {
    GetStatus,
    GetLiveState,
    GetSchemaCatalog,
    GetLocaleInfo,
    ListProjects,
    ListShows { search: Option<String> },
    GetShow { show_id: ShowId },
    GetHistoryState,
    GetPlayedItems,
    GetPlaybackState,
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
    pub active_show_id: Option<ShowId>,
    pub active_layout_id: Option<LayoutId>,
    pub current_slide_index: Option<usize>,
    pub active_overlay_ids: Vec<OverlayId>,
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

/// Undo/redo history state snapshot.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistorySnapshot {
    pub can_undo: bool,
    pub can_redo: bool,
    pub undo_len: usize,
    pub redo_len: usize,
}

/// Snapshot of live background/slide media transport and audio playlist playback.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlaybackSnapshot {
    pub background_media: MediaTransportState,
    pub slide_media: MediaTransportState,
    pub audio: AudioPlayerState,
    pub effective_audio_volume: f32,
}

/// Typed response returned by [`crate::ControlSurface::query`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum QueryResponse {
    Status(StatusSnapshot),
    LiveState(LiveStateSnapshot),
    SchemaCatalog(SchemaCatalog),
    LocaleInfo(LocaleInfoSnapshot),
    Projects(Vec<Project>),
    Shows(Vec<ShowSummary>),
    Show(Show),
    HistoryState(HistorySnapshot),
    PlayedItems(Vec<ItemId>),
    PlaybackState(PlaybackSnapshot),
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
    DomainChanged {
        label: String,
    },
    HistoryChanged {
        can_undo: bool,
        can_redo: bool,
    },
    OverlayTriggered {
        overlay_id: OverlayId,
    },
    MediaTransportChanged {
        layer: MediaLayerTarget,
    },
    AudioTransportChanged {
        state: PlaybackState,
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
