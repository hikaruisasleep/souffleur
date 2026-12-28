fail: media/audio state-machine harnesses pass, but folder browsing/thumbnails are not wired into the UI and no real video/image/audio decoding or audio device output exists.

- Exists: `crates/souffleur-media` (folder scanning, off-thread PNG thumbnail generator, monotonic `MediaTransportState` and `AudioPlayerState` with fade envelopes) and `AppRuntime` transport commands.
- Missing: wiring media/audio folder browsing and thumbnails into the UI Asset Drawer, real video/image frame decoding into the live compositor, and real audio decoding/device playback (e.g. WASAPI).
