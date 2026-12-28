fail: media/audio folder scanning, off-thread thumbnails, and transport controls are wired into the Asset Drawer and Show workspace, but real hardware video/audio decoders and speaker output remain incomplete.

- Verified (`media_audio_harness` + `vertical_slice_harness`): folder scanning, off-thread PNG thumbnail generation into `local_root/thumbnails`, and monotonic transport/playlist/fade-out state wired into `AppRuntime` and `souffleur-ui`.
- Remaining: real video frame decoding (e.g. Media Foundation) and real audio decoding/device output (e.g. WASAPI).
