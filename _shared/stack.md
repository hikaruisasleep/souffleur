# Tech Stack & Commands

One home for the locked-in implementation stack, architectural boundaries, and Cargo commands. Update the workspace crate layout here once the Cargo workspace is scaffolded.

## Stack

- **Language / Runtime**: Rust (Cargo workspace — layout TBD once scaffolded)
- **Operator-Facing UI**: `egui`
  - Keep `egui` strictly decoupled from pure Rust domain crates and from the live display render loop so UI work never stalls frame-critical audience or stage presentation.
  - Drive all mutations and live operations through a typed, serializable control-surface API (`Command` / `Query` / `Event`) so `egui` and MCP-based agentic coworking workflows share the exact same surface.
- **Viewer-Facing & Stage-Facing Live Displays**:
  - **Primary backend**: Vulkan
  - **Planned fallback**: Direct3D 12
  - Keep the live display compositor behind a backend-agnostic renderer abstraction so graphics API types never leak into domain or UI code.

## Commands

Run from the repository root:

- **Build**: `cargo build` (release: `cargo build --release`)
- **Test**: `cargo test`
- **Lint**: `cargo clippy --all-targets --all-features`
- **Format**: `cargo fmt --check`
- **ICM Link Check**: `python -I _tools/links.py`
- **ICM Work Index**: `python -I _tools/index.py work`

## Workspace Layout

> _Not scaffolded yet. Record exact crate names, responsibilities, and feature flags (e.g., `vulkan`, `d3d12`, `ndi`) here once `Cargo.toml` is created._
