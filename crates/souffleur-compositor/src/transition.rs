//! Clock-synchronized transition evaluation across all outputs.

use serde::{Deserialize, Serialize};
use souffleur_core::clock::{transition_progress, MonotonicDuration, MonotonicInstant};
use souffleur_domain::show::TransitionKind;

/// Active transition state on a single layer.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerTransition {
    pub kind: TransitionKind,
    pub start: MonotonicInstant,
    pub duration: MonotonicDuration,
}

/// Evaluated normalized per-layer blend and spatial transform at a monotonic instant.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransitionTransform {
    pub incoming_alpha: f32,
    pub outgoing_alpha: f32,
    pub incoming_offset_x: f32,
    pub outgoing_offset_x: f32,
    pub incoming_scale: f32,
    pub progress: f32,
}

impl Default for TransitionTransform {
    fn default() -> Self {
        Self {
            incoming_alpha: 1.0,
            outgoing_alpha: 0.0,
            incoming_offset_x: 0.0,
            outgoing_offset_x: 0.0,
            incoming_scale: 1.0,
            progress: 1.0,
        }
    }
}

/// Evaluates `transition` at `now` using [`transition_progress`].
pub fn evaluate_transition(
    transition: &LayerTransition,
    now: MonotonicInstant,
) -> TransitionTransform {
    if matches!(transition.kind, TransitionKind::Cut) {
        return TransitionTransform::default();
    }

    let p = transition_progress(now, transition.start, transition.duration);
    match transition.kind {
        TransitionKind::Cut => TransitionTransform::default(),
        TransitionKind::Crossfade => TransitionTransform {
            incoming_alpha: p,
            outgoing_alpha: 1.0 - p,
            incoming_offset_x: 0.0,
            outgoing_offset_x: 0.0,
            incoming_scale: 1.0,
            progress: p,
        },
        TransitionKind::SlideLeft => TransitionTransform {
            incoming_alpha: 1.0,
            outgoing_alpha: 1.0,
            incoming_offset_x: 1.0 - p,
            outgoing_offset_x: -p,
            incoming_scale: 1.0,
            progress: p,
        },
        TransitionKind::SlideRight => TransitionTransform {
            incoming_alpha: 1.0,
            outgoing_alpha: 1.0,
            incoming_offset_x: -(1.0 - p),
            outgoing_offset_x: p,
            incoming_scale: 1.0,
            progress: p,
        },
        TransitionKind::Scale => TransitionTransform {
            incoming_alpha: p,
            outgoing_alpha: 1.0 - p,
            incoming_offset_x: 0.0,
            outgoing_offset_x: 0.0,
            incoming_scale: 0.85 + 0.15 * p,
            progress: p,
        },
    }
}
