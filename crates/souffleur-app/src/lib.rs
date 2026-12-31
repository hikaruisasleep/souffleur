//! Application runtime coordinator implementing [`souffleur_control::ControlSurface`].

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;
use std::sync::{Arc, RwLock};

use souffleur_compositor::compositor::{BackgroundContent, LiveCompositor};
use souffleur_control::{
    build_schema_catalog, Command, ControlError, ControlSurface, Event, EventEnvelope,
    HistorySnapshot, LayerKind, LayerLiveState, LiveStateSnapshot, LocaleInfoSnapshot,
    PlaybackSnapshot, Query, QueryResponse, StageLiveSnapshot, StageMessageState, StatusSnapshot,
    StorageInfoSnapshot, PROTOCOL_VERSION,
};
use souffleur_core::clock::{MonotonicClock, MonotonicDuration, MonotonicInstant};
use souffleur_core::i18n::{LocaleDictionary, Localization};
use souffleur_core::ids::{LayoutId, ShowId};
use souffleur_core::invariant;
use souffleur_domain::color::ColorRgba;
use souffleur_domain::history::UndoHistory;
use souffleur_domain::item::SlideItemKind;
use souffleur_domain::overlay::ActiveOverlays;
use souffleur_domain::project::SessionPlayedState;
use souffleur_domain::show::{Layout, LayoutEntry, ResolvedSlide};
use souffleur_domain::workspace::DomainDocument;
use souffleur_domain::DomainError;
use souffleur_media::audio::{AudioPlayerState, AudioTrack};
use souffleur_media::transport::{MediaLayerTarget, MediaTransportState, PlaybackState};
use souffleur_storage::backup::BackupKind;
use souffleur_storage::export::{export_portable_bundle, export_show_to_pdf_file};
use souffleur_storage::store::{RecoveryReport, StorageStore};

const DEFAULT_MAX_EVENT_HISTORY: usize = 1024;

#[derive(Debug)]
struct RuntimeState {
    started_at: MonotonicInstant,
    localization: Localization,
    document: DomainDocument,
    storage: Option<StorageStore>,
    recovery_report: Option<RecoveryReport>,
    history: UndoHistory<DomainDocument>,
    played_state: SessionPlayedState,
    active_overlays: ActiveOverlays,
    active_show_id: Option<ShowId>,
    active_layout_override: Option<LayoutId>,
    output_locked: bool,
    current_slide_index: Option<usize>,
    background: LayerLiveState,
    slide: LayerLiveState,
    overlays: LayerLiveState,
    audio: LayerLiveState,
    background_media: MediaTransportState,
    slide_media: MediaTransportState,
    audio_player: AudioPlayerState,
    compositor: LiveCompositor,
    countdown_timer: Option<(MonotonicInstant, u64)>,
    stage_message: Option<StageMessageState>,
    next_seq: u64,
    events: VecDeque<EventEnvelope>,
}

impl RuntimeState {
    fn new(
        started_at: MonotonicInstant,
        document: DomainDocument,
        storage: Option<StorageStore>,
        recovery_report: Option<RecoveryReport>,
    ) -> Self {
        Self {
            started_at,
            localization: Localization::with_default_en_us(),
            document,
            storage,
            recovery_report,
            history: UndoHistory::default(),
            played_state: SessionPlayedState::default(),
            active_overlays: ActiveOverlays::default(),
            active_show_id: None,
            active_layout_override: None,
            output_locked: false,
            current_slide_index: None,
            background: LayerLiveState {
                active: false,
                cleared_at: None,
            },
            slide: LayerLiveState {
                active: false,
                cleared_at: None,
            },
            overlays: LayerLiveState {
                active: false,
                cleared_at: None,
            },
            audio: LayerLiveState {
                active: false,
                cleared_at: None,
            },
            background_media: MediaTransportState::default(),
            slide_media: MediaTransportState::default(),
            audio_player: AudioPlayerState::default(),
            compositor: LiveCompositor::new(),
            countdown_timer: None,
            stage_message: None,
            next_seq: 1,
            events: VecDeque::with_capacity(DEFAULT_MAX_EVENT_HISTORY),
        }
    }

    fn emit(
        &mut self,
        timestamp: MonotonicInstant,
        event: Event,
        max_history: usize,
    ) -> EventEnvelope {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let envelope = EventEnvelope {
            seq,
            timestamp,
            event,
        };
        if self.events.len() >= max_history {
            self.events.pop_front();
        }
        self.events.push_back(envelope.clone());
        envelope
    }

    fn active_resolved_slides(&self) -> Vec<ResolvedSlide> {
        let Some(show_id) = self.active_show_id else {
            return Vec::new();
        };
        let Some(show) = self.document.shows.get(&show_id) else {
            return Vec::new();
        };
        show.resolve_layout(self.active_layout_override)
    }

    fn active_slide_count(&self) -> Option<usize> {
        let show_id = self.active_show_id?;
        let show = self.document.shows.get(&show_id)?;
        Some(show.resolve_layout(self.active_layout_override).len())
    }

    fn sync_active_slide_to_compositor(&mut self, now: MonotonicInstant) {
        let Some(idx) = self.current_slide_index else {
            return;
        };
        let resolved = self.active_resolved_slides();
        if let Some(rs) = resolved.get(idx) {
            self.compositor
                .set_slide(rs.slide.clone(), rs.attachment.transition_override, now);
            if let Some(bg_path) = &rs.attachment.background_media {
                self.compositor.set_background(
                    BackgroundContent {
                        source_path: bg_path.clone(),
                        is_video: false,
                        fill_color: ColorRgba::new(15, 23, 42, 255),
                    },
                    rs.attachment.transition_override,
                    now,
                );
                self.background.active = true;
            }
            self.slide.active = true;
        }
    }

    fn persist_if_enabled(&self) {
        if let Some(store) = &self.storage {
            let _ = store.save_document(&self.document);
            let _ = store.autosave_document(&self.document);
        }
    }

    fn timer_remaining_secs(&self, now: MonotonicInstant) -> Option<u64> {
        let (start, duration_secs) = self.countdown_timer?;
        let elapsed_secs = now.saturating_duration_since(start).as_micros() / 1_000_000;
        Some(duration_secs.saturating_sub(elapsed_secs))
    }
}

fn map_domain_error(err: DomainError) -> ControlError {
    match err {
        DomainError::NotFound(msg) => ControlError::NotFound(msg),
        DomainError::InvalidColorHex(msg)
        | DomainError::InvalidHierarchy(msg)
        | DomainError::InvalidInput(msg) => ControlError::InvalidRequest(msg),
    }
}

/// Core application runtime coordinating the monotonic clock, localization,
/// domain document, atomic storage, undo/redo history, live compositor, and playback state.
pub struct AppRuntime {
    clock: Arc<dyn MonotonicClock>,
    state: RwLock<RuntimeState>,
    max_event_history: usize,
}

impl AppRuntime {
    /// Creates an in-memory [`AppRuntime`] anchored to `clock`.
    pub fn new(clock: Arc<dyn MonotonicClock>) -> Self {
        let started_at = clock.now();
        Self {
            clock,
            state: RwLock::new(RuntimeState::new(
                started_at,
                DomainDocument::new(),
                None,
                None,
            )),
            max_event_history: DEFAULT_MAX_EVENT_HISTORY,
        }
    }

    /// Creates a persistent [`AppRuntime`] backed by `store`, recovering from crashes automatically.
    pub fn with_storage(
        clock: Arc<dyn MonotonicClock>,
        store: StorageStore,
    ) -> Result<Self, ControlError> {
        let started_at = clock.now();
        let (doc, report) = store
            .load_document_with_recovery()
            .map_err(|e| ControlError::InternalFallback(e.to_string()))?;
        Ok(Self {
            clock,
            state: RwLock::new(RuntimeState::new(
                started_at,
                doc,
                Some(store),
                Some(report),
            )),
            max_event_history: DEFAULT_MAX_EVENT_HISTORY,
        })
    }

    /// Registers a validated locale dictionary with the runtime.
    pub fn register_locale(&self, dict: LocaleDictionary) {
        match self.state.write() {
            Ok(mut guard) => guard.localization.register_locale(dict),
            Err(poisoned) => {
                invariant!(
                    false,
                    "AppRuntime state lock poisoned during register_locale"
                );
                poisoned.into_inner().localization.register_locale(dict);
            }
        }
    }

    /// Looks up a localized string from the runtime's active locale (with `en-US` fallback).
    pub fn translate(&self, key: &str) -> String {
        match self.state.read() {
            Ok(guard) => guard.localization.t(key).to_string(),
            Err(poisoned) => {
                invariant!(false, "AppRuntime state lock poisoned during translate");
                poisoned.into_inner().localization.t(key).to_string()
            }
        }
    }

    /// Provides mutable access to the domain document for integration harnesses without
    /// bypassing the lock. Prefer [`ControlSurface::execute`] for normal operations.
    pub fn with_document_mut<R>(
        &self,
        f: impl FnOnce(&mut DomainDocument) -> R,
    ) -> Result<R, ControlError> {
        let mut guard = self.state.write().map_err(|_| {
            invariant!(false, "AppRuntime state lock poisoned");
            ControlError::InternalFallback("runtime state lock poisoned".to_string())
        })?;
        let out = f(&mut guard.document);
        guard.persist_if_enabled();
        Ok(out)
    }
}

impl ControlSurface for AppRuntime {
    fn execute(&self, command: Command) -> Result<Vec<EventEnvelope>, ControlError> {
        let now = self.clock.now();
        let now_unix = now.as_micros() / 1_000_000;
        let mut guard = self.state.write().map_err(|_| {
            invariant!(false, "AppRuntime state lock poisoned during execute");
            ControlError::InternalFallback("runtime state lock poisoned".to_string())
        })?;

        let mut emitted = Vec::new();
        match command {
            Command::Ping => {
                emitted.push(guard.emit(now, Event::Pong, self.max_event_history));
            }
            Command::NextSlide => {
                let next = match (guard.current_slide_index, guard.active_slide_count()) {
                    (None, Some(0)) => {
                        return Err(ControlError::InvalidState(
                            "active show has no enabled slides".to_string(),
                        ))
                    }
                    (None, _) => 0,
                    (Some(i), Some(len)) => i.saturating_add(1).min(len.saturating_sub(1)),
                    (Some(i), None) => i.saturating_add(1),
                };
                guard.current_slide_index = Some(next);
                guard.slide.active = true;
                guard.sync_active_slide_to_compositor(now);
                emitted.push(guard.emit(
                    now,
                    Event::SlideChanged { slide_index: next },
                    self.max_event_history,
                ));
            }
            Command::PreviousSlide => {
                let prev = guard.current_slide_index.map_or(0, |i| i.saturating_sub(1));
                guard.current_slide_index = Some(prev);
                guard.slide.active = true;
                guard.sync_active_slide_to_compositor(now);
                emitted.push(guard.emit(
                    now,
                    Event::SlideChanged { slide_index: prev },
                    self.max_event_history,
                ));
            }
            Command::JumpToSlide { slide_index } => {
                if let Some(len) = guard.active_slide_count() {
                    if slide_index >= len {
                        return Err(ControlError::InvalidRequest(format!(
                            "slide_index {slide_index} out of bounds (len={len})"
                        )));
                    }
                }
                guard.current_slide_index = Some(slide_index);
                guard.slide.active = true;
                guard.sync_active_slide_to_compositor(now);
                emitted.push(guard.emit(
                    now,
                    Event::SlideChanged { slide_index },
                    self.max_event_history,
                ));
            }
            Command::JumpToGroup { group_id } => {
                let show_id = guard.active_show_id.ok_or_else(|| {
                    ControlError::InvalidState("no active show selected".to_string())
                })?;
                let show = guard
                    .document
                    .shows
                    .get(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let resolved = show.resolve_layout(guard.active_layout_override);
                let target_index = resolved
                    .iter()
                    .position(|s| s.group_id == group_id)
                    .ok_or_else(|| {
                        ControlError::NotFound(format!("group {group_id} in active layout"))
                    })?;
                guard.current_slide_index = Some(target_index);
                guard.slide.active = true;
                guard.sync_active_slide_to_compositor(now);
                emitted.push(guard.emit(
                    now,
                    Event::SlideChanged {
                        slide_index: target_index,
                    },
                    self.max_event_history,
                ));
            }
            Command::ClearLayer { layer } => {
                let state = &mut *guard;
                match layer {
                    LayerKind::Background => {
                        state.background.active = false;
                        state.background.cleared_at = Some(now);
                        state.compositor.clear_background(now);
                        state.background_media.stop(now);
                    }
                    LayerKind::Slide => {
                        state.slide.active = false;
                        state.slide.cleared_at = Some(now);
                        state.current_slide_index = None;
                        state.compositor.clear_slide(now);
                        state.slide_media.stop(now);
                    }
                    LayerKind::Overlays => {
                        state
                            .active_overlays
                            .clear_unlocked(&state.document.overlays);
                        state.compositor.clear_overlays(&state.document.overlays);
                        state.overlays.active = !state.active_overlays.active_ids().is_empty();
                        if !state.overlays.active {
                            state.overlays.cleared_at = Some(now);
                        }
                    }
                    LayerKind::Audio => {
                        state.audio.active = false;
                        state.audio.cleared_at = Some(now);
                        state
                            .audio_player
                            .stop_with_fade(MonotonicDuration::from_millis(500), now);
                        state.compositor.clear_audio();
                    }
                }
                emitted.push(state.emit(
                    now,
                    Event::LayerCleared { layer },
                    self.max_event_history,
                ));
            }
            Command::ClearAll => {
                let state = &mut *guard;
                for layer in [
                    &mut state.background,
                    &mut state.slide,
                    &mut state.overlays,
                    &mut state.audio,
                ] {
                    layer.active = false;
                    layer.cleared_at = Some(now);
                }
                state
                    .audio_player
                    .stop_with_fade(MonotonicDuration::from_millis(500), now);
                state.background_media.stop(now);
                state.slide_media.stop(now);
                state.compositor.clear_all(now);
                state.active_overlays.clear_all();
                state.current_slide_index = None;
                emitted.push(state.emit(now, Event::AllLayersCleared, self.max_event_history));
            }
            Command::SetOutputLock { locked } => {
                guard.output_locked = locked;
                guard.compositor.set_output_lock(locked, now);
                emitted.push(guard.emit(
                    now,
                    Event::OutputLockChanged { locked },
                    self.max_event_history,
                ));
            }
            Command::SendStageMessage { text, flash } => {
                if text.trim().is_empty() {
                    return Err(ControlError::InvalidRequest(
                        "stage message text must not be empty".to_string(),
                    ));
                }
                let msg = StageMessageState {
                    text,
                    flash,
                    sent_at: now,
                };
                guard.stage_message = Some(msg.clone());
                emitted.push(guard.emit(
                    now,
                    Event::StageMessageChanged { message: Some(msg) },
                    self.max_event_history,
                ));
            }
            Command::ClearStageMessage => {
                guard.stage_message = None;
                emitted.push(guard.emit(
                    now,
                    Event::StageMessageChanged { message: None },
                    self.max_event_history,
                ));
            }
            Command::SetLocale { locale_code } => {
                guard
                    .localization
                    .set_active_locale(&locale_code)
                    .map_err(|e| ControlError::NotFound(e.to_string()))?;
                let direction = guard.localization.active_direction();
                emitted.push(guard.emit(
                    now,
                    Event::LocaleChanged {
                        locale_code,
                        direction,
                    },
                    self.max_event_history,
                ));
            }
            Command::Undo => {
                let state = &mut *guard;
                let Some((label, restored)) = state.history.undo(&state.document) else {
                    return Err(ControlError::InvalidState("nothing to undo".to_string()));
                };
                state.document = restored;
                state.persist_if_enabled();
                state.sync_active_slide_to_compositor(now);
                emitted.push(state.emit(
                    now,
                    Event::DomainChanged {
                        label: format!("Undo: {label}"),
                    },
                    self.max_event_history,
                ));
                let can_undo = state.history.can_undo();
                let can_redo = state.history.can_redo();
                emitted.push(state.emit(
                    now,
                    Event::HistoryChanged { can_undo, can_redo },
                    self.max_event_history,
                ));
            }
            Command::Redo => {
                let state = &mut *guard;
                let Some((label, restored)) = state.history.redo(&state.document) else {
                    return Err(ControlError::InvalidState("nothing to redo".to_string()));
                };
                state.document = restored;
                state.persist_if_enabled();
                state.sync_active_slide_to_compositor(now);
                emitted.push(state.emit(
                    now,
                    Event::DomainChanged {
                        label: format!("Redo: {label}"),
                    },
                    self.max_event_history,
                ));
                let can_undo = state.history.can_undo();
                let can_redo = state.history.can_redo();
                emitted.push(state.emit(
                    now,
                    Event::HistoryChanged { can_undo, can_redo },
                    self.max_event_history,
                ));
            }
            Command::CreateFolder { name, parent_id } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .create_folder(name, parent_id)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Create folder",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::RenameFolder { folder_id, name } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .rename_folder(folder_id, name)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Rename folder",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::DeleteFolder { folder_id } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .delete_folder(folder_id)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Delete folder",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::CreateProject { name, folder_id } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .create_project(name, folder_id)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Create project",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::RenameProject { project_id, name } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .rename_project(project_id, name)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Rename project",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::DeleteProject { project_id } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .delete_project(project_id)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Delete project",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::AddProjectItem { project_id, item } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .add_project_item(project_id, item)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Add project item",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::RemoveProjectItem {
                project_id,
                item_id,
            } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .remove_project_item(project_id, item_id)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Remove project item",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::ReorderProjectItem {
                project_id,
                from_index,
                to_index,
            } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .reorder_project_item(project_id, from_index, to_index)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Reorder project item",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::CreateShow { title, category } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .create_show(title, category, now_unix)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Create show",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::DuplicateShow { show_id } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .duplicate_show(show_id, now_unix)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Duplicate show",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::DeleteShow { show_id } => {
                let mut next_doc = guard.document.clone();
                next_doc.delete_show(show_id).map_err(map_domain_error)?;
                if guard.active_show_id == Some(show_id) {
                    guard.active_show_id = None;
                    guard.current_slide_index = None;
                }
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Delete show",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::SelectLayout { show_id, layout_id } => {
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                if !show.layouts.contains_key(&layout_id) {
                    return Err(ControlError::NotFound(format!("layout {layout_id}")));
                }
                show.active_layout_id = layout_id;
                show.metadata.modified_at_unix = now_unix;
                if guard.active_show_id == Some(show_id) {
                    guard.active_layout_override = None;
                }
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Select layout",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::CreateLayout {
                show_id,
                name,
                group_ids,
            } => {
                let trimmed = name.trim().to_string();
                if trimmed.is_empty() {
                    return Err(ControlError::InvalidRequest(
                        "layout name must not be empty".to_string(),
                    ));
                }
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let entries: Vec<LayoutEntry> = group_ids
                    .into_iter()
                    .filter(|gid| show.groups.contains_key(gid))
                    .map(|group_id| LayoutEntry {
                        group_id,
                        slide_attachments: BTreeMap::new(),
                    })
                    .collect();
                if entries.is_empty() {
                    return Err(ControlError::InvalidRequest(
                        "layout must reference at least one valid group".to_string(),
                    ));
                }
                let lid = LayoutId::new();
                show.layouts.insert(
                    lid,
                    Layout {
                        id: lid,
                        name: trimmed,
                        entries,
                    },
                );
                show.active_layout_id = lid;
                show.metadata.modified_at_unix = now_unix;
                if guard.active_show_id == Some(show_id) {
                    guard.active_layout_override = None;
                }
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Create layout",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::UpdateSlideText {
                show_id,
                group_id,
                slide_id,
                item_id,
                text,
            } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .update_slide_text(show_id, group_id, slide_id, item_id, text, now_unix)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Update slide text",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::AddSlide {
                show_id,
                group_id,
                text,
            } => {
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let group = show
                    .groups
                    .get_mut(&group_id)
                    .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                group
                    .child_slides
                    .push(souffleur_domain::show::Slide::with_text(text));
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Add slide",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::InsertSlide {
                show_id,
                group_id,
                after_slide_id,
                slide,
            } => {
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let group = show
                    .groups
                    .get_mut(&group_id)
                    .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                match after_slide_id {
                    Some(target_id) if group.parent_slide.id == target_id => {
                        group.child_slides.insert(0, slide);
                    }
                    Some(target_id) => {
                        if let Some(pos) = group.child_slides.iter().position(|s| s.id == target_id)
                        {
                            group.child_slides.insert(pos + 1, slide);
                        } else {
                            group.child_slides.push(slide);
                        }
                    }
                    None => {
                        group.child_slides.push(slide);
                    }
                }
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Insert slide",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::InsertSlides {
                show_id,
                group_id,
                after_slide_id,
                slides,
            } => {
                if slides.is_empty() {
                    return Ok(emitted);
                }
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let group = show
                    .groups
                    .get_mut(&group_id)
                    .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                let insert_pos = match after_slide_id {
                    Some(target_id) if group.parent_slide.id == target_id => 0,
                    Some(target_id) => group
                        .child_slides
                        .iter()
                        .position(|s| s.id == target_id)
                        .map_or(group.child_slides.len(), |pos| pos + 1),
                    None => group.child_slides.len(),
                };
                group.child_slides.splice(insert_pos..insert_pos, slides);
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Insert slides",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::RemoveSlides { show_id, targets } => {
                if targets.is_empty() {
                    return Ok(emitted);
                }
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;

                let mut seen = std::collections::HashSet::new();
                let unique_targets: Vec<(
                    souffleur_core::ids::GroupId,
                    souffleur_core::ids::SlideId,
                )> = targets.into_iter().filter(|t| seen.insert(*t)).collect();

                let total_slides: usize =
                    show.groups.values().map(|g| 1 + g.child_slides.len()).sum();
                if unique_targets.len() >= total_slides {
                    return Err(ControlError::InvalidState(
                        "cannot remove all slides in a show".to_string(),
                    ));
                }

                for (group_id, slide_id) in unique_targets {
                    let only_slide_in_group = show.groups.get(&group_id).is_some_and(|g| {
                        g.parent_slide.id == slide_id && g.child_slides.is_empty()
                    });
                    if only_slide_in_group {
                        if show.groups.len() <= 1 {
                            return Err(ControlError::InvalidState(
                                "cannot remove the only slide in a show".to_string(),
                            ));
                        }
                        show.groups.remove(&group_id);
                        for layout in show.layouts.values_mut() {
                            layout.entries.retain(|e| e.group_id != group_id);
                        }
                    } else if let Some(group) = show.groups.get_mut(&group_id) {
                        if group.parent_slide.id == slide_id {
                            if !group.child_slides.is_empty() {
                                group.parent_slide = group.child_slides.remove(0);
                            }
                        } else {
                            group.child_slides.retain(|s| s.id != slide_id);
                        }
                    }
                }

                show.metadata.modified_at_unix = now_unix;
                let remaining = show.resolve_layout(guard.active_layout_override).len();
                if guard.active_show_id == Some(show_id) {
                    if remaining == 0 {
                        guard.current_slide_index = None;
                    } else if let Some(idx) = guard.current_slide_index {
                        if idx >= remaining {
                            guard.current_slide_index = Some(remaining - 1);
                        }
                    }
                }
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Remove slides",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::RemoveSlide {
                show_id,
                group_id,
                slide_id,
            } => {
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let only_slide_in_group = {
                    let group = show
                        .groups
                        .get(&group_id)
                        .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                    group.parent_slide.id == slide_id && group.child_slides.is_empty()
                };
                if only_slide_in_group {
                    if show.groups.len() <= 1 {
                        return Err(ControlError::InvalidState(
                            "cannot remove the only slide in a show".to_string(),
                        ));
                    }
                    show.groups.remove(&group_id);
                    for layout in show.layouts.values_mut() {
                        layout.entries.retain(|e| e.group_id != group_id);
                    }
                } else {
                    let group = show
                        .groups
                        .get_mut(&group_id)
                        .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                    if group.parent_slide.id == slide_id {
                        group.parent_slide = group.child_slides.remove(0);
                    } else {
                        let before = group.child_slides.len();
                        group.child_slides.retain(|s| s.id != slide_id);
                        if group.child_slides.len() == before {
                            return Err(ControlError::NotFound(format!("slide {slide_id}")));
                        }
                    }
                }
                show.metadata.modified_at_unix = now_unix;
                let total_slides = show.resolve_layout(guard.active_layout_override).len();
                if guard.active_show_id == Some(show_id) {
                    if total_slides == 0 {
                        guard.current_slide_index = None;
                    } else if let Some(idx) = guard.current_slide_index {
                        if idx >= total_slides {
                            guard.current_slide_index = Some(total_slides - 1);
                        }
                    }
                }
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Remove slide",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::AddSlideGroup {
                show_id,
                name,
                color,
                shortcut,
                initial_text,
            } => {
                let trimmed = name.trim().to_string();
                if trimmed.is_empty() {
                    return Err(ControlError::InvalidRequest(
                        "group name must not be empty".to_string(),
                    ));
                }
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let gid = souffleur_core::ids::GroupId::new();
                show.groups.insert(
                    gid,
                    souffleur_domain::show::SlideGroup {
                        id: gid,
                        name: trimmed,
                        color,
                        shortcut: shortcut.map(|c| c.to_ascii_uppercase()),
                        global_group_id: None,
                        parent_slide: souffleur_domain::show::Slide::with_text(initial_text),
                        child_slides: Vec::new(),
                    },
                );
                let active_lid = show.active_layout_id;
                let target_lid = if show.layouts.contains_key(&active_lid) {
                    Some(active_lid)
                } else {
                    show.layouts.keys().next().copied()
                };
                if let Some(layout) = target_lid.and_then(|lid| show.layouts.get_mut(&lid)) {
                    layout.entries.push(souffleur_domain::show::LayoutEntry {
                        group_id: gid,
                        slide_attachments: BTreeMap::new(),
                    });
                }
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Add slide group",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::SetGroupShortcut {
                show_id,
                group_id,
                shortcut,
            } => {
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let group = show
                    .groups
                    .get_mut(&group_id)
                    .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                group.shortcut = shortcut.map(|c| c.to_ascii_uppercase());
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Set group shortcut",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::SetSlideHotkey {
                show_id,
                group_id,
                slide_id,
                hotkey,
            } => {
                let normalized = hotkey.map(|c| c.to_ascii_uppercase());
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let group = show
                    .groups
                    .get_mut(&group_id)
                    .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                let slide = group
                    .find_slide_mut(slide_id)
                    .ok_or_else(|| ControlError::NotFound(format!("slide {slide_id}")))?;
                slide.hotkey = normalized;
                if group.parent_slide.id == slide_id {
                    group.shortcut = normalized;
                }
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Set slide hotkey",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::SetSlideGroup {
                show_id,
                group_id,
                slide_id,
                name,
                color,
                shortcut,
            } => {
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                show.set_slide_group(group_id, slide_id, name, color, shortcut)
                    .map_err(map_domain_error)?;
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Set slide group",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::ClearSlideGroup {
                show_id,
                group_id,
                slide_id,
            } => {
                let layout_override = guard.active_layout_override;
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                show.clear_slide_group(layout_override, group_id, slide_id)
                    .map_err(map_domain_error)?;
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Clear slide group",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::UnlinkGroupOccurrence {
                show_id,
                layout_id,
                occurrence_index,
            } => {
                let effective_layout = layout_id.or(guard.active_layout_override);
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                show.unlink_group_occurrence(effective_layout, occurrence_index)
                    .map_err(map_domain_error)?;
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Unlink group occurrence",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::ImportTextFile {
                path,
                title,
                category,
            } => {
                const MAX_TEXT_IMPORT_BYTES: u64 = 4 * 1024 * 1024;
                let file_path = std::path::Path::new(&path);
                let meta = std::fs::metadata(file_path).map_err(|e| {
                    ControlError::InvalidRequest(format!("cannot read '{path}': {e}"))
                })?;
                if meta.len() > MAX_TEXT_IMPORT_BYTES {
                    return Err(ControlError::InvalidRequest(format!(
                        "text file exceeds {MAX_TEXT_IMPORT_BYTES} bytes limit"
                    )));
                }
                let text = std::fs::read_to_string(file_path).map_err(|e| {
                    ControlError::InvalidRequest(format!("cannot read UTF-8 text '{path}': {e}"))
                })?;
                let derived_title = if title.trim().is_empty() {
                    file_path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Imported Song")
                        .to_string()
                } else {
                    title.trim().to_string()
                };
                let show = souffleur_storage::import_text::import_plain_text_lyrics(
                    &derived_title,
                    if category.trim().is_empty() {
                        "General"
                    } else {
                        category.trim()
                    },
                    &text,
                    now_unix,
                )
                .map_err(|e| ControlError::InvalidRequest(e.to_string()))?;
                let mut next_doc = guard.document.clone();
                next_doc.shows.insert(show.id, show);
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Import text file",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::ImportPdfShow { path, title } => {
                let file_path = std::path::Path::new(&path);
                let derived_title = if title.trim().is_empty() {
                    file_path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Imported PDF")
                        .to_string()
                } else {
                    title.trim().to_string()
                };
                let show = souffleur_storage::import_pdf::import_pdf_as_show_slides(
                    file_path,
                    &derived_title,
                    now_unix,
                )
                .map_err(|e| ControlError::InvalidRequest(e.to_string()))?;
                let mut next_doc = guard.document.clone();
                next_doc.shows.insert(show.id, show);
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Import PDF show",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::AddSlideItem {
                show_id,
                group_id,
                slide_id,
                item,
            } => {
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let group = show
                    .groups
                    .get_mut(&group_id)
                    .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                let slide = group
                    .find_slide_mut(slide_id)
                    .ok_or_else(|| ControlError::NotFound(format!("slide {slide_id}")))?;
                slide.items.push(item);
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Add slide item",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::UpdateSlideItem {
                show_id,
                group_id,
                slide_id,
                item,
            } => {
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let group = show
                    .groups
                    .get_mut(&group_id)
                    .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                let slide = group
                    .find_slide_mut(slide_id)
                    .ok_or_else(|| ControlError::NotFound(format!("slide {slide_id}")))?;
                let slot = slide
                    .items
                    .iter_mut()
                    .find(|i| i.id == item.id)
                    .ok_or_else(|| ControlError::NotFound(format!("item {}", item.id)))?;
                *slot = item;
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Update slide item",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::RemoveSlideItem {
                show_id,
                group_id,
                slide_id,
                item_id,
            } => {
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let group = show
                    .groups
                    .get_mut(&group_id)
                    .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                let slide = group
                    .find_slide_mut(slide_id)
                    .ok_or_else(|| ControlError::NotFound(format!("slide {slide_id}")))?;
                let before = slide.items.len();
                slide.items.retain(|i| i.id != item_id);
                if slide.items.len() == before {
                    return Err(ControlError::NotFound(format!("item {item_id}")));
                }
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Remove slide item",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::UpdateSlideNotes {
                show_id,
                group_id,
                slide_id,
                notes,
            } => {
                let mut next_doc = guard.document.clone();
                let show = next_doc
                    .shows
                    .get_mut(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                let group = show
                    .groups
                    .get_mut(&group_id)
                    .ok_or_else(|| ControlError::NotFound(format!("group {group_id}")))?;
                let slide = group
                    .find_slide_mut(slide_id)
                    .ok_or_else(|| ControlError::NotFound(format!("slide {slide_id}")))?;
                slide.notes = notes;
                show.metadata.modified_at_unix = now_unix;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Update slide notes",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::ReplaceShowFromReflow {
                show_id,
                title,
                category,
                text,
            } => {
                if !guard.document.shows.contains_key(&show_id) {
                    return Err(ControlError::NotFound(format!("show {show_id}")));
                }
                let mut rebuilt = souffleur_storage::import_text::import_plain_text_lyrics(
                    &title, &category, &text, now_unix,
                )
                .map_err(|e| ControlError::InvalidRequest(e.to_string()))?;
                rebuilt.id = show_id;
                let mut next_doc = guard.document.clone();
                next_doc.shows.insert(show_id, rebuilt);
                if guard.active_show_id == Some(show_id) {
                    guard.current_slide_index = Some(0);
                    guard.active_layout_override = None;
                }
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Reflow show",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::UpsertTemplate { template } => {
                let mut next_doc = guard.document.clone();
                next_doc.upsert_template(template);
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Upsert template",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::ApplyTemplateToShow {
                show_id,
                template_id,
            } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .apply_template_to_show(show_id, template_id, now_unix)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Apply template",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::UpsertOverlay { overlay } => {
                let mut next_doc = guard.document.clone();
                next_doc.upsert_overlay(overlay);
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Upsert overlay",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::TriggerOverlay { overlay_id } => {
                if !guard.document.overlays.contains_key(&overlay_id) {
                    return Err(ControlError::NotFound(format!("overlay {overlay_id}")));
                }
                let state = &mut *guard;
                state.active_overlays.activate(overlay_id);
                state
                    .compositor
                    .trigger_overlay(overlay_id, &state.document.overlays);
                state.overlays.active = true;
                emitted.push(state.emit(
                    now,
                    Event::OverlayTriggered { overlay_id },
                    self.max_event_history,
                ));
            }
            Command::DeactivateOverlay { overlay_id } => {
                let state = &mut *guard;
                state.active_overlays.deactivate(overlay_id);
                // Re-sync compositor overlays by clearing and re-activating remaining IDs.
                let remaining = state.active_overlays.active_ids().to_vec();
                state.compositor.clear_overlays(&BTreeMap::new());
                for id in remaining {
                    state
                        .compositor
                        .trigger_overlay(id, &state.document.overlays);
                }
                state.overlays.active = !state.active_overlays.active_ids().is_empty();
                if !state.overlays.active {
                    state.overlays.cleared_at = Some(now);
                }
                emitted.push(state.emit(
                    now,
                    Event::LayerCleared {
                        layer: LayerKind::Overlays,
                    },
                    self.max_event_history,
                ));
            }
            Command::SetOverlayLocked { overlay_id, locked } => {
                let mut next_doc = guard.document.clone();
                next_doc
                    .set_overlay_locked(overlay_id, locked)
                    .map_err(map_domain_error)?;
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Set overlay lock",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::ActivateShow {
                show_id,
                layout_override,
                project_item_id,
            } => {
                if !guard.document.shows.contains_key(&show_id) {
                    return Err(ControlError::NotFound(format!("show {show_id}")));
                }
                guard.active_show_id = Some(show_id);
                guard.active_layout_override = layout_override;
                guard.current_slide_index = Some(0);
                guard.slide.active = true;
                if let Some(item_id) = project_item_id {
                    guard.played_state.mark_played(item_id);
                }
                guard.sync_active_slide_to_compositor(now);
                emitted.push(guard.emit(
                    now,
                    Event::SlideChanged { slide_index: 0 },
                    self.max_event_history,
                ));
            }
            Command::ImportPlainTextLyrics {
                title,
                category,
                text,
            } => {
                let show = souffleur_storage::import_text::import_plain_text_lyrics(
                    &title, &category, &text, now_unix,
                )
                .map_err(|e| ControlError::InvalidRequest(e.to_string()))?;
                let mut next_doc = guard.document.clone();
                next_doc.shows.insert(show.id, show);
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Import plain-text lyrics",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::SetBackgroundColor { color, label } => {
                guard.background.active = true;
                guard.compositor.set_background(
                    BackgroundContent {
                        source_path: label,
                        is_video: false,
                        fill_color: color,
                    },
                    None,
                    now,
                );
                emitted.push(guard.emit(
                    now,
                    Event::MediaTransportChanged {
                        layer: MediaLayerTarget::Background,
                    },
                    self.max_event_history,
                ));
            }
            Command::LoadMedia {
                layer,
                path,
                is_video,
                duration_ms,
                loop_playback,
            } => {
                {
                    let state = &mut *guard;
                    match layer {
                        MediaLayerTarget::Background => {
                            state.background.active = true;
                            state.background_media.load(
                                path.clone(),
                                is_video,
                                duration_ms,
                                loop_playback,
                                now,
                            );
                            state.compositor.set_background(
                                BackgroundContent {
                                    source_path: path,
                                    is_video,
                                    fill_color: ColorRgba::new(20, 30, 50, 255),
                                },
                                None,
                                now,
                            );
                        }
                        MediaLayerTarget::Slide => {
                            state.slide.active = true;
                            state
                                .slide_media
                                .load(path, is_video, duration_ms, loop_playback, now);
                        }
                    }
                }
                emitted.push(guard.emit(
                    now,
                    Event::MediaTransportChanged { layer },
                    self.max_event_history,
                ));
            }
            Command::SetMediaPlayback { layer, playing } => {
                let target = match layer {
                    MediaLayerTarget::Background => &mut guard.background_media,
                    MediaLayerTarget::Slide => &mut guard.slide_media,
                };
                if playing {
                    target.play(now);
                } else {
                    target.pause(now);
                }
                emitted.push(guard.emit(
                    now,
                    Event::MediaTransportChanged { layer },
                    self.max_event_history,
                ));
            }
            Command::ScrubMedia { layer, position_ms } => {
                let target = match layer {
                    MediaLayerTarget::Background => &mut guard.background_media,
                    MediaLayerTarget::Slide => &mut guard.slide_media,
                };
                target.scrub(position_ms, now);
                emitted.push(guard.emit(
                    now,
                    Event::MediaTransportChanged { layer },
                    self.max_event_history,
                ));
            }
            Command::SetMediaLoop {
                layer,
                loop_playback,
            } => {
                let target = match layer {
                    MediaLayerTarget::Background => &mut guard.background_media,
                    MediaLayerTarget::Slide => &mut guard.slide_media,
                };
                target.set_loop(loop_playback);
                emitted.push(guard.emit(
                    now,
                    Event::MediaTransportChanged { layer },
                    self.max_event_history,
                ));
            }
            Command::SetMediaMute { layer, muted } => {
                let target = match layer {
                    MediaLayerTarget::Background => &mut guard.background_media,
                    MediaLayerTarget::Slide => &mut guard.slide_media,
                };
                target.set_muted(muted);
                emitted.push(guard.emit(
                    now,
                    Event::MediaTransportChanged { layer },
                    self.max_event_history,
                ));
            }
            Command::SetMediaVolume { layer, volume } => {
                let target = match layer {
                    MediaLayerTarget::Background => &mut guard.background_media,
                    MediaLayerTarget::Slide => &mut guard.slide_media,
                };
                target.set_volume(volume);
                emitted.push(guard.emit(
                    now,
                    Event::MediaTransportChanged { layer },
                    self.max_event_history,
                ));
            }
            Command::PlayAudioTrack {
                path,
                title,
                duration_ms,
            } => {
                guard.audio_player.play_track(
                    AudioTrack {
                        path,
                        title,
                        duration_ms,
                    },
                    now,
                );
                guard.audio.active = guard.audio_player.state == PlaybackState::Playing;
                let state = guard.audio_player.state;
                emitted.push(guard.emit(
                    now,
                    Event::AudioTransportChanged { state },
                    self.max_event_history,
                ));
            }
            Command::PlayAudioPlaylist {
                playlist,
                start_index,
            } => {
                guard.audio_player.play_playlist(playlist, start_index, now);
                guard.audio.active = guard.audio_player.state == PlaybackState::Playing;
                let state = guard.audio_player.state;
                emitted.push(guard.emit(
                    now,
                    Event::AudioTransportChanged { state },
                    self.max_event_history,
                ));
            }
            Command::SetAudioPlayback { playing } => {
                if playing {
                    guard.audio_player.resume(now);
                } else {
                    guard.audio_player.pause(now);
                }
                guard.audio.active = guard.audio_player.state == PlaybackState::Playing;
                let state = guard.audio_player.state;
                emitted.push(guard.emit(
                    now,
                    Event::AudioTransportChanged { state },
                    self.max_event_history,
                ));
            }
            Command::StopAudio { fade_ms } => {
                guard
                    .audio_player
                    .stop_with_fade(MonotonicDuration::from_millis(fade_ms), now);
                guard.audio.active = guard.audio_player.state != PlaybackState::Stopped;
                let state = guard.audio_player.state;
                emitted.push(guard.emit(
                    now,
                    Event::AudioTransportChanged { state },
                    self.max_event_history,
                ));
            }
            Command::SetAudioVolume { volume } => {
                guard.audio_player.set_volume(volume);
                let state = guard.audio_player.state;
                emitted.push(guard.emit(
                    now,
                    Event::AudioTransportChanged { state },
                    self.max_event_history,
                ));
            }
            Command::SetAudioMute { muted } => {
                guard.audio_player.set_muted(muted);
                let state = guard.audio_player.state;
                emitted.push(guard.emit(
                    now,
                    Event::AudioTransportChanged { state },
                    self.max_event_history,
                ));
            }
            Command::TickPlayback => {
                guard.background_media.advance_clock(now);
                guard.slide_media.advance_clock(now);
                guard.audio_player.advance_clock(now);
                guard.audio.active = guard.audio_player.state != PlaybackState::Stopped;
            }
            Command::UpsertStageLayout { layout } => {
                let mut next_doc = guard.document.clone();
                next_doc.upsert_stage_layout(layout);
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Upsert stage layout",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::StartCountdownTimer { duration_secs } => {
                guard.countdown_timer = Some((now, duration_secs));
                emitted.push(guard.emit(
                    now,
                    Event::DomainChanged {
                        label: "Start countdown timer".to_string(),
                    },
                    self.max_event_history,
                ));
            }
            Command::StopCountdownTimer => {
                guard.countdown_timer = None;
                emitted.push(guard.emit(
                    now,
                    Event::DomainChanged {
                        label: "Stop countdown timer".to_string(),
                    },
                    self.max_event_history,
                ));
            }
            Command::CreateBackup { label } => {
                let Some(store) = &guard.storage else {
                    return Err(ControlError::InvalidState(
                        "persistent storage is not enabled".to_string(),
                    ));
                };
                store
                    .create_backup(&guard.document, BackupKind::Manual, &label, now_unix)
                    .map_err(|e| ControlError::InternalFallback(e.to_string()))?;
                emitted.push(guard.emit(
                    now,
                    Event::DomainChanged {
                        label: format!("Backup created: {label}"),
                    },
                    self.max_event_history,
                ));
            }
            Command::RestoreBackup { filename } => {
                let Some(store) = &guard.storage else {
                    return Err(ControlError::InvalidState(
                        "persistent storage is not enabled".to_string(),
                    ));
                };
                let restored = store
                    .restore_backup(&filename)
                    .map_err(|e| ControlError::InvalidRequest(e.to_string()))?;
                commit_domain_edit(
                    &mut guard,
                    restored,
                    "Restore backup",
                    now,
                    self.max_event_history,
                    &mut emitted,
                );
            }
            Command::ExportShowPdf { show_id, path } => {
                let show = guard
                    .document
                    .shows
                    .get(&show_id)
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                export_show_to_pdf_file(Path::new(&path), show, guard.active_layout_override)
                    .map_err(|e| ControlError::InvalidRequest(e.to_string()))?;
            }
            Command::ExportPortableBundle {
                dest_dir,
                show_ids,
                project_ids,
                bundle_media,
            } => {
                export_portable_bundle(
                    Path::new(&dest_dir),
                    &guard.document,
                    &show_ids,
                    &project_ids,
                    bundle_media,
                    now_unix,
                )
                .map_err(|e| ControlError::InvalidRequest(e.to_string()))?;
            }
        }

        Ok(emitted)
    }

    fn query(&self, query: Query) -> Result<QueryResponse, ControlError> {
        let now = self.clock.now();
        let guard = self.state.read().map_err(|_| {
            invariant!(false, "AppRuntime state lock poisoned during query");
            ControlError::InternalFallback("runtime state lock poisoned".to_string())
        })?;

        match query {
            Query::GetStatus => Ok(QueryResponse::Status(StatusSnapshot {
                protocol_version: PROTOCOL_VERSION,
                uptime_micros: now.saturating_duration_since(guard.started_at).as_micros(),
                active_locale: guard.localization.active_code().to_string(),
                text_direction: guard.localization.active_direction(),
                output_locked: guard.output_locked,
                event_count: guard.next_seq.saturating_sub(1),
            })),
            Query::GetLiveState => {
                let active_layout_id = guard.active_layout_override.or_else(|| {
                    guard
                        .active_show_id
                        .and_then(|sid| guard.document.shows.get(&sid))
                        .map(|s| s.active_layout_id)
                });
                Ok(QueryResponse::LiveState(LiveStateSnapshot {
                    output_locked: guard.output_locked,
                    active_show_id: guard.active_show_id,
                    active_layout_id,
                    current_slide_index: guard.current_slide_index,
                    active_overlay_ids: guard.active_overlays.active_ids().to_vec(),
                    background: guard.background,
                    slide: guard.slide,
                    overlays: guard.overlays,
                    audio: guard.audio,
                    stage_message: guard.stage_message.clone(),
                    timestamp: now,
                }))
            }
            Query::GetSchemaCatalog => Ok(QueryResponse::SchemaCatalog(build_schema_catalog())),
            Query::GetLocaleInfo => Ok(QueryResponse::LocaleInfo(LocaleInfoSnapshot {
                active_code: guard.localization.active_code().to_string(),
                direction: guard.localization.active_direction(),
                available_locales: guard.localization.available_locales(),
            })),
            Query::ListProjects => Ok(QueryResponse::Projects(
                guard.document.projects.values().cloned().collect(),
            )),
            Query::ListShows { search } => Ok(QueryResponse::Shows(
                guard.document.search_shows(search.as_deref()),
            )),
            Query::GetShow { show_id } => {
                let show = guard
                    .document
                    .shows
                    .get(&show_id)
                    .cloned()
                    .ok_or_else(|| ControlError::NotFound(format!("show {show_id}")))?;
                Ok(QueryResponse::Show(show))
            }
            Query::GetHistoryState => Ok(QueryResponse::HistoryState(HistorySnapshot {
                can_undo: guard.history.can_undo(),
                can_redo: guard.history.can_redo(),
                undo_len: guard.history.undo_len(),
                redo_len: guard.history.redo_len(),
            })),
            Query::GetPlayedItems => {
                Ok(QueryResponse::PlayedItems(guard.played_state.all_played()))
            }
            Query::GetPlaybackState => Ok(QueryResponse::PlaybackState(PlaybackSnapshot {
                background_media: guard.background_media.clone(),
                slide_media: guard.slide_media.clone(),
                audio: guard.audio_player.clone(),
                effective_audio_volume: guard.audio_player.effective_volume(now),
            })),
            Query::ListTemplates => Ok(QueryResponse::Templates(
                guard.document.templates.values().cloned().collect(),
            )),
            Query::ListOverlays => Ok(QueryResponse::Overlays(
                guard.document.overlays.values().cloned().collect(),
            )),
            Query::ListStageLayouts => Ok(QueryResponse::StageLayouts(
                guard.document.stage_layouts.values().cloned().collect(),
            )),
            Query::GetStageSnapshot => {
                let resolved = guard.active_resolved_slides();
                let current_rs = guard.current_slide_index.and_then(|idx| resolved.get(idx));
                let next_rs = guard
                    .current_slide_index
                    .and_then(|idx| resolved.get(idx + 1));

                let extract_text = |rs: Option<&ResolvedSlide>| -> String {
                    rs.map(|r| {
                        r.slide
                            .items
                            .iter()
                            .filter_map(|i| match &i.kind {
                                SlideItemKind::RichText(rt) => Some(rt.text.as_str()),
                                _ => None,
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_default()
                };

                Ok(QueryResponse::StageSnapshot(StageLiveSnapshot {
                    current_slide_text: extract_text(current_rs),
                    next_slide_text: extract_text(next_rs),
                    current_group_name: current_rs
                        .map(|r| r.group_name.clone())
                        .unwrap_or_default(),
                    next_group_name: next_rs.map(|r| r.group_name.clone()).unwrap_or_default(),
                    slide_notes: current_rs
                        .map(|r| r.slide.notes.clone())
                        .unwrap_or_default(),
                    timer_remaining_secs: guard.timer_remaining_secs(now),
                    stage_message: guard.stage_message.clone(),
                }))
            }
            Query::ComposeOutputFrame { output } => {
                let resolved = guard.active_resolved_slides();
                let total_slides = resolved.len();
                let slide_index = guard.current_slide_index.unwrap_or(0);
                let metadata_line = guard
                    .active_show_id
                    .and_then(|sid| guard.document.shows.get(&sid))
                    .map(|s| {
                        if s.metadata.ccli.is_empty() {
                            s.metadata.title.clone()
                        } else {
                            format!("{} • CCLI {}", s.metadata.title, s.metadata.ccli)
                        }
                    })
                    .unwrap_or_default();
                let frame = guard.compositor.compose_frame(
                    &output,
                    now,
                    slide_index,
                    total_slides,
                    &metadata_line,
                );
                Ok(QueryResponse::ComposedFrame(frame))
            }
            Query::ListBackups => {
                let list = match &guard.storage {
                    Some(store) => store.list_backups().unwrap_or_default(),
                    None => Vec::new(),
                };
                Ok(QueryResponse::Backups(list))
            }
            Query::GetStorageInfo => Ok(QueryResponse::StorageInfo(StorageInfoSnapshot {
                persistent_enabled: guard.storage.is_some(),
                portable_root: guard
                    .storage
                    .as_ref()
                    .map(|s| s.paths.portable_root.to_string_lossy().to_string()),
                local_root: guard
                    .storage
                    .as_ref()
                    .map(|s| s.paths.local_root.to_string_lossy().to_string()),
                recovery_report: guard.recovery_report.clone(),
            })),
        }
    }

    fn poll_events(&self, after_seq: u64) -> Vec<EventEnvelope> {
        let guard = match self.state.read() {
            Ok(g) => g,
            Err(poisoned) => {
                invariant!(false, "AppRuntime state lock poisoned during poll_events");
                poisoned.into_inner()
            }
        };
        let mut out: Vec<EventEnvelope> = guard
            .events
            .iter()
            .filter(|e| e.seq > after_seq)
            .cloned()
            .collect();
        for pair in out.windows(2) {
            invariant!(
                pair[0].seq < pair[1].seq,
                else {
                    out.sort_by_key(|e| e.seq);
                    break;
                },
                "event sequence order violated: {} >= {}",
                pair[0].seq,
                pair[1].seq
            );
        }
        out
    }
}

fn commit_domain_edit(
    guard: &mut RuntimeState,
    next_doc: DomainDocument,
    label: &str,
    now: MonotonicInstant,
    max_history: usize,
    emitted: &mut Vec<EventEnvelope>,
) {
    guard.history.push_before_edit(label, &guard.document);
    guard.document = next_doc;
    guard.persist_if_enabled();
    guard.sync_active_slide_to_compositor(now);
    emitted.push(guard.emit(
        now,
        Event::DomainChanged {
            label: label.to_string(),
        },
        max_history,
    ));
    let can_undo = guard.history.can_undo();
    let can_redo = guard.history.can_redo();
    emitted.push(guard.emit(
        now,
        Event::HistoryChanged { can_undo, can_redo },
        max_history,
    ));
}
