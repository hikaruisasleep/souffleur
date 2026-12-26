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
- **Real-Runtime Userspace Tests and Harnesses** *(no unit tests)*: `cargo test`
- **Lint**: `cargo clippy --all-targets --all-features`
- **Format**: `cargo fmt --check`
- **ICM Link Check**: `python -I _tools/links.py`
- **ICM Work Index**: `python -I _tools/index.py work`

## Workspace Layout

> _Not scaffolded yet. Record exact crate names, responsibilities and feature flags (for example, `vulkan`, `d3d12` or `ndi`) here once `Cargo.toml` is created._
