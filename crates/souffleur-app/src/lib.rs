//! Application runtime coordinator implementing [`souffleur_control::ControlSurface`].

use std::collections::VecDeque;
use std::sync::{Arc, RwLock};

use souffleur_control::{
    build_schema_catalog, Command, ControlError, ControlSurface, Event, EventEnvelope,
    HistorySnapshot, LayerKind, LayerLiveState, LiveStateSnapshot, LocaleInfoSnapshot,
    PlaybackSnapshot, Query, QueryResponse, StageMessageState, StatusSnapshot, PROTOCOL_VERSION,
};
use souffleur_core::clock::{MonotonicClock, MonotonicDuration, MonotonicInstant};
use souffleur_core::i18n::{LocaleDictionary, Localization};
use souffleur_core::ids::{LayoutId, ShowId};
use souffleur_core::invariant;
use souffleur_domain::history::UndoHistory;
use souffleur_domain::overlay::ActiveOverlays;
use souffleur_domain::project::SessionPlayedState;
use souffleur_domain::workspace::DomainDocument;
use souffleur_domain::DomainError;
use souffleur_media::audio::{AudioPlayerState, AudioTrack};
use souffleur_media::transport::{MediaLayerTarget, MediaTransportState, PlaybackState};

const DEFAULT_MAX_EVENT_HISTORY: usize = 1024;

#[derive(Debug)]
struct RuntimeState {
    started_at: MonotonicInstant,
    localization: Localization,
    document: DomainDocument,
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
    stage_message: Option<StageMessageState>,
    next_seq: u64,
    events: VecDeque<EventEnvelope>,
}

impl RuntimeState {
    fn new(started_at: MonotonicInstant) -> Self {
        Self {
            started_at,
            localization: Localization::with_default_en_us(),
            document: DomainDocument::new(),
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

    fn active_slide_count(&self) -> Option<usize> {
        let show_id = self.active_show_id?;
        let show = self.document.shows.get(&show_id)?;
        Some(show.resolve_layout(self.active_layout_override).len())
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
/// domain document, undo/redo history, and live control state.
pub struct AppRuntime {
    clock: Arc<dyn MonotonicClock>,
    state: RwLock<RuntimeState>,
    max_event_history: usize,
}

impl AppRuntime {
    /// Creates a new [`AppRuntime`] anchored to `clock`.
    pub fn new(clock: Arc<dyn MonotonicClock>) -> Self {
        let started_at = clock.now();
        Self {
            clock,
            state: RwLock::new(RuntimeState::new(started_at)),
            max_event_history: DEFAULT_MAX_EVENT_HISTORY,
        }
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
        Ok(f(&mut guard.document))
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
                    }
                    LayerKind::Slide => {
                        state.slide.active = false;
                        state.slide.cleared_at = Some(now);
                        state.current_slide_index = None;
                    }
                    LayerKind::Overlays => {
                        state
                            .active_overlays
                            .clear_unlocked(&state.document.overlays);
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
                state.active_overlays.clear_all();
                state.current_slide_index = None;
                emitted.push(state.emit(now, Event::AllLayersCleared, self.max_event_history));
            }
            Command::SetOutputLock { locked } => {
                guard.output_locked = locked;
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
                commit_domain_edit(
                    &mut guard,
                    next_doc,
                    "Delete show",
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
                guard.active_overlays.activate(overlay_id);
                guard.overlays.active = true;
                emitted.push(guard.emit(
                    now,
                    Event::OverlayTriggered { overlay_id },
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
            Command::LoadMedia {
                layer,
                path,
                is_video,
                duration_ms,
                loop_playback,
            } => {
                let target = match layer {
                    MediaLayerTarget::Background => {
                        guard.background.active = true;
                        &mut guard.background_media
                    }
                    MediaLayerTarget::Slide => {
                        guard.slide.active = true;
                        &mut guard.slide_media
                    }
                };
                target.load(path, is_video, duration_ms, loop_playback, now);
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
