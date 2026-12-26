# souffleur — Minimum Viable Product (MVP) Specification

> **Scope**: This document defines the **Minimum Viable Product (MVP)** for a rewrite or greenfield implementation of souffleur, derived from [SPECIFICATION.md](SPECIFICATION.md). It is **language-agnostic** and **architecture-agnostic**, and scopes the smallest cohesive feature set that genuinely fulfills the definition of **live presentation and production software**—capable of running a real live event end-to-end reliably, without the long-tail ecosystem complexity of the full specification.

---

## 1. What "Live Presentation and Production Software" Requires

A generic slideshow tool (like a basic slide deck viewer) is **not** live presentation and production software. To qualify as a viable live production MVP, the application must satisfy five non-negotiable operational criteria:

1. **Decoupled Live Control vs. Audience Output**: Operators work in a dedicated control interface with live previews while one or more independent audience/production outputs remain clean, uninterrupted, and frame-stable.
2. **Layered Real-Time Compositing**: Backgrounds (video/images), slide content (text/media), and persistent overlays (lower thirds, alerts, logos) operate on independent layers that can be triggered, transitioned, and cleared separately without interrupting each other.
3. **Content vs. Presentation Separation**: A single edit to lyrics or slide text must render simultaneously in different visual formats across outputs (e.g., full-screen on a main projector and lower-third with alpha/keying for a livestream switcher).
4. **Performer Confidence (Stage) Support**: Speakers and performers on stage must be able to see current/next slide content, notes, timers/clocks, and live operator cues independently of what the audience sees.
5. **Live-Show Resilience**: Everything must work 100% offline, with instant keyboard-driven navigation, non-destructive live editing (output lock / live prepare), reliable undo/redo, and atomic persistence that never corrupts data mid-event.

---

## 2. MVP Functional Scope (In-Scope)

### 2.1 Projects & Service Order
- **Projects & Folders**: Create, rename, nest, and delete folders and projects.
- **Ordered Service Playlist**: Add, reorder, and remove **Shows**, **Media** (images/videos), **Audio**, **Overlays**, **PDFs** (standalone project items), and colored **Section** dividers within a project.
- **Played-State Indicator**: Track which items have been presented during the current session.

### 2.2 Shows, Slide Groups & Layouts
- **Show Management**: Create, duplicate, categorize, search, and delete shows, with core metadata (title, artist/author, copyright, CCLI, key, timestamps).
- **Slide Groups & Parent/Child Slides**: Group slides into named, color-coded logical sections (e.g., Verse 1, Chorus, Bridge) with reusable global group definitions and optional group keyboard shortcuts.
- **Multiple Layouts (Arrangements)**: Reference a show's slide groups in any order (including repeating groups without duplicating text) and switch active layouts per show or per project item.
- **Per-Layout Slide Attachments**: Attach a background media item, overlay, audio track, slide transition override, or disabled/skip flag to individual slides in a layout.

### 2.3 Essential Slide Items & Styling
Support the core set of slide items needed for live events:
1. **Rich Text**: Multi-line styled text (font, size, weight, color, outline/shadow, alignment, line spacing) with **shrink-to-fit auto-sizing**.
2. **Image & Video Items**: Embedded media with fit mode (contain/cover/fill), cropping, loop, mute, and volume.
3. **Basic Shapes**: Rectangles, ellipses, and lines (for lower-third backdrops, dividers, and callouts).
4. **Timers & Clocks**: Countdown/count-up timer and digital clock (for pre-service countdowns and stage cues).

- **Templates**: Create and apply reusable slide templates that update item styling while preserving slide text content.

### 2.4 Layered Multi-Output Compositing & Production Output
- **Independent Layer Stack**:
  1. **Background / Media Layer** (looping/one-shot video or image)
  2. **Slide Layer** (active slide items + optional metadata display)
  3. **Overlays Layer** (one or more persistent graphics, with optional lock so they survive "Clear Overlays")
- **Independent Layer Controls**: Clear All, Clear Background, Clear Slide, Clear Overlays, and Clear Audio independently.
- **Transitions**: Cut and Crossfade/Dissolve (plus basic slide/scale) with configurable duration per layer.
- **Multi-Output Support**:
  - **Physical Display Outputs**: Assign outputs to specific monitors with exact bounds, DPI-aware positioning, monitor identification, and always-on-top control.
  - **Production / Broadcast Output**: Support at least **one** broadcast-ready feed—**transparent/alpha-channel output** (for key/fill or capture into OBS/vMix/ATEM) and/or **NDI output**—so the software integrates into a live video production pipeline.
- **Output Styles**: Per-output styling overrides (enabled layers, resolution/aspect ratio, cropping, background fit, max visible lines, template override, and first/last/all-slide metadata rendering).
- **Output Lock ("Live Prepare")**: Freeze active outputs while the operator edits slides or navigates ahead, then unlock/push updates cleanly.

### 2.5 Stage Confidence Display
- **Stage Layouts**: Configurable stage view assigned to a physical stage monitor. *(Browser-based local-network Stage Layout view is deferred to Post-MVP.)*
- **Essential Stage Items**:
  - Current slide text and Next slide (`+1`) preview
  - Slide notes
  - Active countdown timer and wall-clock time
  - Live **Stage Message / Alert** sent by the operator (with visual highlight/flash)

### 2.6 Media & Audio Playback
- **Media Library**: Browse local media folders with thumbnails, drag-and-drop onto slides/projects, and live playback controls (play/pause, scrub, loop, mute, volume).
- **Audio Playback**: Browse local audio folders, play/pause/stop tracks, adjust volume, and run basic sequential/looping **Audio Playlists** with fade-out on stop/clear.

### 2.7 Scripture & Bible Database Management
- **Local Bible Database Management**:
  - Import local Bible databases from common open formats (e.g., OSIS, Zefania, Beblia, OpenSong, JSON) into a normalized internal representation (**Books** with number/name/abbreviation → **Chapters** → **Verses** with number/text, plus translation metadata and copyright/attribution).
  - Manage installed translations: rename (custom display name), override malformed book names, mark favorites, reorder, and delete local Bible databases.
  - Store Bible databases in the portable user data directory so they work completely offline and are included in backups.
- **Lookup & Search**:
  - Browse by Book → Chapter → Verse (single verse or range selection).
  - Fast scripture reference parsing (e.g., `"John 3:16-18"`) and full-text keyword search within the selected Bible database.
- **Live Presentation & Show Creation**:
  - Present selected verse(s) directly to live outputs using a configurable scripture template (controlling verses per slide, verse numbers, reference/version label, and copyright/attribution display).
  - Save selected passages as a Show in the active Project for pre-service preparation.

### 2.8 Operator Workspace & Ergonomics
- **Core Workspaces**:
  1. **Show (Live Control)**: Project list, active show slide grid/list with group colors, layout selector, live multi-output preview, layer clear bar, and media/audio transport controls.
  2. **Edit (Visual Canvas)**: WYSIWYG slide, template, and overlay editor with selection, drag/resize, snaplines, and item style inspector.
  3. **Reflow / Text Edit**: Fast plain-text editing to paste, split, merge, and group lyrics/slides rapidly.
  4. **Stage**: Configure Stage Layout and send live stage messages.
  5. **Settings**: General (language, data folder), Outputs/Displays, Output Styles, and basic Themes.
- **Asset Drawer**: Collapsible drawer with tabs for **Shows**, **Media**, **Overlays**, **Audio**, **Scripture**, **Timers**, and **Templates**.
- **Quick Search**: Global keyboard-accessible search to jump to any show, scripture reference, or media item immediately.
- **Keyboard Navigation**: Arrow/spacebar slide stepping, group-shortcut jumping, and layer-clear hotkeys (safely suppressed when typing in text fields or IME composition).
- **Undo / Redo**: Consistent multi-step undo/redo across all content edits (shows, slides, items, projects, templates, overlays, stage layouts).

### 2.9 Data Portability, Basic Interop & Reliability
- **Portable vs. Machine-Local Data**: Separate portable user content (shows, projects, Bible databases, templates, overlays, stage layouts, styles) from machine-local state (window bounds, display assignments, thumbnails, caches).
- **Atomic Persistence & Backups**: Crash-safe writes, autosave, and manual/automatic local backup & restore.
- **Starter Import / Export**:
  - Import: Plain text (with automatic section/group detection), local Bible formats (OSIS, Zefania, Beblia, OpenSong, JSON), images, video, audio, and PDFs (as slide images).
  - Export: Portable native show/project bundle (with optional media bundling) and PDF export.
- **Localization Readiness**: Externalize all UI strings to a default locale dictionary with RTL-ready layout primitives from day one.

### 2.10 Agentic Coworking & Control-Surface API (MCP-Ready)
- **Command-First Control Surface**: Expose a clear, typed, serializable `Command` / `Query` / `Event` API (with discoverable schema metadata) decoupled from the operator UI, covering live show control, independent layer clearing, output lock, show/project/slide authoring, scripture lookup/projection, stage messaging, and live state inspection.
- **UI & MCP Parity**: Route operator UI actions through this same control-surface API so MCP-based agentic coworking workflows can observe and drive the application cleanly without UI scraping or duplicated business logic.
- **Headless / Local Transport Seam**: Provide a clean local transport seam over the control-surface API to ease MCP server integration and enable real-runtime end-to-end verification.

---

## 3. Explicitly Out of Scope for MVP (Deferred to Post-MVP)

To keep the MVP focused, fast to build, and rock-solid, the following features from [SPECIFICATION.md](SPECIFICATION.md) are intentionally deferred:

| Category | Deferred Features |
| :--- | :--- |
| **Platforms** | Linux support (deferred from MVP; not prioritized yet). macOS is not supported. |
| **Broadcast & Video Hardware** | Blackmagic DeckLink SDI/HDMI, OMT, RTMP multi-destination streaming, WebRTC, local video file recording, multi-projector edge blending, live camera/screen capture inputs |
| **Advanced Slide Content** | Inline chords & transposition, progressive click/line reveal, scrolling marquees, charts, tables, web embeds, QR codes, weather, audio visualizers, live captions, conditional visibility trees, slide/project timelines |
| **Procedural Visuals & Drawing** | Built-in procedural effects library (aurora, rain, mesh gradients, etc.), Draw/live annotation tools (spotlight, pointer, zoom, paint, particles) |
| **Audio Engineering** | Multichannel audio routing matrix, real-time DSP effects chain (EQ, compressor, limiter, reverb, sidechain, etc.), metronome, channel recording, Icecast, Now Playing export |
| **Advanced Scripture & Calendar** | API-backed online Bible providers with caching, multi-version parallel Bible collections with versification offsets, per-translation-count templates (2–4 translations), Calendar view, recurring scheduled events, ICS sync |
| **Automation & External Control** | Actions/triggers engine, global variables, emitters, MIDI, HID, OSC, WebSocket/REST API, LTC/MTC timecode, OBS / PowerPoint / LibreOffice remote control (the core typed control-surface API & MCP-ready seam are in MVP) |
| **Companion Apps** | All local-network companion web apps: Remote control app, Controller pad app, Output Stream web app, and browser-based Local Network Stage Layout View (MVP Stage Display uses physical stage monitors only) |
| **Ecosystem & Importers** | Legacy presentation importers (ProPresenter, PowerPoint `.pptx` native, EasyWorship, OpenLP, ChordPro, etc.), external content providers (Planning Center, ChurchApps, Canva, AmazingLife, OnStage), cloud sync (S3/ChurchApps) |
| **Access Control** | Operator Profiles and permissions |

---

## 4. MVP Acceptance Scenarios (Definition of Done)

The MVP is complete when a real operator can execute all seven scenarios offline on Windows without crashes, visual glitches, or data loss:

1. **Pre-Service Preparation**:
   - Create a new Project with section headers, import lyrics from plain text into a Show, organize them into Verse/Chorus groups, create a custom Layout repeating the Chorus, apply a Template, and attach a looping video background and an announcement Overlay.
2. **Dual-Destination Live Production**:
   - Configure two simultaneous outputs: Output A (full-screen projector with full-screen Output Style) and Output B (transparent/alpha or NDI lower-third Output Style for livestream).
   - Step through slides using the keyboard; verify both outputs transition smoothly in sync while rendering their respective styles from the same slide data.
3. **Independent Layer Manipulation**:
   - Trigger a background video, step through multiple slides over it, display a locked lower-third Overlay, clear the Slide layer without stopping the background or locked overlay, then fade out background audio independently.
4. **Stage Confidence & Live Operator Cue**:
   - Run a Stage Layout showing current slide, next slide, countdown timer, and slide notes; send a live message from the operator desk and verify it appears immediately on the stage display.
5. **Ad-Hoc Scripture Projection**:
   - Import a local Bible database, search for a verse range by reference (e.g., `"Psalm 23:1-3"`) and by keyword, project it live directly from the Scripture drawer using a scripture template, and save a passage as a Show in the active Project.
6. **Live Recovery & Safe Editing**:
   - Lock live outputs during an active slide, fix a typo on an upcoming slide, undo/redo an accidental deletion, unlock outputs, and advance to the corrected slide with zero visible disruption to the audience. Force-close the application and reopen it to verify no saved show, project, or Bible database data is corrupted.
7. **Agentic Coworking & Control-Surface Parity**:
   - Drive slide stepping, layer clearing, show editing, scripture lookup/projection, stage messaging, and live state queries through the typed control-surface API (headless/MCP seam) and verify the operator UI and active live outputs stay in exact lockstep.

---

## 5. Suggested Post-MVP Expansion Order

Once the MVP is stable in live use, expand toward [SPECIFICATION.md](SPECIFICATION.md) in cohesive phases:

1. **Phase 2 — Church & Presentation Ecosystem**: API-backed Bibles & multi-version parallel Scripture Collections, high-priority importers (ProPresenter, PowerPoint, ChordPro, OpenLP, EasyWorship), and Chords mode.
2. **Phase 3 — Networked Control & Automation**: Companion Remote/Controller/Stage web apps (including browser-based Local Network Stage Layout View), Actions/Variables/Triggers, and external control protocols (OSC, WebSocket/REST API, MIDI, HID, OBS).
3. **Phase 4 — Advanced Broadcast & Audio**: RTMP streaming & recording, Blackmagic/OMT/WebRTC, live camera/screen capture, multi-projector edge blending, and the Audio Routing/DSP engine.
4. **Phase 5 — Cloud, Scheduling & Creative Tools**: External content providers (Planning Center, ChurchApps, Canva), Cloud Sync, Calendar/Timelines/Timecode, Operator Profiles, Procedural Effects, and Draw tools.
