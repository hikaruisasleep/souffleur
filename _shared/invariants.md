# System Invariants and Domain Reference

This file is the single source for non-negotiable architectural invariants, MVP scope guardrails and core domain model rules.

## Scope Guardrails (MVP First)

Follow [MVP.md](MVP.md) unless the user asks for a post-MVP feature. Keep interfaces and schemas extensible for [SPECIFICATION.md](SPECIFICATION.md).

- **In Scope (MVP — Windows)**: Projects and Folders (with standalone PDFs, sections and played state); Shows with Parent/Child Slide Groups and multiple Layouts; core Slide Items (Rich Text with shrink-to-fit, Image/Video, Basic Shapes, Timers and Clocks); Templates; 3-layer compositing (Background, Slide and Overlays with lock); Cut, Crossfade and basic transitions; multi-monitor outputs plus at least one broadcast-ready output (transparent/alpha or NDI); Output Styles; Output Lock ("Live Prepare"); Stage Layouts on physical stage monitors with stage messages; Media and Audio playback with basic Playlists; local offline Bible database management (OSIS, Zefania, Beblia, OpenSong and JSON import, reference parsing, keyword search, live projection and Save-as-Show); core Workspaces (Show, Edit, Reflow/Text, Stage and Settings); Asset Drawer; Quick Search; Keyboard Navigation; Undo/Redo; Portable vs. Machine-Local storage; Atomic Persistence and Backups; starter Import/Export (plain text, Bibles, media and PDF import; native bundle and PDF export); i18n and RTL readiness; and the command-first typed control-surface API and MCP-ready seam for external agentic coworking.
- **Deferred (Post-MVP — do not build yet)**: Linux support (not prioritized for MVP; macOS is not supported); DeckLink, OMT, RTMP, WebRTC, local video recording, multi-projector edge blending and live camera or screen capture; inline chords, click or line reveal, marquees, charts, tables, web embeds, QR codes, weather, audio visualizers, live captions, conditional visibility and timelines; procedural effects and Draw tools; audio routing matrix, DSP effects, metronome, Icecast and Now Playing; API-backed Bibles, parallel multi-version collections, Calendar and ICS; Actions/triggers engine, global variables, emitters, MIDI, HID, OSC, WebSocket, REST, timecode and OBS; all networked Companion Web Apps (Remote, Controller, Output Stream and browser-based Local Network Stage Layout View); legacy importers (ProPresenter, `.pptx`, EasyWorship, OpenLP, ChordPro and similar formats); cloud sync and external providers (Planning Center, Canva and similar services); and Operator Profiles and permissions.

## Non-Negotiable System Invariants

1. **Live-Show Reliability**: Active audience and stage outputs must not crash, block, stutter or drop frames during background work (imports, thumbnails, backups or network and hardware errors). Optional hardware and network integrations must fail gracefully and recover automatically.
2. **100% Offline-First**: Every core workflow — preparation, live control, media and audio playback, local Bible search and projection, and local stage display — must work with zero internet connectivity.
3. **Content and Presentation Decoupling**: Keep raw content (lyrics, scripture text and metadata) strictly separate from visual styling (Templates, Output Styles and Stage Layouts). One slide edit must update every output (for example, a full-screen projector and an alpha lower-third livestream) at the same time.
4. **Independent Layered Compositing**: Background/Media, Slide and Overlays (plus Effects after MVP) must operate as independent, clearable and transitionable layers. Synchronize transitions across all outputs against one monotonic clock.
5. **Portable vs. Machine-Local Data Separation**:
   - **Portable data**: Shows, Projects, Folders, Bible databases, Templates, Overlays, Stage Layouts, Output Styles, Themes and synced settings.
   - **Machine-local data**: Window bounds, monitor and display assignments, hardware device IDs, thumbnails, caches, logs and credentials.
   - Do not mix machine-local state into portable content files.
6. **Crash-Safe Atomic Persistence**: Write all user data atomically (write to temporary file, flush/`fsync`, then atomic rename) so sudden power loss or force-close does not corrupt shows, projects or Bible databases. Support autosave, local backups and corruption recovery.
7. **Domain Isolation and Runtime Verification**: Keep core domain logic (layout resolution, slide group ordering, template application, scripture reference parsing, Bible importers, plain-text section parsing, undo/redo history and transition or timer math) in pure Rust crates isolated from `egui`, graphics APIs (Vulkan and Direct3D 12) and OS shells. Do not write unit tests. Enforce internal invariants with debug runtime assertions (paired with verified release fallbacks so live outputs do not crash), headless fuzzers and real-runtime userspace harnesses (see [engineering-style.md](engineering-style.md)).
8. **Platform Target and Graphics Abstraction**: Target **Windows** for MVP. Linux is planned after MVP. macOS is not supported. Isolate OS-specific windowing, DPI, media codecs, audio devices, GPU selection and broadcast or capture drivers behind clean platform abstractions. Keep the live display compositor behind a backend-agnostic renderer abstraction so **Vulkan** is the primary backend and **Direct3D 12** can be added as a fallback.
9. **Operator Ergonomics and Safety**:
   - Suppress live keyboard shortcuts (slide stepping, group jumping and layer clearing) while the operator types in text inputs or composes IME text.
   - **Output Lock ("Live Prepare")** must freeze active outputs during non-destructive navigation and editing, then push updates cleanly on unlock.
   - **Undo / Redo** must work consistently across all edits to shows, slides, items, projects, templates, overlays and stage layouts.
10. **Localization and RTL Readiness**: Externalize all user-facing strings into locale dictionaries with a default-locale fallback. Use logical layout properties (RTL-ready) from day one.
11. **Agentic Coworking and Control-Surface API**: Build the application command-first. Route every operator action and state query (live control, layer clearing, show and project editing, scripture lookup and projection, stage messaging, output lock and state inspection) through one typed, serializable control-surface API (`Command` / `Query` / `Event`) decoupled from `egui`. Both the operator UI and MCP-based coworking workflows must use this same API so MCP tools integrate cleanly without UI scraping or duplicated logic.

## Core Domain Model (Quick Reference)

- **Folder, Project and ProjectItem**: Hierarchical folders hold ordered service playlists (`Project`). Each `ProjectItem` references a Show (with an optional layout override), Media, Audio or Playlist, Overlay, standalone PDF or Section divider, and tracks session `played` state.
- **Show, SlideGroup and Layout**:
  - A `Show` owns metadata, local media references, **Slide Groups** (a Parent Slide owning ordered Child Slides, backed by global group defaults for name, color and shortcut) and one or more named **Layouts** (arrangements).
  - A `Layout` references Slide Groups in any order — including repeats — without duplicating slide text. Each layout entry can attach per-occurrence overrides (background, overlay, audio, transition and disabled or skip flag).
- **Slide, Item and Template**:
  - A `Slide` holds notes, optional overrides and an ordered stack of `Item`s.
  - Applying a `Template` updates styling while preserving text content. Tag decorative items created by a template so applying another template replaces them cleanly without duplication.
- **Output, OutputStyle and Overlay**:
  - An `Output` targets a physical display or broadcast feed and binds to an `OutputStyle` (enabled layers, resolution and aspect ratio, crop, background fit, max visible lines, template override and metadata display rules).
  - Locked `Overlay`s survive "Clear Overlays" until explicitly unlocked.
- **StageLayout**: Follows an audience output and renders current slide, offset preview (`+1`), slide notes, active timer and clock, and live operator stage messages (with visual flash).
- **Bible Database**: Normalized `Translation (metadata, custom display name, copyright/attribution, favorite)` -> `Book (number, canonical name, custom override, abbreviation)` -> `Chapter` -> `Verse (number/label, text)`. Store Bible databases in portable user data.
