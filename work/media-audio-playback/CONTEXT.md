---
type: work-unit
title: "Media and Audio Playback"
description: "Browse local media and audio folders with off-thread thumbnails, live video/image transport, and audio playlists with smooth fade-out."
status: implementing
---

# media-audio-playback — media library and audio playlists

One job: implement Phase 5 local media/audio library browsing, off-thread thumbnail generation, live media transport, and audio playlists with fade-out.

## Inputs
- Reference (every run): `../../_shared/invariants.md`
- Reference (every run): `../../_shared/stack.md`
- Reference (every run): `../../_shared/engineering-style.md`
- Reference (every run): `../../_shared/MVP.md`
- Working (this unit): `design.md`

Do NOT load: unrelated `work/` folders or full `_shared/SPECIFICATION.md` unless you are designing an extensibility boundary.

## Process
1. Confirm prerequisite work units in `../CONTEXT.md` are `verified` (or have agreed interfaces).
2. Cut a feature branch from `dev` as described in `../../_shared/engineering-style.md`.
3. Draft the design, crate and module boundaries, runtime invariants and verification plan in `design.md`.
4. Implement in Rust with strict debug assertions, safe release fallbacks and validated untrusted-input boundaries.
5. Run verification commands from the repository root: `cargo build`, `cargo clippy --all-targets --all-features`, `cargo fmt --check`, fuzzers or real-runtime harnesses, and `python -I _tools/links.py`.

## Outputs
- `design.md` (design notes and decisions for this unit)
- Target Rust crates, modules and harnesses:
  - `crates/souffleur-media/`
  - `crates/souffleur-control/` (media & audio transport commands/queries)
  - `crates/souffleur-app/` (playback state & audio fade-out on Clear Audio)
  - `crates/souffleur-ui/` (Show workspace transport controls)
  - `crates/souffleur-harness/tests/media_audio_harness.rs`

## Check
`cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, `cargo build --release`, `cargo test`, `cargo test --release`, and `python -I _tools/links.py` all pass with zero errors, and `check.md` starts with `pass`.
