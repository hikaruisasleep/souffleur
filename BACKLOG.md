# souffleur — MVP Backlog

This checklist translates [_shared/MVP.md](_shared/MVP.md) into small, dependency-ordered targets. Stamp any target as a work unit in [work/CONTEXT.md](work/CONTEXT.md) using `_templates/feature/`.

> **Scope rule**: Put only MVP targets in this file. Keep post-MVP features from [_shared/SPECIFICATION.md](_shared/SPECIFICATION.md) out of this checklist until all seven MVP acceptance scenarios pass.
> **Verification rule**: Every checked item must pass the build, runtime invariant, fuzzing/harness and link-check gates in [_shared/engineering-style.md](_shared/engineering-style.md).

---

## 0. Foundation and Workspace Architecture

- [x] Define the Cargo workspace layout and crate boundaries (pure Rust domain crates, control-surface API crate and MCP adapter seam isolated from `egui`, graphics APIs and OS shells) and document them in [_shared/stack.md](_shared/stack.md)
- [x] Scaffold a compiling Cargo workspace (`cargo build`, `cargo clippy --all-targets --all-features` and `cargo fmt --check`)
- [x] Design and scaffold the **Agentic Coworking Control-Surface API**: a typed, serializable `Command` / `Query` / `Event` protocol (with schema metadata) that both `egui` and MCP-based workflows call to inspect state and control the surface
- [x] Implement runtime invariant helpers (strict debug assertions paired with safe, explicit release fallbacks)
- [x] Implement a shared monotonic clock abstraction for cross-output transition and timer synchronization
- [x] Implement a localization (`i18n`) dictionary loader with default-locale fallback and RTL-ready layout primitives
- [x] Provide a headless/local transport seam over the control-surface API to simplify MCP server integration and serve as a real-runtime userspace harness

---

## 1. Core Domain Model and Undo/Redo

- [x] **Projects and Folders**: Create, rename, nest and delete folders and ordered project playlists holding Shows, Media, Audio, Overlays, standalone PDFs and colored Section dividers
- [x] **Session Played State**: Track which project items have been presented during the current live session
- [x] **Shows and Metadata**: Create, duplicate, categorize, search and delete shows with core metadata (title, artist/author, copyright, CCLI, key and timestamps)
- [x] **Slide Groups**: Build the Parent/Child slide hierarchy with named, color-coded groups, reusable global group definitions and group keyboard shortcuts
- [x] **Layouts (Arrangements)**: Support multiple named layouts per show that reference Slide Groups in any order (including repeats without duplicating slide text) and per-project-item layout overrides
- [x] **Per-Layout Slide Attachments**: Attach background media, overlay, audio track, slide transition override or disabled/skip flag to individual layout slides
- [x] **Core Slide Items**:
  - [x] Rich Text item (font, size, weight, color, outline/shadow, alignment and line spacing) with shrink-to-fit auto-sizing
  - [x] Image and Video item (contain, cover and fill fit modes, cropping, loop, mute and volume)
  - [x] Basic Shape item (rectangles, ellipses and lines)
  - [x] Timer (countdown/count-up) and Digital Clock items
- [x] **Templates**: Create and apply reusable slide templates that update styling while preserving text content, tagging decorative items so re-applying a template replaces them cleanly without duplication
- [x] **Overlays**: Support reusable overlay canvases with an optional lock state so locked overlays survive "Clear Overlays"
- [x] **Undo / Redo**: Implement consistent multi-step undo/redo history across all edits to shows, slides, items, projects, templates, overlays and stage layouts

---

## 2. Portable Storage, Atomic Persistence and Starter Interop

- [ ] **Data Separation**: Separate portable user data (shows, projects, Bible databases, templates, overlays, stage layouts and output styles) from machine-local state (window bounds, display assignments, thumbnails and caches)
- [ ] **Crash-Safe Atomic Persistence**: Write to temporary files, flush/`fsync` and rename atomically for all user data writes, with autosave and corruption recovery
- [ ] **Local Backups**: Support manual and automatic local backup creation and restore
- [ ] **Plain-Text Lyrics Importer**: Import plain text into a Show with automatic section/group detection (Verse, Chorus, Bridge and similar labels)
- [ ] **PDF Importer**: Import PDFs as standalone project items or slide images
- [ ] **Portable Export**: Export shows and projects as portable native bundles (with optional media bundling) and as PDF

---

## 3. Offline Scripture and Bible Database Engine

- [ ] **Normalized Bible Model**: Store `Translation` (metadata, custom display name, copyright/attribution and favorite) -> `Book` (number, canonical name, custom override and abbreviation) -> `Chapter` -> `Verse` in portable user data
- [ ] **Local Bible Importers**: Validate and import OSIS, Zefania, Beblia, OpenSong and JSON Bible formats with untrusted-input boundary validation and headless fuzzing
- [ ] **Translation Administration**: Rename translations with custom display names, override malformed book names, mark favorites, reorder and delete local databases
- [ ] **Navigation and Reference Parsing**: Browse by Book -> Chapter -> Verse (single verse or range) and parse natural references (for example, `"John 3:16-18"` and `"Psalm 23:1-3"`)
- [ ] **Full-Text Keyword Search**: Support fast offline keyword search across a selected Bible database
- [ ] **Scripture Presentation and Save-as-Show**: Generate slides using configurable scripture templates (verses per slide, verse numbers, reference and version label, and copyright/attribution), project live directly or save passages as a Show in the active Project

---

## 4. Live Compositor, Vulkan Renderer and Multi-Output

- [ ] **Renderer Abstraction**: Define backend-agnostic live renderer traits so Vulkan is the primary backend and Direct3D 12 can be added cleanly as a fallback without leaking API types into domain or UI code
- [ ] **3-Layer Compositor**: Independently trigger, transition and clear Background/Media, Slide and Overlays layers (plus Clear All and Clear Audio)
- [ ] **Transition Engine**: Implement Cut, Crossfade/Dissolve and basic Slide/Scale transitions with configurable per-layer duration synchronized to the monotonic clock
- [ ] **Output Styles**: Support per-output overrides for enabled layers, resolution and aspect ratio, cropping, background fit, max visible lines, template override and first/last/all-slide metadata rendering
- [ ] **Output Lock ("Live Prepare")**: Freeze active outputs while navigating or editing ahead, then unlock and push updates cleanly without audience disruption
- [ ] **Physical Display Outputs**: Support multi-monitor output windows with exact bounds, DPI-aware positioning, monitor identification overlay and always-on-top control
- [ ] **Broadcast Production Output**: Implement at least one broadcast-ready output — transparent/alpha-channel output (key/fill or capture into OBS, vMix or ATEM) or NDI output

---

## 5. Media and Audio Playback

- [ ] **Media Library and Thumbnails**: Browse local media folders with off-thread thumbnail generation that does not stall live outputs
- [ ] **Live Media Transport**: Support play/pause, scrub, loop, mute and volume controls for video and image playback on Background and Slide layers
- [ ] **Audio Playback and Playlists**: Browse local audio folders, play/pause/stop tracks, control volume, run sequential or looping Audio Playlists and fade out smoothly on stop or Clear Audio

---

## 6. Stage Confidence Display

- [ ] **Stage Layout Engine**: Configure and render Stage Layouts assigned to a physical stage monitor *(browser-based local-network Stage Layout view via `wgpu` is deferred to Post-MVP)*
- [ ] **Core Stage Items**: Render current slide text, next slide (`+1`) preview, slide notes, active countdown timer and wall-clock time
- [ ] **Live Stage Messages**: Send real-time operator alerts and messages to the stage display with visual highlight or flash

---

## 7. `egui` Operator Workspaces and Ergonomics

- [ ] **Control-Surface Binding**: Route all operator workspace mutations and live triggers through the typed control-surface API so `egui` and MCP-based coworking workflows stay in lockstep
- [ ] **Show Workspace (Live Control)**: Build project list, active show slide grid/list with group colors, layout selector, live multi-output preview, independent layer clear bar and media/audio transport controls
- [ ] **Edit Workspace (Visual Canvas)**: Build WYSIWYG editor for slides, templates and overlays with item selection, drag/resize, snaplines and style inspector
- [ ] **Reflow / Text Edit Workspace**: Build fast plain-text editor to paste, split, merge and group lyrics and slides
- [ ] **Stage Workspace**: Configure Stage Layouts and send live stage messages
- [ ] **Settings Workspace**: Build General (language and data folder), Outputs/Displays, Output Styles and basic UI Themes settings
- [ ] **Persistent Asset Drawer**: Build collapsible drawer with tabs for Shows, Media, Overlays, Audio, Scripture, Timers and Templates, with drag-and-drop onto slides, layouts and projects
- [ ] **Global Quick Search**: Build keyboard-accessible search to jump to any show, scripture reference or media item immediately
- [ ] **Keyboard Navigation and IME Safety**: Support arrow/spacebar slide stepping, group-shortcut jumping and layer-clear hotkeys — strictly suppressed while typing in text inputs or composing IME text

---

## 8. MVP Acceptance Verification (Definition of Done)

Verify all seven scenarios from [_shared/MVP.md](_shared/MVP.md) offline on Windows (MVP target platform), alongside release-mode soak and fuzz runs of fallback paths:

- [ ] **Scenario 1 — Pre-Service Preparation**: Create a project with section headers, import plain-text lyrics, organize Verse and Chorus groups, build a repeating-Chorus layout, apply a template, and attach a looping video background and announcement overlay
- [ ] **Scenario 2 — Dual-Destination Live Production**: Run a full-screen projector output and a transparent/alpha or NDI lower-third output in sync via keyboard stepping from the same slide data
- [ ] **Scenario 3 — Independent Layer Manipulation**: Trigger a background video, step slides, show a locked overlay, clear the Slide layer without stopping the background or locked overlay, and fade out audio independently
- [ ] **Scenario 4 — Stage Confidence and Live Operator Cue**: Run a Stage Layout (current slide, next slide, countdown timer and notes) and push a live operator message immediately
- [ ] **Scenario 5 — Ad-Hoc Scripture Projection**: Import a local Bible, search by reference (`"Psalm 23:1-3"`) and keyword, project live via a scripture template, and save a passage as a Show in the active Project
- [ ] **Scenario 6 — Live Recovery and Safe Editing**: Lock live outputs, fix an upcoming slide typo, undo and redo an accidental deletion, unlock cleanly with zero disruption, and survive force-close and reopen with zero data corruption
- [ ] **Scenario 7 — Agentic Coworking and Control-Surface Parity**: Drive slide stepping, layer clearing, show editing, scripture lookup and projection, stage messaging and state queries through the typed control-surface API (headless/MCP seam), and confirm the operator UI and live outputs stay in lockstep
