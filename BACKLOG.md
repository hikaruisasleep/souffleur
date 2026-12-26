# souffleur — MVP Backlog

Actionable checklist translating [_shared/MVP.md](_shared/MVP.md) into smaller, dependency-ordered targets. Each target can be instantiated as a work unit in [work/CONTEXT.md](work/CONTEXT.md) using `_templates/feature/`.

> **Scope rule**: Only MVP targets belong here. Post-MVP features from [_shared/SPECIFICATION.md](_shared/SPECIFICATION.md) stay out of this checklist until the MVP acceptance scenarios pass.
> **Verification rule**: Every checked item must satisfy the build, runtime invariant, fuzzing/harness, and link-check gates in [_shared/engineering-style.md](_shared/engineering-style.md).

---

## 0. Foundation & Workspace Architecture

- [ ] Define Cargo workspace layout and crate boundaries (pure Rust domain crates, control-surface API crate, and MCP adapter seam isolated from `egui`, graphics APIs, and OS shells) and document in [_shared/stack.md](_shared/stack.md)
- [ ] Scaffold compiling Cargo workspace (`cargo build`, `cargo clippy --all-targets --all-features`, `cargo fmt --check`)
- [ ] Design and scaffold the **Agentic Coworking Control-Surface API**: typed, serializable `Command` / `Query` / `Event` protocol (with schema metadata) that both `egui` and MCP-based workflows call to inspect state and control the application surface
- [ ] Implement runtime invariant helpers (aggressive debug/dev assertions paired with safe, explicit release fallbacks)
- [ ] Implement shared monotonic clock abstraction for cross-output transition and timer synchronization
- [ ] Implement localization (`i18n`) dictionary loader with default-locale fallback and RTL-ready layout primitives
- [ ] Provide a headless/local transport seam over the control-surface API to ease MCP server integration and serve as a real-runtime end-to-end verification harness

---

## 1. Core Domain Model & Undo/Redo

- [ ] **Projects & Folders**: Hierarchical folders (create, rename, nest, delete) and ordered project playlists holding Shows, Media, Audio, Overlays, standalone PDFs, and colored Section dividers
- [ ] **Session Played State**: Track which project items have been presented during the current live session
- [ ] **Shows & Metadata**: Create, duplicate, categorize, search, and delete shows with core metadata (title, artist/author, copyright, CCLI, key, timestamps)
- [ ] **Slide Groups**: Parent/Child slide hierarchy with named, color-coded groups, reusable global group definitions, and group keyboard shortcuts
- [ ] **Layouts (Arrangements)**: Multiple named layouts per show referencing Slide Groups in any order (including repeats without duplicating slide text) and per-project-item layout overrides
- [ ] **Per-Layout Slide Attachments**: Attach background media, overlay, audio track, slide transition override, or disabled/skip flag to individual layout slides
- [ ] **Core Slide Items**:
  - [ ] Rich Text item (font, size, weight, color, outline/shadow, alignment, line spacing) with shrink-to-fit auto-sizing
  - [ ] Image and Video item (contain/cover/fill fit modes, cropping, loop, mute, volume)
  - [ ] Basic Shape item (rectangles, ellipses, lines)
  - [ ] Timer (countdown/count-up) and Digital Clock items
- [ ] **Templates**: Create and apply reusable slide templates that update styling while preserving text content, tagging decorative items so re-applying a template replaces them cleanly without duplication
- [ ] **Overlays**: Reusable overlay canvases with optional lock state so locked overlays survive "Clear Overlays"
- [ ] **Undo / Redo**: Consistent multi-step undo/redo history across all edits to shows, slides, items, projects, templates, overlays, and stage layouts

---

## 2. Portable Storage, Atomic Persistence & Starter Interop

- [ ] **Data Separation**: Separate portable user data (shows, projects, Bible databases, templates, overlays, stage layouts, output styles) from machine-local state (window bounds, display assignments, thumbnails, caches)
- [ ] **Crash-Safe Atomic Persistence**: Write-temp, flush/`fsync`, and atomic rename for all user data writes, plus autosave and corruption recovery
- [ ] **Local Backups**: Manual and automatic local backup creation and restore
- [ ] **Plain-Text Lyrics Importer**: Import plain text into a Show with automatic section/group detection (Verse, Chorus, Bridge, etc.)
- [ ] **PDF Importer**: Import PDF pages as slide images
- [ ] **Portable Export**: Export shows and projects as portable native bundles (with optional media bundling) and as PDF

---

## 3. Offline Scripture & Bible Database Engine

- [ ] **Normalized Bible Model**: Store `Translation` (metadata, custom display name, copyright/attribution, favorite) -> `Book` (number, canonical name, custom override, abbreviation) -> `Chapter` -> `Verse` in portable user data
- [ ] **Local Bible Importers**: Validate and import OSIS, Zefania, Beblia, OpenSong, and JSON Bible formats (with untrusted-input boundary validation and headless fuzzing)
- [ ] **Translation Administration**: Rename translations (custom display name), override malformed book names, mark favorites, reorder, and delete local databases
- [ ] **Navigation & Reference Parsing**: Browse by Book -> Chapter -> Verse (single verse or range) and parse natural references (for example, `"John 3:16-18"`, `"Psalm 23:1-3"`)
- [ ] **Full-Text Keyword Search**: Fast offline keyword search across a selected Bible database
- [ ] **Scripture Presentation & Save-as-Show**: Generate slides using configurable scripture templates (verses per slide, verse numbers, reference/version label, copyright/attribution), project live directly, or save passages as a Show in the active Project

---

## 4. Live Compositor, Vulkan Renderer & Multi-Output

- [ ] **Renderer Abstraction**: Define backend-agnostic live renderer traits so Vulkan is the primary backend and Direct3D 12 can be added cleanly as a fallback without leaking API types into domain or UI code
- [ ] **3-Layer Compositor**: Independently trigger, transition, and clear Background/Media, Slide, and Overlays layers (plus Clear All and Clear Audio)
- [ ] **Transition Engine**: Cut, Crossfade/Dissolve, and basic Slide/Scale transitions with configurable per-layer duration synchronized to the monotonic clock
- [ ] **Output Styles**: Per-output overrides for enabled layers, resolution/aspect ratio, cropping, background fit, max visible lines, template override, and first/last/all-slide metadata rendering
- [ ] **Output Lock ("Live Prepare")**: Freeze active outputs while navigating or editing ahead, then unlock and push updates cleanly without audience disruption
- [ ] **Physical Display Outputs**: Multi-monitor output windows with exact bounds, DPI-aware positioning, monitor identification overlay, and always-on-top control
- [ ] **Broadcast Production Output**: Implement at least one broadcast-ready output—transparent/alpha-channel output (key/fill or capture into OBS/vMix/ATEM) and/or NDI output

---

## 5. Media & Audio Playback

- [ ] **Media Library & Thumbnails**: Browse local media folders with off-thread thumbnail generation (never stalling live outputs)
- [ ] **Live Media Transport**: Play/pause, scrub, loop, mute, and adjust volume for video and image playback on Background and Slide layers
- [ ] **Audio Playback & Playlists**: Browse local audio folders, play/pause/stop tracks, control volume, run sequential/looping Audio Playlists, and fade out smoothly on stop or Clear Audio

---

## 6. Stage Confidence Display

- [ ] **Stage Layout Engine**: Configure and render Stage Layouts assigned to a physical stage monitor *(browser-based local-network Stage Layout view via `wgpu` is deferred to Post-MVP)*
- [ ] **Core Stage Items**: Render current slide text, next slide (`+1`) preview, slide notes, active countdown timer, and wall-clock time
- [ ] **Live Stage Messages**: Send real-time operator alerts/messages to the stage display with visual highlight/flash

---

## 7. `egui` Operator Workspaces & Ergonomics

- [ ] **Control-Surface Binding**: Route all operator workspace mutations and live triggers through the typed control-surface API so `egui` and MCP-based coworking workflows stay in lockstep
- [ ] **Show Workspace (Live Control)**: Project list, active show slide grid/list with group colors, layout selector, live multi-output preview, independent layer clear bar, and media/audio transport controls
- [ ] **Edit Workspace (Visual Canvas)**: WYSIWYG editor for slides, templates, and overlays with item selection, drag/resize, snaplines, and style inspector
- [ ] **Reflow / Text Edit Workspace**: Fast plain-text editing to paste, split, merge, and group lyrics and slides
- [ ] **Stage Workspace**: Configure Stage Layouts and send live stage messages
- [ ] **Settings Workspace**: General (language, data folder), Outputs/Displays, Output Styles, and basic UI Themes
- [ ] **Persistent Asset Drawer**: Collapsible drawer with tabs for Shows, Media, Overlays, Audio, Scripture, Timers, and Templates, supporting drag-and-drop onto slides, layouts, and projects
- [ ] **Global Quick Search**: Keyboard-accessible search to jump to any show, scripture reference, or media item immediately
- [ ] **Keyboard Navigation & IME Safety**: Arrow/spacebar slide stepping, group-shortcut jumping, and layer-clear hotkeys—strictly suppressed while typing in text inputs or during IME composition

---

## 8. MVP Acceptance Verification (Definition of Done)

Verify all seven scenarios from [_shared/MVP.md](_shared/MVP.md) offline on Windows (MVP target platform), alongside release-mode soak/fuzz runs of fallback paths:

- [ ] **Scenario 1 — Pre-Service Preparation**: Create project with section headers, import plain-text lyrics, organize Verse/Chorus groups, build a repeating-Chorus layout, apply a template, attach looping video background and announcement overlay
- [ ] **Scenario 2 — Dual-Destination Live Production**: Run full-screen projector output + transparent/alpha or NDI lower-third output in sync via keyboard stepping from the same slide data
- [ ] **Scenario 3 — Independent Layer Manipulation**: Trigger background video, step slides, show locked overlay, clear Slide layer without stopping background or locked overlay, and fade out audio independently
- [ ] **Scenario 4 — Stage Confidence & Live Operator Cue**: Run Stage Layout (current slide, next slide, countdown timer, notes) and push a live operator message immediately
- [ ] **Scenario 5 — Ad-Hoc Scripture Projection**: Import local Bible, search by reference (`"Psalm 23:1-3"`) and keyword, project live via scripture template, and save passage as a Show in the active Project
- [ ] **Scenario 6 — Live Recovery & Safe Editing**: Lock live outputs, fix an upcoming slide typo, undo/redo an accidental deletion, unlock cleanly with zero disruption, and survive force-close + reopen with zero data corruption
- [ ] **Scenario 7 — Agentic Coworking & Control-Surface Parity**: Drive slide stepping, layer clearing, show editing, scripture lookup/projection, stage messaging, and state queries through the typed control-surface API (headless/MCP seam) and verify operator UI and live outputs stay in lockstep
