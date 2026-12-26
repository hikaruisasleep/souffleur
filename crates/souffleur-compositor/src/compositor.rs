//! 3-layer live compositor with independent layer clearing and Output Lock ("Live Prepare").

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use souffleur_core::clock::{MonotonicDuration, MonotonicInstant};
use souffleur_core::ids::{OutputId, OverlayId};
use souffleur_domain::color::ColorRgba;
use souffleur_domain::overlay::{ActiveOverlays, Overlay};
use souffleur_domain::show::{Slide, TransitionKind, TransitionOverride};

use crate::output::{OutputConfig, OutputTargetKind};
use crate::style::apply_output_style;
use crate::transition::{evaluate_transition, LayerTransition, TransitionTransform};

/// Content active on the Background / Media layer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackgroundContent {
    pub source_path: String,
    pub is_video: bool,
    pub fill_color: ColorRgba,
}

/// Evaluated layer state passed to a [`crate::renderer::LiveRenderer`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayerCompositeState<T> {
    pub current: Option<T>,
    pub previous: Option<T>,
    pub transform: TransitionTransform,
}

/// Complete per-output frame ready for backend presentation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ComposedFrame {
    pub output_id: OutputId,
    pub width: u32,
    pub height: u32,
    pub transparent_alpha: bool,
    pub identify_label: Option<String>,
    pub background: Option<LayerCompositeState<BackgroundContent>>,
    pub slide: Option<LayerCompositeState<Slide>>,
    pub overlays: Vec<Overlay>,
    pub timestamp: MonotonicInstant,
}

#[derive(Clone, Debug)]
struct LayerSlot<T> {
    current: Option<T>,
    previous: Option<T>,
    transition: Option<LayerTransition>,
}

impl<T> Default for LayerSlot<T> {
    fn default() -> Self {
        Self {
            current: None,
            previous: None,
            transition: None,
        }
    }
}

impl<T: Clone> LayerSlot<T> {
    fn set(&mut self, next: Option<T>, trans: TransitionOverride, now: MonotonicInstant) {
        self.previous = self.current.take();
        self.current = next;
        self.transition = Some(LayerTransition {
            kind: trans.kind,
            start: now,
            duration: MonotonicDuration::from_millis(u64::from(trans.duration_ms)),
        });
    }

    fn evaluate(&self, now: MonotonicInstant) -> Option<LayerCompositeState<T>> {
        if self.current.is_none() && self.previous.is_none() {
            return None;
        }
        let transform = self
            .transition
            .as_ref()
            .map(|t| evaluate_transition(t, now))
            .unwrap_or_default();
        let previous = if transform.progress >= 1.0 {
            None
        } else {
            self.previous.clone()
        };
        if self.current.is_none() && previous.is_none() {
            return None;
        }
        Some(LayerCompositeState {
            current: self.current.clone(),
            previous,
            transform,
        })
    }
}

#[derive(Clone, Debug, Default)]
struct CompositorSnapshot {
    background: LayerSlot<BackgroundContent>,
    slide: LayerSlot<Slide>,
    overlays: Vec<Overlay>,
}

/// 3-layer live compositor with synchronized monotonic transitions and Output Lock.
#[derive(Clone, Debug)]
pub struct LiveCompositor {
    staged: CompositorSnapshot,
    active_overlays: ActiveOverlays,
    frozen_snapshot: Option<CompositorSnapshot>,
    default_transition: TransitionOverride,
    pub audio_active: bool,
}

impl Default for LiveCompositor {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveCompositor {
    /// Creates an idle 3-layer compositor with a 300ms crossfade default transition.
    pub fn new() -> Self {
        Self {
            staged: CompositorSnapshot::default(),
            active_overlays: ActiveOverlays::default(),
            frozen_snapshot: None,
            default_transition: TransitionOverride {
                kind: TransitionKind::Crossfade,
                duration_ms: 300,
            },
            audio_active: false,
        }
    }

    pub fn set_default_transition(&mut self, transition: TransitionOverride) {
        self.default_transition = transition;
    }

    pub fn set_background(
        &mut self,
        bg: BackgroundContent,
        transition: Option<TransitionOverride>,
        now: MonotonicInstant,
    ) {
        self.staged
            .background
            .set(Some(bg), transition.unwrap_or(self.default_transition), now);
    }

    pub fn set_slide(
        &mut self,
        slide: Slide,
        transition: Option<TransitionOverride>,
        now: MonotonicInstant,
    ) {
        self.staged.slide.set(
            Some(slide),
            transition.unwrap_or(self.default_transition),
            now,
        );
    }

    pub fn trigger_overlay(
        &mut self,
        overlay_id: OverlayId,
        overlays: &BTreeMap<OverlayId, Overlay>,
    ) {
        self.active_overlays.activate(overlay_id);
        self.sync_staged_overlays(overlays);
    }

    pub fn clear_background(&mut self, now: MonotonicInstant) {
        self.staged
            .background
            .set(None, self.default_transition, now);
    }

    pub fn clear_slide(&mut self, now: MonotonicInstant) {
        self.staged.slide.set(None, self.default_transition, now);
    }

    pub fn clear_overlays(&mut self, overlays: &BTreeMap<OverlayId, Overlay>) {
        self.active_overlays.clear_unlocked(overlays);
        self.sync_staged_overlays(overlays);
    }

    pub fn clear_audio(&mut self) {
        self.audio_active = false;
    }

    pub fn clear_all(&mut self, now: MonotonicInstant) {
        self.staged
            .background
            .set(None, self.default_transition, now);
        self.staged.slide.set(None, self.default_transition, now);
        self.active_overlays.clear_all();
        self.staged.overlays.clear();
        self.audio_active = false;
    }

    /// Engages or releases Output Lock ("Live Prepare").
    ///
    /// While locked, live outputs continue rendering the frozen snapshot while staged edits
    /// proceed safely. On unlock, the frozen snapshot is released and staged state goes live.
    pub fn set_output_lock(&mut self, locked: bool, now: MonotonicInstant) {
        if locked {
            if self.frozen_snapshot.is_none() {
                self.frozen_snapshot = Some(self.staged.clone());
            }
        } else if let Some(frozen) = self.frozen_snapshot.take() {
            if let Some(slide_current) = self.staged.slide.current.clone() {
                let mut slot = LayerSlot {
                    current: frozen.slide.current,
                    previous: None,
                    transition: None,
                };
                slot.set(Some(slide_current), self.default_transition, now);
                self.staged.slide = slot;
            }
        }
    }

    pub fn is_output_locked(&self) -> bool {
        self.frozen_snapshot.is_some()
    }

    /// Produces a [`ComposedFrame`] for `output` at monotonic instant `now`.
    pub fn compose_frame(
        &self,
        output: &OutputConfig,
        now: MonotonicInstant,
        slide_index: usize,
        total_slides: usize,
        metadata_line: &str,
    ) -> ComposedFrame {
        let source = self.frozen_snapshot.as_ref().unwrap_or(&self.staged);

        let background = if output.style.enable_background {
            source.background.evaluate(now)
        } else {
            None
        };

        let slide = if output.style.enable_slide {
            source.slide.evaluate(now).map(|layer| LayerCompositeState {
                current: layer.current.map(|s| {
                    apply_output_style(&s, &output.style, slide_index, total_slides, metadata_line)
                }),
                previous: layer.previous.map(|s| {
                    apply_output_style(&s, &output.style, slide_index, total_slides, metadata_line)
                }),
                transform: layer.transform,
            })
        } else {
            None
        };

        let overlays = if output.style.enable_overlays {
            source.overlays.clone()
        } else {
            Vec::new()
        };

        let identify_label = match &output.target {
            OutputTargetKind::PhysicalDisplay {
                monitor_name,
                identify_overlay: true,
                ..
            } => Some(format!("{} ({monitor_name})", output.name)),
            _ => None,
        };

        ComposedFrame {
            output_id: output.id,
            width: output.style.width,
            height: output.style.height,
            transparent_alpha: output.style.transparent_alpha,
            identify_label,
            background,
            slide,
            overlays,
            timestamp: now,
        }
    }

    fn sync_staged_overlays(&mut self, overlays: &BTreeMap<OverlayId, Overlay>) {
        self.staged.overlays = self
            .active_overlays
            .active_ids()
            .iter()
            .filter_map(|id| overlays.get(id).cloned())
            .collect();
    }
}
