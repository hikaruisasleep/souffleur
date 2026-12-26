//! Live media transport (play/pause, scrub, loop, mute, volume) for Background and Slide layers.

use serde::{Deserialize, Serialize};
use souffleur_core::clock::MonotonicInstant;

/// Playback transport state.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackState {
    #[default]
    Stopped,
    Playing,
    Paused,
}

/// Visual layer target for live media transport.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaLayerTarget {
    Background,
    Slide,
}

/// Live transport state for a single media layer (video or image).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MediaTransportState {
    pub source_path: Option<String>,
    pub is_video: bool,
    pub state: PlaybackState,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub loop_playback: bool,
    pub muted: bool,
    pub volume: f32,
    pub last_updated: MonotonicInstant,
}

impl Default for MediaTransportState {
    fn default() -> Self {
        Self {
            source_path: None,
            is_video: false,
            state: PlaybackState::Stopped,
            position_ms: 0,
            duration_ms: 0,
            loop_playback: false,
            muted: false,
            volume: 1.0,
            last_updated: MonotonicInstant::from_micros(0),
        }
    }
}

impl MediaTransportState {
    /// Loads a media item and starts playback immediately.
    pub fn load(
        &mut self,
        source_path: String,
        is_video: bool,
        duration_ms: u64,
        loop_playback: bool,
        now: MonotonicInstant,
    ) {
        self.source_path = Some(source_path);
        self.is_video = is_video;
        self.duration_ms = duration_ms;
        self.position_ms = 0;
        self.loop_playback = loop_playback;
        self.state = PlaybackState::Playing;
        self.last_updated = now;
    }

    pub fn play(&mut self, now: MonotonicInstant) {
        if self.source_path.is_some() {
            self.state = PlaybackState::Playing;
            self.last_updated = now;
        }
    }

    pub fn pause(&mut self, now: MonotonicInstant) {
        self.advance_clock(now);
        if self.state == PlaybackState::Playing {
            self.state = PlaybackState::Paused;
        }
    }

    pub fn stop(&mut self, now: MonotonicInstant) {
        self.state = PlaybackState::Stopped;
        self.position_ms = 0;
        self.last_updated = now;
    }

    /// Scrubs playback to `position_ms`, clamped to `duration_ms`.
    pub fn scrub(&mut self, position_ms: u64, now: MonotonicInstant) {
        self.position_ms = if self.duration_ms == 0 {
            0
        } else {
            position_ms.min(self.duration_ms)
        };
        self.last_updated = now;
    }

    pub fn set_loop(&mut self, loop_playback: bool) {
        self.loop_playback = loop_playback;
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    /// Advances playback position against monotonic clock `now`.
    pub fn advance_clock(&mut self, now: MonotonicInstant) {
        let elapsed_ms = now.saturating_duration_since(self.last_updated).as_micros() / 1_000;
        self.last_updated = now;

        if self.state != PlaybackState::Playing || !self.is_video || self.duration_ms == 0 {
            return;
        }

        let next = self.position_ms.saturating_add(elapsed_ms);
        if next >= self.duration_ms {
            if self.loop_playback {
                self.position_ms = next % self.duration_ms;
            } else {
                self.position_ms = self.duration_ms;
                self.state = PlaybackState::Stopped;
            }
        } else {
            self.position_ms = next;
        }
    }
}
