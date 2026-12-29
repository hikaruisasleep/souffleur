# Tech Stack and Commands

This file is the single source for the locked-in stack, architectural boundaries and Cargo commands. Update the workspace layout section once the Cargo workspace is scaffolded.

## Stack

- **Target Platforms**: **Windows** is the primary MVP target. Linux is planned after MVP. **macOS is not supported.**
- **Language and Runtime**: Rust (Cargo workspace; layout TBD once scaffolded).
- **Operator-Facing UI**: `egui`
  - Keep `egui` strictly decoupled from pure Rust domain crates and from the live display render loop so UI work does not stall frame-critical audience or stage presentation.
  - Route all mutations and live operations through a typed, serializable control-surface API (`Command` / `Query` / `Event`) so `egui` and MCP-based agentic coworking workflows share the same surface.
- **Viewer-Facing and Stage-Facing Live Displays**:
  - **Primary backend**: Vulkan
  - **Planned fallback**: Direct3D 12
  - **Future browser-based Local Network Stage Layout View (Post-MVP)**: Use `wgpu` to run the Vulkan and Direct3D rendering code in the browser. MVP Stage Display targets physical stage monitors only.
  - Keep the live display compositor behind a backend-agnostic renderer abstraction so graphics API types do not leak into domain or UI code.

## Commands

Run these commands from the repository root:

- **Build**: `cargo build` (release: `cargo build --release`)
- **Dev Hot Reload**: `python -I _tools/hot_reload.py` (watches Rust/TOML sources, rebuilds `souffleur-ui`, and restarts restoring UI tab, show, slide, and window bounds)
- **Real-Runtime Userspace Tests and Harnesses** *(no unit tests)*: `cargo test`
- **Lint**: `cargo clippy --all-targets --all-features`
- **Format**: `cargo fmt --check`
- **ICM Link Check**: `python -I _tools/links.py`
- **ICM Work Index**: `python -I _tools/index.py work`

## Workspace Layout

The Cargo workspace at the repository root separates pure Rust domain/control crates from `egui`, graphics APIs, and OS shells:

- `crates/souffleur-core` *(Phase 0, pure Rust — implemented)*: Runtime invariant helpers (`invariant!`, `fatal_invariant!`), shared monotonic clock (`MonotonicClock`, `SystemMonotonicClock`, `ManualMonotonicClock`), `i18n` dictionary loader with `en-US` fallback and RTL-ready logical layout primitives, and strongly-typed domain IDs.
- `crates/souffleur-domain` *(Phase 1, pure Rust — implemented)*: Projects, folders, shows, slide groups, layouts, slide items, templates, overlays, stage layouts, output styles, and undo/redo history.
- `crates/souffleur-storage` *(Phase 2, pure Rust — library implemented; desktop wiring in progress)*: Portable vs. machine-local data separation, atomic persistence, backups, plain-text/PDF importers, and portable/PDF exporters.
- `crates/souffleur-media` *(Phase 5, pure Rust — library implemented; codec/device & UI wiring in progress)*: Local media/audio folder scanning, off-thread thumbnail generation, live media transport, and audio playlist/fade state.
- `crates/souffleur-control` *(Phase 0, pure Rust — implemented)*: Typed, serializable Control-Surface API (`Command`, `Query`, `QueryResponse`, `Event`, `EventEnvelope`, `ControlError`), discoverable `SchemaCatalog`, `ControlSurface` trait, and headless/local NDJSON transport seam (`LocalTransportDispatcher`) for MCP server integration.
- `crates/souffleur-app` *(Phase 0, pure Rust — implemented)*: Application runtime coordinator (`AppRuntime`) implementing `ControlSurface` and wiring core, domain, storage-import, and media-state services.
- `crates/souffleur-ui` *(Phase 7, `egui`/`eframe` — scaffolded; full workspace & live output wiring in progress)*: Operator desktop UI communicating exclusively through `souffleur-control`.
- `crates/souffleur-compositor` *(Phase 4, pure Rust — library implemented; runtime & UI wiring in progress)*: Backend-agnostic 3-layer compositor, transitions, output styles, and Output Lock ("Live Prepare").
- `crates/souffleur-render-vk` *(Phase 4, Vulkan primary + `d3d12` fallback feature — CPU/probe prototype; swapchain & multi-monitor windows in progress)*: Windows live display and broadcast alpha/transparent output backend.
- `crates/souffleur-harness` *(Phase 0+, pure Rust — implemented)*: Real-runtime userspace verification harnesses and headless fuzz/soak passes (`crates/souffleur-harness/tests/`). No mocked unit tests.
