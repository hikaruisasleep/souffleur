# souffleur — Minimum Viable Product (MVP) Specification

> **Scope**: This document defines the **Minimum Viable Product (MVP)** for a rewrite or greenfield build of souffleur, derived from [SPECIFICATION.md](SPECIFICATION.md). It is **language-agnostic** and **architecture-agnostic**. It scopes the smallest cohesive feature set that qualifies as **live presentation and production software** — capable of running a real live event end to end without the long-tail ecosystem complexity of the full specification.

---

## 1. What "Live Presentation and Production Software" Requires

A basic slide deck viewer is **not** live presentation and production software. To qualify as a viable live production MVP, the application must meet five operational criteria:

1. **Decoupled Live Control vs. Audience Output**: Operators work in a dedicated control interface with live previews while one or more independent audience and production outputs stay clean, uninterrupted and frame-stable.
2. **Layered Real-Time Compositing**: Backgrounds (video and images), slide content (text and media) and persistent overlays (lower thirds, alerts and logos) operate on independent layers. Operators can trigger, transition and clear each layer without interrupting the others.
3. **Content vs. Presentation Separation**: One edit to lyrics or slide text must render in different visual formats across outputs at the same time (for example, full-screen on a main projector and lower-third with alpha/keying for a livestream switcher).
4. **Performer Confidence (Stage) Support**: Speakers and performers on stage must see current and next slide content, notes, timers, clocks and live operator cues independently of what the audience sees.
5. **Live-Show Resilience**: Core workflows must work 100% offline with instant keyboard navigation, non-destructive live editing (output lock / live prepare), reliable undo/redo and atomic persistence that does not corrupt data mid-event.

---

## 2. MVP Functional Scope (In-Scope)

### 2.1 Projects and Service Order
- **Projects and Folders**: Create, rename, nest and delete folders and projects.
- **Ordered Service Playlist**: Add, reorder and remove **Shows**, **Media** (images and videos), **Audio**, **Overlays**, standalone **PDFs** and colored **Section** dividers inside a project.
- **Played-State Indicator**: Track which items have been presented during the current session.

### 2.2 Shows, Slide Groups and Layouts
- **Show Management**: Create, duplicate, categorize, search and delete shows with core metadata (title, artist/author, copyright, CCLI, key and timestamps).
- **Slide Groups and Parent/Child Slides**: Group slides into named, color-coded logical sections (for example, Verse 1, Chorus and Bridge) with reusable global group definitions and optional group keyboard shortcuts.
- **Multiple Layouts (Arrangements)**: Reference a show's slide groups in any order — including repeated groups without duplicating text — and switch active layouts per show or per project item.
- **Per-Layout Slide Attachments**: Attach a background media item, overlay, audio track, slide transition override or disabled/skip flag to individual slides in a layout.

### 2.3 Essential Slide Items and Styling
Support four core slide item types for live events:

1. **Rich Text**: Multi-line styled text (font, size, weight, color, outline/shadow, alignment and line spacing) with **shrink-to-fit auto-sizing**.
2. **Image and Video Items**: Embedded media with fit mode (contain, cover or fill), cropping, loop, mute and volume.
3. **Basic Shapes**: Rectangles, ellipses and lines for lower-third backdrops, dividers and callouts.
4. **Timers and Clocks**: Countdown/count-up timer and digital clock for pre-service countdowns and stage cues.

- **Templates**: Create and apply reusable slide templates that update item styling while preserving slide text content.

### 2.4 Layered Multi-Output Compositing and Production Output
- **Independent Layer Stack**:
  1. **Background / Media Layer**: Looping or one-shot video or image.
  2. **Slide Layer**: Active slide items plus optional metadata display.
  3. **Overlays Layer**: One or more persistent graphics, with an optional lock so locked overlays survive "Clear Overlays".
- **Independent Layer Controls**: Clear All, Clear Background, Clear Slide, Clear Overlays and Clear Audio independently.
- **Transitions**: Cut and Crossfade/Dissolve (plus basic slide and scale) with configurable duration per layer.
- **Multi-Output Support**:
  - **Physical Display Outputs**: Assign outputs to specific monitors with exact bounds, DPI-aware positioning, monitor identification and always-on-top control.
  - **Production / Broadcast Output**: Support at least **one** broadcast-ready feed — **transparent/alpha-channel output** (for key/fill or capture into OBS, vMix or ATEM) or **NDI output** — so the software integrates into a live video production pipeline.
- **Output Styles**: Per-output styling overrides for enabled layers, resolution and aspect ratio, cropping, background fit, max visible lines, template override and first/last/all-slide metadata rendering.
- **Output Lock ("Live Prepare")**: Freeze active outputs while the operator edits slides or navigates ahead, then unlock and push updates cleanly.

### 2.5 Stage Confidence Display
- **Stage Layouts**: Configurable stage view assigned to a physical stage monitor. *(Browser-based local-network Stage Layout view is deferred to Post-MVP.)*
- **Essential Stage Items**:
  - Current slide text and Next slide (`+1`) preview
  - Slide notes
  - Active countdown timer and wall-clock time
  - Live **Stage Message / Alert** sent by the operator (with visual highlight or flash)

### 2.6 Media and Audio Playback
- **Media Library**: Browse local media folders with thumbnails, drag and drop onto slides and projects, and control live playback (play/pause, scrub, loop, mute and volume).
- **Audio Playback**: Browse local audio folders, play/pause/stop tracks, adjust volume and run sequential or looping **Audio Playlists** with fade-out on stop or clear.

### 2.7 Scripture and Bible Database Management
- **Local Bible Database Management**:
  - Import local Bible databases from open formats (OSIS, Zefania, Beblia, OpenSong and JSON) into a normalized structure (**Books** with number, name and abbreviation -> **Chapters** -> **Verses** with number and text, plus translation metadata and copyright/attribution).
  - Manage installed translations: rename with a custom display name, override malformed book names, mark favorites, reorder and delete local Bible databases.
  - Store Bible databases in the portable user data directory so they work completely offline and stay included in backups.
- **Lookup and Search**:
  - Browse by Book -> Chapter -> Verse (single verse or range selection).
  - Parse scripture references fast (for example, `"John 3:16-18"`) and run full-text keyword search within the selected Bible database.
- **Live Presentation and Show Creation**:
  - Present selected verses directly to live outputs with a configurable scripture template (verses per slide, verse numbers, reference and version label, and copyright/attribution display).
  - Save selected passages as a Show in the active Project for pre-service preparation.

### 2.8 Operator Workspace and Ergonomics
- **Core Workspaces**:
  1. **Show (Live Control)**: Project list, active show slide grid/list with group colors, layout selector, live multi-output preview, layer clear bar and media/audio transport controls.
  2. **Edit (Visual Canvas)**: WYSIWYG slide, template and overlay editor with selection, drag/resize, snaplines and item style inspector.
  3. **Reflow / Text Edit**: Fast plain-text editor to paste, split, merge and group lyrics and slides.
  4. **Stage**: Configure Stage Layouts and send live stage messages.
  5. **Settings**: General (language and data folder), Outputs/Displays, Output Styles and basic Themes.
- **Asset Drawer**: Collapsible drawer with tabs for **Shows**, **Media**, **Overlays**, **Audio**, **Scripture**, **Timers** and **Templates**.
- **Quick Search**: Global keyboard-accessible search to jump to any show, scripture reference or media item immediately.
- **Keyboard Navigation**: Arrow/spacebar slide stepping, group-shortcut jumping and layer-clear hotkeys — strictly suppressed while typing in text fields or composing IME text.
- **Undo / Redo**: Consistent multi-step undo/redo across all content edits (shows, slides, items, projects, templates, overlays and stage layouts).

### 2.9 Data Portability, Basic Interop and Reliability
- **Portable vs. Machine-Local Data**: Separate portable user content (shows, projects, Bible databases, templates, overlays, stage layouts and styles) from machine-local state (window bounds, display assignments, thumbnails and caches).
- **Atomic Persistence and Backups**: Crash-safe writes, autosave and manual or automatic local backup and restore.
- **Starter Import and Export**:
  - Import: Plain text (with automatic section/group detection), local Bible formats (OSIS, Zefania, Beblia, OpenSong and JSON), images, video, audio and PDFs (as standalone items or slide images).
  - Export: Portable native show/project bundle (with optional media bundling) and PDF export.
- **Localization Readiness**: Externalize all UI strings to a default locale dictionary with RTL-ready layout primitives from day one.

### 2.10 Agentic Coworking and Control-Surface API (MCP-Ready)
- **Command-First Control Surface**: Expose a clear, typed, serializable `Command` / `Query` / `Event` API (with discoverable schema metadata) decoupled from the operator UI. Cover live show control, independent layer clearing, output lock, show/project/slide authoring, scripture lookup and projection, stage messaging and live state inspection.
- **UI and MCP Parity**: Route operator UI actions through this same control-surface API so MCP-based agentic coworking workflows observe and drive the application cleanly without UI scraping or duplicated logic.
- **Headless / Local Transport Seam**: Provide a clean local transport seam over the control-surface API to simplify MCP server integration and enable real-runtime userspace verification.

---

## 3. Explicitly Out of Scope for MVP (Deferred to Post-MVP)

To keep the MVP focused, fast to build and reliable, these features from [SPECIFICATION.md](SPECIFICATION.md) are deferred:

| Category | Deferred Features |
| :--- | :--- |
| **Platforms** | Linux support (deferred from MVP; not prioritized yet). macOS is not supported. |
| **Broadcast and Video Hardware** | Blackmagic DeckLink SDI/HDMI, OMT, RTMP multi-destination streaming, WebRTC, local video file recording, multi-projector edge blending, live camera and screen capture inputs |
| **Advanced Slide Content** | Inline chords and transposition, progressive click/line reveal, scrolling marquees, charts, tables, web embeds, QR codes, weather, audio visualizers, live captions, conditional visibility trees and slide/project timelines |
| **Procedural Visuals and Drawing** | Built-in procedural effects library (aurora, rain, mesh gradients and similar effects) and Draw live annotation tools (spotlight, pointer, zoom, paint and particles) |
| **Audio Engineering** | Multichannel audio routing matrix, real-time DSP effects chain (EQ, compressor, limiter, reverb, sidechain and similar effects), metronome, channel recording, Icecast and Now Playing export |
| **Advanced Scripture and Calendar** | API-backed online Bible providers with caching, multi-version parallel Bible collections with versification offsets, per-translation-count templates (2–4 translations), Calendar view, recurring scheduled events and ICS sync |
| **Automation and External Control** | Actions/triggers engine, global variables, emitters, MIDI, HID, OSC, WebSocket/REST API, LTC/MTC timecode and OBS, PowerPoint or LibreOffice remote control (the core typed control-surface API and MCP-ready seam are in MVP) |
| **Companion Apps** | All local-network companion web apps: Remote control app, Controller pad app, Output Stream web app and browser-based Local Network Stage Layout View (MVP Stage Display uses physical stage monitors only) |
| **Ecosystem and Importers** | Legacy presentation importers (ProPresenter, PowerPoint `.pptx` native, EasyWorship, OpenLP, ChordPro and similar formats), external content providers (Planning Center, ChurchApps, Canva, AmazingLife and OnStage) and cloud sync (S3 and ChurchApps) |
| **Access Control** | Operator Profiles and permissions |

---

## 4. MVP Acceptance Scenarios (Definition of Done)

The MVP is complete when a real operator executes all seven scenarios offline on Windows without crashes, visual glitches or data loss:

1. **Pre-Service Preparation**:
   - Create a project with section headers, import lyrics from plain text into a Show, organize them into Verse and Chorus groups, create a custom Layout that repeats the Chorus, apply a Template, and attach a looping video background and an announcement Overlay.
2. **Dual-Destination Live Production**:
   - Configure two simultaneous outputs: Output A (full-screen projector with a full-screen Output Style) and Output B (transparent/alpha or NDI lower-third Output Style for livestream).
   - Step through slides with the keyboard and confirm both outputs transition smoothly in sync while rendering their respective styles from the same slide data.
3. **Independent Layer Manipulation**:
   - Trigger a background video, step through multiple slides over it, display a locked lower-third Overlay, clear the Slide layer without stopping the background or locked overlay, then fade out background audio independently.
4. **Stage Confidence and Live Operator Cue**:
   - Run a Stage Layout showing current slide, next slide, countdown timer and slide notes. Send a live message from the operator desk and confirm it appears immediately on the stage display.
5. **Ad-Hoc Scripture Projection**:
   - Import a local Bible database, search for a verse range by reference (for example, `"Psalm 23:1-3"`) and by keyword, project it live from the Scripture drawer with a scripture template, and save a passage as a Show in the active Project.
6. **Live Recovery and Safe Editing**:
   - Lock live outputs during an active slide, fix a typo on an upcoming slide, undo and redo an accidental deletion, unlock outputs and advance to the corrected slide with zero visible disruption to the audience. Force-close the application and reopen it to confirm zero corruption in saved shows, projects or Bible databases.
7. **Agentic Coworking and Control-Surface Parity**:
   - Drive slide stepping, layer clearing, show editing, scripture lookup and projection, stage messaging and live state queries through the typed control-surface API (headless/MCP seam). Confirm the operator UI and active live outputs stay in exact lockstep.

---

## 5. Suggested Post-MVP Expansion Order

Once the MVP is stable in live use, expand toward [SPECIFICATION.md](SPECIFICATION.md) in four cohesive phases:

1. **Phase 2 — Church and Presentation Ecosystem**: API-backed Bibles, multi-version parallel Scripture Collections, high-priority importers (ProPresenter, PowerPoint, ChordPro, OpenLP and EasyWorship) and Chords mode.
2. **Phase 3 — Networked Control and Automation**: Companion Remote, Controller and Stage web apps (including browser-based Local Network Stage Layout View), Actions/Variables/Triggers and external control protocols (OSC, WebSocket/REST API, MIDI, HID and OBS).
3. **Phase 4 — Advanced Broadcast and Audio**: RTMP streaming and recording, Blackmagic/OMT/WebRTC, live camera and screen capture, multi-projector edge blending and the Audio Routing/DSP engine.
4. **Phase 5 — Cloud, Scheduling and Creative Tools**: External content providers (Planning Center, ChurchApps and Canva), Cloud Sync, Calendar/Timelines/Timecode, Operator Profiles, Procedural Effects and Draw tools.
