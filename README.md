<h1 align="center">
  souffleur
</h1>

<p align="center">
  Offline-first live presentation and production software built in Rust for Windows (Linux planned).
</p>

<p align="center">
  <a href="https://github.com/hikaruisasleep/souffleur/tree/dev"><img alt="Status" src="https://img.shields.io/badge/status-in%20development-blue?style=for-the-badge" /></a>
  &nbsp;
  <a href="https://www.rust-lang.org/"><img alt="Built with Rust" src="https://img.shields.io/badge/built%20with-Rust-orange?style=for-the-badge" /></a>
  &nbsp;
  <a href="https://github.com/hikaruisasleep/souffleur"><img alt="GitHub Stars" src="https://img.shields.io/github/stars/hikaruisasleep/souffleur?style=for-the-badge" /></a>
</p>

<br />

## Short Description

**souffleur** is an offline-first live presentation and production application for churches, conferences, concerts, and live venues (Windows primary, Linux planned; macOS is not supported). It helps teams prepare, organize, and run lyrics, scripture, slideshows, media, audio, live graphics, and performer confidence displays in real time.

Built for live-show reliability, souffleur works 100% offline and separates content from visual presentation so one edit updates every output simultaneously—from full-screen auditorium projectors to transparent lower-third livestream feeds and stage confidence monitors.

## Core Capabilities (MVP Scope)

- **Decoupled Live Control and Multi-Output Display**: Drive independent physical displays and broadcast-ready outputs (transparent/alpha and/or NDI) from a dedicated operator workspace.
- **Independent Layered Compositing**: Trigger, transition, and clear Background/Media, Slide, and persistent Overlay layers independently.
- **Output Styles & Output Lock**: Render the same slide differently per destination (full-screen, cropped, or lower-third), and freeze live outputs while editing ahead ("Live Prepare").
- **Stage Confidence Displays**: Show performers current and next slides, slide notes, countdown timers, clocks, and live operator messages on dedicated stage monitors.
- **Offline Scripture & Media**: Import and search local Bible databases (OSIS, Zefania, Beblia, OpenSong, JSON), and play local video, images, PDFs, and audio playlists with crash-safe atomic persistence.
- **Agentic Coworking & MCP-Ready Control Surface**: Built command-first around a typed, serializable `Command` / `Query` / `Event` API shared by the operator UI and Model Context Protocol (MCP) workflows.

## Architecture & Tech Stack

- **Target Platforms**: Windows (MVP primary), Linux (planned post-MVP); macOS is not supported
- **Language**: Rust
- **Operator-Facing UI**: `egui`
- **Viewer-Facing & Stage-Facing Live Displays**: Vulkan (primary) with a planned Direct3D 12 fallback behind a backend-agnostic renderer abstraction (future browser-based stage view will use `wgpu`)
- **Control Surface**: Typed, serializable `Command` / `Query` / `Event` API designed for MCP-based coworking workflows

## Project Status

souffleur is in early development. Active work, architecture docs, and specifications live on the [`dev`](https://github.com/hikaruisasleep/souffleur/tree/dev) branch:

- [MVP Specification](https://github.com/hikaruisasleep/souffleur/blob/dev/_shared/MVP.md)
- [Full Product & Functional Specification](https://github.com/hikaruisasleep/souffleur/blob/dev/_shared/SPECIFICATION.md)

## Report an Issue or Request a Feature

If you find a bug or want to suggest a feature, open an [issue on GitHub](https://github.com/hikaruisasleep/souffleur/issues).

## Help the Development

Contributions are welcome once the initial Rust workspace is scaffolded on `dev`:

1. Clone this repository and switch to the `dev` branch:
   ```bash
   git clone https://github.com/hikaruisasleep/souffleur.git
   cd souffleur
   git checkout dev
   ```
2. Install the [Rust toolchain](https://rustup.rs/) (`rustc` and `cargo`).
3. Install the [Vulkan SDK](https://vulkan.lunarg.com/) for live display development.
4. Read `AGENTS.md` and `_shared/engineering-style.md` on `dev` for branching, invariant-checking, and contribution guidelines.
