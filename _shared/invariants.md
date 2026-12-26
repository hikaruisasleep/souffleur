# System Invariants & Domain Quick Reference

One home for non-negotiable architectural invariants, MVP scope guardrails, and core domain model rules.

## Scope Guardrails (MVP First)

Default to [MVP.md](MVP.md) unless explicitly asked for a post-MVP feature, while keeping interfaces and schemas extensible for [SPECIFICATION.md](SPECIFICATION.md):

- **In Scope (MVP — Windows)**: Projects & Folders (with PDFs, sections & played state), Shows with Parent/Child Slide Groups & multiple Layouts, core Slide Items (Rich Text with shrink-to-fit, Image/Video, Basic Shapes, Timers & Clocks), Templates, 3-layer compositing (Background, Slide, Overlays with lock), Cut/Crossfade/basic transitions, Multi-monitor + at least one broadcast-ready output (transparent/alpha and/or NDI), Output Styles, Output Lock ("Live Prepare"), Stage Layouts on physical stage monitors with stage messages, Media & Audio playback + basic Playlists, local offline Bible database management (OSIS/Zefania/Beblia/OpenSong/JSON import, reference parsing, keyword search, live projection & Save-as-Show), Core Workspaces (Show, Edit, Reflow/Text, Stage, Settings), Asset Drawer, Quick Search, Keyboard Navigation, Undo/Redo, Portable vs. Machine-Local storage, Atomic Persistence & Backups, Starter Import/Export (plain text, Bibles, media, PDF import; native bundle & PDF export), i18n/RTL readiness, and the command-first typed control-surface API & MCP-ready seam for external agentic coworking.
- **Deferred (Post-MVP — do not build yet)**: Linux support (not prioritized for MVP; macOS is not supported); DeckLink/OMT/RTMP/WebRTC/recording/edge-blending/live camera & screen capture; inline chords, click/line reveal, marquees, charts/tables/web embeds/QR/weather/visualizers/captions/conditional visibility/timelines; procedural effects & Draw tools; audio routing matrix/DSP/metronome/Icecast/Now Playing; API-backed Bibles, parallel multi-version collections, Calendar/ICS; Actions/triggers engine, global variables, emitters, MIDI/HID/OSC/WebSocket/REST/timecode/OBS; all networked Companion Web Apps (Remote, Controller, Output Stream, and browser-based Local Network Stage Layout View); legacy importers (ProPresenter, `.pptx`, EasyWorship, OpenLP, ChordPro, etc.); cloud sync & external providers (Planning Center, Canva, etc.); Operator Profiles/permissions.

## Non-Negotiable System Invariants

1. **Live-Show Reliability**: Active audience and stage outputs must never crash, block, stutter, or drop frames due to background work (imports, thumbnails, backups, network/hardware hiccups). All optional hardware/network integrations must fail gracefully and recover automatically.
2. **100% Offline-First**: Every core workflow—preparation, live control, media/audio playback, local Bible search/projection, and local stage display—must operate with zero internet connectivity.
3. **Content / Presentation Decoupling**: Raw content (lyrics, scripture text, metadata) must stay strictly decoupled from visual styling (Templates, Output Styles, Stage Layouts). Editing a slide updates all outputs (e.g., full-screen projector + alpha lower-third livestream) simultaneously.
4. **Independent Layered Compositing**: Background/Media, Slide, and Overlays (plus Effects post-MVP) are independent, clearable, and transitionable layers. Transitions across multiple outputs must synchronize against a single consistent monotonic clock.
5. **Portable vs. Machine-Local Data Separation**:
   - **Portable data**: Shows, Projects, Folders, Bible databases, Templates, Overlays, Stage Layouts, Output Styles, Themes, synced settings.
   - **Machine-local data**: Window bounds, monitor/display assignments, hardware device IDs, thumbnails, caches, logs, credentials.
   - Never mix machine-local state into portable content files.
6. **Crash-Safe Atomic Persistence**: All writes to user data must be atomic (write-to-temp, flush/fsync, atomic rename) so sudden power loss or force-close never corrupts shows, projects, or Bible databases. Support autosave, local backups, and corruption recovery.
7. **Domain Isolation & Runtime Verification**: Keep core domain logic (layout resolution, slide group ordering, template application, scripture reference parsing, Bible importers, plain-text section parsing, undo/redo history, transition/timer math) in pure Rust crates strictly isolated from `egui`, graphics APIs (Vulkan/D3D12), and OS/platform shells. Do not write unit tests; enforce internal state invariants with dev runtime assertions (paired with verified release fallbacks so live outputs never crash), headless fuzzers, and real-runtime userspace harnesses (see [engineering-style.md](engineering-style.md)).
8. **Platform Target & Graphics Abstraction**: Target **Windows** for MVP (Linux is planned post-MVP; macOS is not supported). Isolate OS-specific windowing/DPI, media codecs, audio devices, GPU selection, and broadcast/capture drivers behind clean platform abstractions. Keep the live display compositor decoupled from raw graphics APIs behind a backend-agnostic renderer abstraction so **Vulkan** is the primary backend and **Direct3D 12** can be added cleanly as a fallback.
9. **Operator Ergonomics & Safety**:
   - Keyboard shortcuts for live stepping, group jumping, and layer clearing must be strictly suppressed while typing in text inputs or during IME composition.
   - **Output Lock ("Live Prepare")** must freeze live outputs while allowing non-destructive navigation and editing, then push updates cleanly on unlock.
   - **Undo / Redo** must work consistently across all content edits (shows, slides, items, projects, templates, overlays, stage layouts).
10. **Localization & RTL Readiness**: Externalize all user-facing strings into locale dictionaries (with fallback to a default locale) and use logical layout properties (RTL-ready) from day one.
11. **Agentic Coworking & Control-Surface API**: Scaffold the application command-first so every operator action and state query (live control, layer clearing, show/project editing, scripture lookup/projection, stage messaging, output lock, and state inspection) flows through a typed, serializable control-surface API (`Command` / `Query` / `Event`) decoupled from `egui`. Both the operator UI and MCP-based coworking workflows must drive this same API so MCP tools can be layered cleanly without UI scraping or duplicated logic.

## Core Domain Model (Quick Reference)

- **Folder / Project / ProjectItem**: Hierarchical folders contain ordered service playlists (`Project`). Each `ProjectItem` references a Show (with optional layout override), Media, Audio/Playlist, Overlay, PDF, or Section divider, and tracks session `played` state.
- **Show / SlideGroup / Layout**:
  - A `Show` owns metadata, local media references, **Slide Groups** (a Parent Slide owning ordered Child Slides, backed by global group defaults for name/color/shortcut), and one or more named **Layouts** (arrangements).
  - A `Layout` references Slide Groups in any order—including repeats—**without duplicating slide text**, and attaches per-occurrence overrides (background, overlay, audio, transition, disabled/skip flag).
- **Slide / Item / Template**:
  - A `Slide` holds notes, optional overrides, and an ordered stack of `Item`s.
  - Applying a `Template` updates styling while preserving text content; decorative items created by a template must be tagged so applying another template replaces them cleanly without duplication.
- **Output / OutputStyle / Overlay**:
  - An `Output` targets a physical display or broadcast feed and binds to an `OutputStyle` (enabled layers, resolution/aspect ratio, crop, background fit, max visible lines, template override, metadata display rules).
  - Locked `Overlay`s survive "Clear Overlays" until explicitly unlocked.
- **StageLayout**: Follows an audience output and renders current slide, offset preview (`+1`), slide notes, active timer/clock, and live operator stage messages (with visual flash).
- **Bible Database**: Normalized `Translation (metadata, custom display name, copyright/attribution, favorite)` -> `Book (number, canonical name, custom override, abbreviation)` -> `Chapter` -> `Verse (number/label, text)`. Stored in portable user data.
