//! Real-runtime userspace harnesses for Phase 5 (`media-audio-playback`).

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use image::{ImageBuffer, Rgba};
use souffleur_app::AppRuntime;
use souffleur_control::{Command, ControlSurface, LayerKind, Query, QueryResponse};
use souffleur_core::clock::{ManualMonotonicClock, MonotonicDuration, MonotonicInstant};
use souffleur_core::ids::ItemId;
use souffleur_media::audio::{AudioPlaylist, AudioTrack};
use souffleur_media::library::{scan_audio_folder, scan_media_folder, MediaKind};
use souffleur_media::thumbnail::{ThumbnailService, ThumbnailSpec};
use souffleur_media::transport::{MediaLayerTarget, PlaybackState};

static MEDIA_HARNESS_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempMediaDir {
    root: PathBuf,
}

impl TempMediaDir {
    fn new(prefix: &str) -> Self {
        let id = MEDIA_HARNESS_SEQ.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "souffleur_media_{prefix}_{}_{}",
            std::process::id(),
            id
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create temp media dir");
        Self { root }
    }
}

impl Drop for TempMediaDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn harness_media_library_and_off_thread_thumbnails() {
    let tmp = TempMediaDir::new("thumbs");
    let media_dir = tmp.root.join("media");
    let cache_dir = tmp.root.join("local_thumbnails");
    fs::create_dir_all(&media_dir).expect("create media dir");

    // Write a real 64x64 PNG image, a corrupt PNG, a video file, and an unrelated txt file.
    let valid_png = media_dir.join("poster.png");
    let img: ImageBuffer<Rgba<u8>, Vec<u8>> =
        ImageBuffer::from_pixel(64, 64, Rgba([16, 185, 129, 255]));
    img.save(&valid_png).expect("save valid png");

    let corrupt_png = media_dir.join("corrupt.png");
    fs::write(&corrupt_png, b"not_a_real_png").expect("write corrupt png");

    let video_mp4 = media_dir.join("loop.mp4");
    fs::write(&video_mp4, b"fake_mp4_stream").expect("write fake mp4");

    fs::write(media_dir.join("notes.txt"), b"ignored").expect("write txt");

    let discovered = scan_media_folder(&media_dir).expect("scan media");
    assert_eq!(discovered.len(), 3);
    assert_eq!(discovered[0].name, "corrupt.png");
    assert_eq!(discovered[1].kind, MediaKind::Video);
    assert_eq!(discovered[2].kind, MediaKind::Image);

    // Off-thread thumbnail generation must return immediately and complete in background.
    let thumbs = ThumbnailService::new(&cache_dir);
    let spec = ThumbnailSpec {
        width: 80,
        height: 45,
    };
    thumbs.request(&valid_png, spec);
    thumbs.request(&corrupt_png, spec);
    thumbs.request(&video_mp4, spec);

    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        if thumbs.get(&valid_png).is_some()
            && thumbs.get(&corrupt_png).is_some()
            && thumbs.get(&video_mp4).is_some()
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }

    let valid_rec = thumbs.get(&valid_png).expect("valid png thumbnail");
    assert!(valid_rec.ready);
    assert!(!valid_rec.used_fallback);
    assert!(valid_rec.cache_path.is_file());

    let corrupt_rec = thumbs
        .get(&corrupt_png)
        .expect("corrupt fallback thumbnail");
    assert!(corrupt_rec.ready);
    assert!(corrupt_rec.used_fallback);

    let video_rec = thumbs.get(&video_mp4).expect("video fallback thumbnail");
    assert!(video_rec.ready);
    assert!(video_rec.used_fallback);

    // Scanning missing folder returns an error cleanly without panicking.
    assert!(scan_media_folder(&tmp.root.join("missing")).is_err());
}

#[test]
fn harness_live_media_transport_background_and_slide() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        1_000_000,
    )));
    let runtime = AppRuntime::new(clock.clone());

    runtime
        .execute(Command::LoadMedia {
            layer: MediaLayerTarget::Background,
            path: "media/stars.mp4".to_string(),
            is_video: true,
            duration_ms: 10_000,
            loop_playback: true,
        })
        .expect("load bg video");
    runtime
        .execute(Command::LoadMedia {
            layer: MediaLayerTarget::Slide,
            path: "media/sermon.mp4".to_string(),
            is_video: true,
            duration_ms: 5_000,
            loop_playback: false,
        })
        .expect("load slide video");

    // Advance 3 seconds -> BG at 3000ms, Slide at 3000ms.
    clock.advance(MonotonicDuration::from_millis(3_000));
    runtime
        .execute(Command::TickPlayback)
        .expect("tick playback");

    // Pause Slide, scrub BG to 8000ms, mute Slide, set BG volume 0.6.
    runtime
        .execute(Command::SetMediaPlayback {
            layer: MediaLayerTarget::Slide,
            playing: false,
        })
        .expect("pause slide");
    runtime
        .execute(Command::ScrubMedia {
            layer: MediaLayerTarget::Background,
            position_ms: 8_000,
        })
        .expect("scrub bg");
    runtime
        .execute(Command::SetMediaMute {
            layer: MediaLayerTarget::Slide,
            muted: true,
        })
        .expect("mute slide");
    runtime
        .execute(Command::SetMediaVolume {
            layer: MediaLayerTarget::Background,
            volume: 0.6,
        })
        .expect("set bg vol");

    // Advance 3 more seconds -> BG (looping 10s) wraps to 1000ms; Slide stays paused at 3000ms.
    clock.advance(MonotonicDuration::from_millis(3_000));
    runtime
        .execute(Command::TickPlayback)
        .expect("tick playback 2");

    match runtime
        .query(Query::GetPlaybackState)
        .expect("query playback")
    {
        QueryResponse::PlaybackState(pb) => {
            assert_eq!(pb.background_media.state, PlaybackState::Playing);
            assert_eq!(pb.background_media.position_ms, 1_000);
            assert!((pb.background_media.volume - 0.6).abs() < 1e-5);
            assert_eq!(pb.slide_media.state, PlaybackState::Paused);
            assert_eq!(pb.slide_media.position_ms, 3_000);
            assert!(pb.slide_media.muted);
        }
        other => panic!("unexpected response: {other:?}"),
    }
}

#[test]
fn harness_audio_playlists_and_smooth_fade_out() {
    let tmp = TempMediaDir::new("audio");
    let audio_dir = tmp.root.join("audio");
    fs::create_dir_all(&audio_dir).expect("create audio dir");
    fs::write(audio_dir.join("01_prelude.mp3"), b"mp3").expect("write mp3");
    fs::write(audio_dir.join("02_pad.wav"), b"wav").expect("write wav");
    fs::write(audio_dir.join("cover.png"), b"png").expect("write png");

    let audio_entries = scan_audio_folder(&audio_dir).expect("scan audio");
    assert_eq!(audio_entries.len(), 2);

    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(0)));
    let runtime = AppRuntime::new(clock.clone());

    let playlist = AudioPlaylist {
        id: ItemId::new(),
        name: "Pre-Service".to_string(),
        tracks: vec![
            AudioTrack {
                path: audio_entries[0].path.to_string_lossy().to_string(),
                title: "Prelude".to_string(),
                duration_ms: 4_000,
            },
            AudioTrack {
                path: audio_entries[1].path.to_string_lossy().to_string(),
                title: "Pad".to_string(),
                duration_ms: 4_000,
            },
        ],
        loop_playlist: true,
    };

    runtime
        .execute(Command::PlayAudioPlaylist {
            playlist,
            start_index: 0,
        })
        .expect("start playlist");
    runtime
        .execute(Command::SetAudioVolume { volume: 0.8 })
        .expect("set volume");

    // Advance 5 seconds -> wraps from Track 0 (4s) into Track 1 at 1000ms.
    clock.advance(MonotonicDuration::from_millis(5_000));
    runtime.execute(Command::TickPlayback).expect("tick 1");
    match runtime.query(Query::GetPlaybackState).expect("pb 1") {
        QueryResponse::PlaybackState(pb) => {
            assert_eq!(pb.audio.current_track_index, Some(1));
            assert_eq!(pb.audio.position_ms, 1_000);
            assert!((pb.effective_audio_volume - 0.8).abs() < 1e-5);
        }
        other => panic!("unexpected response: {other:?}"),
    }

    // Advance 4 more seconds -> loops back to Track 0 at 1000ms!
    clock.advance(MonotonicDuration::from_millis(4_000));
    runtime.execute(Command::TickPlayback).expect("tick 2");
    match runtime.query(Query::GetPlaybackState).expect("pb 2") {
        QueryResponse::PlaybackState(pb) => {
            assert_eq!(pb.audio.current_track_index, Some(0));
            assert_eq!(pb.audio.position_ms, 1_000);
        }
        other => panic!("unexpected response: {other:?}"),
    }

    // Clear Audio triggers a 500ms smooth fade-out.
    runtime
        .execute(Command::ClearLayer {
            layer: LayerKind::Audio,
        })
        .expect("clear audio");
    clock.advance(MonotonicDuration::from_millis(250));
    runtime
        .execute(Command::TickPlayback)
        .expect("tick mid-fade");
    match runtime.query(Query::GetPlaybackState).expect("pb mid-fade") {
        QueryResponse::PlaybackState(pb) => {
            assert_eq!(pb.audio.state, PlaybackState::Playing);
            assert!((pb.effective_audio_volume - 0.4).abs() < 1e-4);
        }
        other => panic!("unexpected response: {other:?}"),
    }

    // Complete fade-out -> audio stops cleanly at 0.0 volume.
    clock.advance(MonotonicDuration::from_millis(250));
    runtime
        .execute(Command::TickPlayback)
        .expect("tick end-fade");
    match runtime.query(Query::GetPlaybackState).expect("pb end-fade") {
        QueryResponse::PlaybackState(pb) => {
            assert_eq!(pb.audio.state, PlaybackState::Stopped);
            assert_eq!(pb.effective_audio_volume, 0.0);
        }
        other => panic!("unexpected response: {other:?}"),
    }
}
