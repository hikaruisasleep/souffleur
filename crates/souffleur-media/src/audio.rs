//! Audio playback, sequential/looping Audio Playlists, and smooth fade-out.

use serde::{Deserialize, Serialize};
use souffleur_core::clock::{transition_progress, MonotonicDuration, MonotonicInstant};
use souffleur_core::ids::ItemId;

use crate::transport::PlaybackState;

/// Single audio track entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioTrack {
    pub path: String,
    pub title: String,
    pub duration_ms: u64,
}

/// Ordered playlist of audio tracks with optional looping.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioPlaylist {
    pub id: ItemId,
    pub name: String,
    pub tracks: Vec<AudioTrack>,
    pub loop_playlist: bool,
}

/// Active volume fade envelope.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioFadeState {
    pub start_volume: f32,
    pub target_volume: f32,
    pub start: MonotonicInstant,
    pub duration: MonotonicDuration,
    pub stop_on_complete: bool,
}

/// Live audio player supporting single tracks, playlists, and smooth fade-out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioPlayerState {
    pub active_playlist: Option<AudioPlaylist>,
    pub current_track_index: Option<usize>,
    pub state: PlaybackState,
    pub position_ms: u64,
    pub volume: f32,
    pub muted: bool,
    pub fade: Option<AudioFadeState>,
    pub last_updated: MonotonicInstant,
}

impl Default for AudioPlayerState {
    fn default() -> Self {
        Self {
            active_playlist: None,
            current_track_index: None,
            state: PlaybackState::Stopped,
            position_ms: 0,
            volume: 1.0,
            muted: false,
            fade: None,
            last_updated: MonotonicInstant::from_micros(0),
        }
    }
}

impl AudioPlayerState {
    /// Plays a single audio track by wrapping it in a one-track non-looping playlist.
    pub fn play_track(&mut self, track: AudioTrack, now: MonotonicInstant) {
        let playlist = AudioPlaylist {
            id: ItemId::new(),
            name: track.title.clone(),
            tracks: vec![track],
            loop_playlist: false,
        };
        self.play_playlist(playlist, 0, now);
    }

    /// Starts playing `playlist` at `start_index` (clamped if needed).
    pub fn play_playlist(
        &mut self,
        playlist: AudioPlaylist,
        start_index: usize,
        now: MonotonicInstant,
    ) {
        if playlist.tracks.is_empty() {
            self.active_playlist = None;
            self.current_track_index = None;
            self.state = PlaybackState::Stopped;
            self.position_ms = 0;
            self.fade = None;
            self.last_updated = now;
            return;
        }
        let idx = start_index.min(playlist.tracks.len() - 1);
        self.active_playlist = Some(playlist);
        self.current_track_index = Some(idx);
        self.state = PlaybackState::Playing;
        self.position_ms = 0;
        self.fade = None;
        self.last_updated = now;
    }

    pub fn pause(&mut self, now: MonotonicInstant) {
        self.advance_clock(now);
        if self.state == PlaybackState::Playing {
            self.state = PlaybackState::Paused;
        }
    }

    pub fn resume(&mut self, now: MonotonicInstant) {
        if self.current_track_index.is_some() {
            self.state = PlaybackState::Playing;
            self.last_updated = now;
        }
    }

    /// Initiates a smooth fade-out over `fade_duration` and stops once volume reaches 0.0.
    pub fn stop_with_fade(&mut self, fade_duration: MonotonicDuration, now: MonotonicInstant) {
        if self.state == PlaybackState::Stopped {
            return;
        }
        if fade_duration.as_micros() == 0 {
            self.state = PlaybackState::Stopped;
            self.position_ms = 0;
            self.fade = None;
            self.last_updated = now;
            return;
        }
        let current_vol = self.effective_volume(now);
        self.fade = Some(AudioFadeState {
            start_volume: current_vol,
            target_volume: 0.0,
            start: now,
            duration: fade_duration,
            stop_on_complete: true,
        });
        self.last_updated = now;
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    /// Returns the effective audible volume `[0.0, 1.0]` at monotonic instant `now`.
    pub fn effective_volume(&self, now: MonotonicInstant) -> f32 {
        if self.muted || self.state == PlaybackState::Stopped {
            return 0.0;
        }
        if let Some(fade) = &self.fade {
            let p = transition_progress(now, fade.start, fade.duration);
            return (fade.start_volume + (fade.target_volume - fade.start_volume) * p)
                .clamp(0.0, 1.0);
        }
        self.volume.clamp(0.0, 1.0)
    }

    /// Advances track playback and active fade envelopes against monotonic instant `now`.
    pub fn advance_clock(&mut self, now: MonotonicInstant) {
        let elapsed_ms = now.saturating_duration_since(self.last_updated).as_micros() / 1_000;
        self.last_updated = now;

        if let Some(fade) = self.fade {
            let p = transition_progress(now, fade.start, fade.duration);
            if p >= 1.0 {
                self.fade = None;
                if fade.stop_on_complete {
                    self.state = PlaybackState::Stopped;
                    self.position_ms = 0;
                    return;
                }
            }
        }

        if self.state != PlaybackState::Playing {
            return;
        }

        let Some(playlist) = &self.active_playlist else {
            return;
        };
        let Some(mut idx) = self.current_track_index else {
            return;
        };
        if playlist.tracks.is_empty() {
            self.state = PlaybackState::Stopped;
            return;
        }

        let mut remaining_ms = self.position_ms.saturating_add(elapsed_ms);
        loop {
            let track_dur = playlist.tracks[idx].duration_ms;
            if track_dur == 0 || remaining_ms < track_dur {
                self.current_track_index = Some(idx);
                self.position_ms = remaining_ms;
                break;
            }
            remaining_ms -= track_dur;
            if idx + 1 < playlist.tracks.len() {
                idx += 1;
            } else if playlist.loop_playlist {
                idx = 0;
            } else {
                self.current_track_index = Some(idx);
                self.position_ms = track_dur;
                self.state = PlaybackState::Stopped;
                break;
            }
        }
    }
}
