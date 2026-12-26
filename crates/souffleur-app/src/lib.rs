//! Application runtime coordinator implementing [`souffleur_control::ControlSurface`].

use std::collections::VecDeque;
use std::sync::{Arc, RwLock};

use souffleur_control::{
    build_schema_catalog, Command, ControlError, ControlSurface, Event, EventEnvelope, LayerKind,
    LayerLiveState, LiveStateSnapshot, LocaleInfoSnapshot, Query, QueryResponse, StageMessageState,
    StatusSnapshot, PROTOCOL_VERSION,
};
use souffleur_core::clock::{MonotonicClock, MonotonicInstant};
use souffleur_core::i18n::{LocaleDictionary, Localization};
use souffleur_core::invariant;

const DEFAULT_MAX_EVENT_HISTORY: usize = 1024;

#[derive(Debug)]
struct RuntimeState {
    started_at: MonotonicInstant,
    localization: Localization,
    output_locked: bool,
    current_slide_index: Option<usize>,
    background: LayerLiveState,
    slide: LayerLiveState,
    overlays: LayerLiveState,
    audio: LayerLiveState,
    stage_message: Option<StageMessageState>,
    next_seq: u64,
    events: VecDeque<EventEnvelope>,
}

impl RuntimeState {
    fn new(started_at: MonotonicInstant) -> Self {
        Self {
            started_at,
            localization: Localization::with_default_en_us(),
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
}

/// Core application runtime coordinating the monotonic clock, localization, and live control state.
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
}

impl ControlSurface for AppRuntime {
    fn execute(&self, command: Command) -> Result<Vec<EventEnvelope>, ControlError> {
        let now = self.clock.now();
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
                let next = guard.current_slide_index.map_or(0, |i| i.saturating_add(1));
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
                guard.current_slide_index = Some(slide_index);
                guard.slide.active = true;
                emitted.push(guard.emit(
                    now,
                    Event::SlideChanged { slide_index },
                    self.max_event_history,
                ));
            }
            Command::JumpToGroup { .. } => {
                return Err(ControlError::NotSupportedYet(
                    "JumpToGroup requires Phase 1 domain show state".to_string(),
                ));
            }
            Command::ClearLayer { layer } => {
                match layer {
                    LayerKind::Background => {
                        guard.background.active = false;
                        guard.background.cleared_at = Some(now);
                    }
                    LayerKind::Slide => {
                        guard.slide.active = false;
                        guard.slide.cleared_at = Some(now);
                        guard.current_slide_index = None;
                    }
                    LayerKind::Overlays => {
                        guard.overlays.active = false;
                        guard.overlays.cleared_at = Some(now);
                    }
                    LayerKind::Audio => {
                        guard.audio.active = false;
                        guard.audio.cleared_at = Some(now);
                    }
                }
                emitted.push(guard.emit(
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
            Command::Undo | Command::Redo => {
                return Err(ControlError::NotSupportedYet(
                    "Undo/Redo requires Phase 1 domain history".to_string(),
                ));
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
            Query::GetLiveState => Ok(QueryResponse::LiveState(LiveStateSnapshot {
                output_locked: guard.output_locked,
                current_slide_index: guard.current_slide_index,
                background: guard.background,
                slide: guard.slide,
                overlays: guard.overlays,
                audio: guard.audio,
                stage_message: guard.stage_message.clone(),
                timestamp: now,
            })),
            Query::GetSchemaCatalog => Ok(QueryResponse::SchemaCatalog(build_schema_catalog())),
            Query::GetLocaleInfo => Ok(QueryResponse::LocaleInfo(LocaleInfoSnapshot {
                active_code: guard.localization.active_code().to_string(),
                direction: guard.localization.active_direction(),
                available_locales: guard.localization.available_locales(),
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
        // Verify monotonic sequence invariant on returned events.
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
