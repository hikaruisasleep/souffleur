---
type: design
title: "Media and Audio Playback — Design"
---

# Media and Audio Playback — Design

## Goal
Deliver Phase 5 of `BACKLOG.md` and satisfy `MVP.md` Section 2.6 in `crates/souffleur-media`: local media/audio folder scanning, off-thread thumbnail generation into machine-local cache, live media transport (play/pause, scrub, loop, mute, volume) on Background and Slide layers, and sequential/looping Audio Playlists with smooth fade-out on stop or Clear Audio.

## Interfaces and Data Model
- `library`: `MediaKind` (`Image`, `Video`, `Audio`), `MediaEntry`, `scan_media_folder`, `scan_audio_folder`.
- `thumbnail`: `ThumbnailSpec`, `ThumbnailRecord`, `ThumbnailService` (dedicated background worker thread receiving requests via `mpsc` and writing PNG thumbnails into machine-local `thumbnails/` cache without blocking live outputs).
- `transport`: `PlaybackState`, `MediaLayerTarget` (`Background`, `Slide`), `MediaTransportState` (play, pause, stop, scrub, loop, mute, volume, monotonic `advance_clock`).
- `audio`: `AudioTrack`, `AudioPlaylist`, `AudioFadeState`, `AudioPlayerState` (track/playlist playback, sequential/looping progression, smooth monotonic fade-out on `stop_with_fade` or `Clear Audio`).

## Edge Cases and Invariants
- **Non-blocking live outputs**: Thumbnail decoding and resizing run on a dedicated background thread; corrupt or unreadable media files produce a safe fallback thumbnail without panicking or stalling.
- **Machine-local cache**: Thumbnails are written strictly to `local_root/thumbnails/`, never into portable user data.
- **Monotonic playback & fade**: `advance_clock` uses `MonotonicInstant` and `transition_progress` so audio fade-out and media scrubbing stay deterministic.

## Verification Plan
- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, `cargo build --release`
- `cargo test` and `cargo test --release` running `media_audio_harness` (folder scanning, off-thread PNG + corrupt-file thumbnail generation, Background/Slide media transport, sequential & looping audio playlists, smooth fade-out on Stop and Clear Audio)
- `python -I _tools/links.py` and `python -I _tools/index.py work`
