# souffleur — Product & Functional Specification

> **Scope**: This document is a language-agnostic, architecture-agnostic functional specification of **souffleur**. It defines what the application does, its domain model, user workflows, behavioral semantics, interoperability requirements, and non-functional invariants so that any implementation or rewrite can deliver full product capability without inheriting legacy technical constraints.

---

## 1. Product Purpose & User Personas

**souffleur** is a cross-platform live presentation and production application for churches, conferences, concerts, and live venues. It enables teams to prepare, organize, and present lyrics, scripture, slideshows, media, audio, live graphics, and performer confidence displays in real time.

### User Personas
1. **Service / Content Editor**: Prepares songs, sermon decks, scripture readings, media playlists, templates, overlays, and service schedules ahead of an event.
2. **Live Operator**: Runs the presentation during a live event—triggering slides, switching backgrounds and overlays, managing audio and timers, handling ad-hoc lookups, and monitoring outputs/streams under time pressure.
3. **Performer / Speaker (Stage)**: Views a dedicated stage display showing current/next lyrics, chords, slide notes, countdown timers, clocks, and operator messages.
4. **Remote / Secondary Operator**: Controls presentations, views stage cues, or monitors outputs from phones, tablets, or secondary browsers on the local network.

---

## 2. Core Domain Model

### 2.1 Projects, Folders & Service Planning
- **Folders**: Hierarchical tree structure for organizing projects. Folders support nesting, renaming, and soft-deletion for sync.
- **Projects**: Ordered service playlists containing a sequence of **Project Items**. A project can be:
  - Created from scratch or from a reusable **Project Template**.
  - Archived, section-collapsed, or section-locked (preventing accidental edits to structure during a service).
  - Linked to an external service-planning provider (tracking provider origin, item IDs, and content hashes for incremental re-sync).
  - Equipped with a **Project Timeline** for automated time-based playback.
- **Project Items**: Ordered references within a project, each pointing to one of:
  - A **Show** (with optional layout override and per-occurrence notes)
  - A **Media** asset (image, video, live camera, screen capture, online video, or website) with per-item mute/loop/filter settings
  - An **Audio** track or **Audio Playlist**
  - An **Overlay** or **PDF**
  - A **Section** divider (colored header grouping subsequent items, with optional notes and scheduled duration)
  - Played-state tracking to help operators see progress through a service.

### 2.2 Shows, Slide Groups & Layouts
- **Show**: The primary presentation unit (song, sermon, announcement loop, scripture reading, lesson, or imported deck).
  - **Metadata**: Title, number, artist, author, composer, publisher, copyright, CCLI number, year, musical key, custom tags, custom metadata fields, and timestamps (created, modified, last used).
  - **Flags**: `private` (hidden from general show library), `locked` (read-only), `category`, `origin` (e.g., external provider or importer), and optional `reference` link (calendar, scripture, lessons, presentation provider, or interactive session).
  - **Show Settings**: Active layout ID, default template ID, optional custom trigger action, and embedded/referenced custom fonts (local font files or web fonts).
  - **Show Media Table**: Local registry of media and audio assets referenced by the show's layouts.
- **Slide Groups & Parent/Child Slides**:
  - Slides are grouped into named, color-coded **Groups** (e.g., Intro, Verse 1, Chorus, Bridge, Outro).
  - A **Parent Slide** defines a group and owns an ordered list of **Child Slides**. Global group definitions supply default names, colors, templates, and keyboard shortcuts across all shows.
  - Individual slide groups can be locked to prevent accidental edits.
- **Layouts (Arrangements)**:
  - A Show can have multiple named **Layouts** (e.g., "Standard", "Acoustic", "Short") that reference the Show's slide groups in any order—including repeating groups (e.g., Chorus appearing multiple times) without duplicating slide text.
  - Each layout entry (`SlideData`) can attach per-occurrence overrides to the parent slide and each of its child slides:
    - Disabled/skipped state
    - Next-slide auto-advance timer (`nextTimer`) and end-of-show loop (`end`)
    - Break countdown duration (`breakDuration`)
    - Slide transition and media transition overrides
    - Background media, overlays, procedural effects, audio tracks, and microphone inputs triggered when the slide goes live
    - Layer clear flags (clear background, clear overlays, clear audio, stop timers)
    - Slide actions (arbitrary automation triggers, start another show, receive MIDI, advance after media finishes, keyboard shortcut)
    - Output bindings (restricting a slide to specific outputs)
    - Layout-level **Timeline**.

### 2.3 Slide Content & Items
A **Slide** contains slide notes, optional settings overrides (template, background color/image, resolution), optional dynamic values (e.g., scripture reference/text mappings), an optional **Slide Timeline**, and an ordered stack of **Items**.

Each **Item** has spatial geometry, visual styling (position, size, rotation, typography, colors, borders, shadows, opacity, alignment, line gap, line background), optional **Output/Stage Bindings**, optional timed **Show/Hide Actions**, optional **Conditional Visibility** (boolean logic combining nested AND/OR rules evaluated against live state/variables/outputs), and type-specific content:

1. **Rich Text**:
   - Ordered **Lines**, each containing styled text spans and optional **Chords** (positioned by character offset with chord key, color, size, vertical offset, and live transposition).
   - **Auto-sizing**: Shrink-to-fit, grow-to-fit, or fixed sizing.
   - **Progressive Reveal**: Click-reveal (reveal items step-by-step) and line-reveal (reveal lines one at a time).
   - **Scrolling / Marquee**: Continuous scrolling (`top_bottom`, `bottom_top`, `left_right`, `right_left`) with configurable speed and gap.
   - **Dynamic Value Substitution**: Inline placeholders resolved at render time (time, date, show metadata, slide numbers, scripture references, timers, variables, weather, RSS, Now Playing track info, etc.).
   - **Virtual Line Breaks**: Optional break markers allowing different line-splitting behavior depending on the output style/template.
2. **Lists**: Ordered or icon-bulleted lists with optional timed interval reveal.
3. **Media & Live Inputs**:
   - Static images, videos, or live camera/capture device inputs.
   - Supports fit modes (contain/cover/fill/blur-fill), percentage cropping, horizontal/vertical flip, blend modes, visual filters, mute, loop, volume, playback speed, and in/out trim timestamps (`fromTime` / `toTime`).
4. **Vector Shapes & Custom SVG**: Built-in shapes and custom SVG artwork (including imported presentation shapes).
5. **Timers**: Displays a live **Timer** as formatted text (`time`), a progress bar (`line`), or a radial progress indicator (`circle`, with optional mask), including warning and overflow visual states.
6. **Clocks**: `digital`, `analog`, or `custom`-formatted date/time clocks with optional seconds and day offsets.
7. **Calendar / Dynamic Events**: Displays upcoming scheduled events filtered by date window, day count, and maximum event count.
8. **Variables**: Renders the live value of a global **Variable**.
9. **Web Embeds**: Displays a live web page within a slide item.
10. **QR Codes**: Dynamically generated QR code with customizable text/URL, foreground, and background colors.
11. **Charts & Tables**: Data-driven charts (e.g., bar, pie/donut with configurable hole size) and styled tables with optional headers and per-cell styling.
12. **Weather**: Location-based current/forecast weather (latitude, longitude, altitude, Celsius/Fahrenheit).
13. **Audio Visualizer**: Real-time reactive visual meter/spectrum driven by live audio.
14. **Live Captions**: Real-time speech-to-text caption display.
15. **Slide Progress Tracker**: Visual indicator of current slide position within the active show/layout.
16. **Interactive Buttons**: Clickable items (primarily for Stage/Controller views) with press and release actions.

### 2.4 Layered Output Compositing & Output Styles
An **Output** represents an independent visual destination: a physical display/window (with explicit bounds, screen assignment, always-on-top, taskbar visibility, and bounds locking), a virtual/invisible offscreen output, a transparent (alpha-channel) output for broadcast key/fill, or a network/hardware video feed.

#### Layer Stack (Bottom to Top)
Every audience output composites four independently controllable, clearable, and transitionable layers:
1. **Background / Media Layer**: Video, image, camera, screen/window capture, or web background.
2. **Effects Layer (optional under-slide placement)**: Procedural animated visual effects can be placed either underneath or above the slide layer.
3. **Slide Layer**: The active slide's items (plus optional style-driven metadata/message rendering).
4. **Overlays Layer**: One or more simultaneous persistent graphics (lower thirds, logos, countdown bugs, announcements) that remain active across slide transitions until cleared, expired by display duration, or unlocked.

#### Transitions & Animations
- Independent transition definitions (`type`, `duration`, `easing`, `delay`, `fadeInOffset`, direction/custom parameters) for enter (`in`), exit (`out`), and slide-to-slide (`between`) per layer (background, slide, text, overlays).
- Keyframed property animations supporting chained `change`, `set`, and `wait` steps with optional repeat and easing.

#### Output Styles (Content / Presentation Decoupling)
Each output can bind to an **Output Style** that transforms how the same underlying slide renders on that specific destination—enabling one operator click to simultaneously drive a full-screen auditorium display, a lower-third livestream overlay, and a cropped LED wall:
- **Enabled Layers**: Select which layers (`background`, `slide`, `overlays`) are active on this output.
- **Aspect Ratio, Resolution & Cropping**: Forced resolution, aspect ratio alignment (`start` / `center` / `end`), font-size scaling ratio, and edge cropping (`top`, `right`, `bottom`, `left`).
- **Multi-Projector Edge Blending**: Configurable left/right blend feathering, rotation, opacity, centering, and offset.
- **Background & Media Fit**: Fallback background color/image, optional clear-background-on-text, media fit/position, blur-fill amount/opacity, and output-level media volume.
- **Line Slicing & Fading**: Limit maximum visible lines per slide (automatically paginating or showing remaining lines faded at configurable opacity) and optionally honor/skip virtual breaks.
- **Template Overrides**: Override the default slide template and specify distinct templates for 1-, 2-, 3-, or 4-translation scripture displays.
- **Metadata Display**: Automatically render show metadata (e.g., song title, author, CCLI copyright) on the first slide, last slide, or all slides, with option to suppress on empty slides.

#### Output Synchronization & Locking
- **Synced Outputs**: One output can mirror another output's live state.
- **Output Lock / Live Prepare**: Operators can freeze/lock live outputs while navigating or editing shows, then unlock or push changes cleanly.

### 2.5 Templates, Overlays, Effects & Themes
- **Templates**: Reusable collections of styled slide items and slide settings. Applying a template updates slide styling while preserving text content; template-generated decorative items are tagged so re-applying another template replaces them cleanly without duplicating them.
- **Overlays**: Reusable slide-like canvases containing any slide items, with optional display duration, output bindings, and lock state (locked overlays survive "Clear Overlays" unless explicitly unlocked).
- **Procedural Effects**: Real-time animated generative visuals (geometric shapes, waves, bubbles, stars, galaxy, rain, snow, sun, lens flare, spotlight, aurora, bloom, fog, city skyline, rays, fireworks, confetti, candle, color cycle, grass, mountains, lightning, rainbow, mesh gradient, custom assets) configurable by parameters, opacity, display duration, output bindings, and z-order (above or below slides).
- **UI Themes**: Customizable operator interface themes specifying font family, base font size, border radius, and semantic color tokens (primary surfaces, accents, text, interactive states, connection status).

### 2.6 Stage Displays
A **Stage Layout** defines a dedicated view for performers, worship leaders, or speakers—rendered either on a physical stage monitor output or over the network via the Stage companion web app.
- **Settings**: Assigned audience output to follow, resolution, auto-stretch, background color, optional item labels (with option to show labels on empty slides), and optional access password.
- **Stage Items**:
  - Current slide text/media and offset slide previews (e.g., `+1` next slide, `+2`, etc.) with configurable max line count, item index filtering, item inversion (e.g., scripture reference vs. body), keep-original-style toggle, and inline chord rendering.
  - Slide notes, slide progress tracker, timers, clocks, variables, media/camera feeds.
  - Live mirror of a selected audience output.
  - **Stage Chat / Messages**: Real-time operator-to-stage text announcements with optional visual attention flash (configurable color and flash count).
  - **Interactive Buttons**: Triggerable directly from touch/browser stage displays.
  - **Conditional Visibility**: Show/hide stage items dynamically based on live state.

### 2.7 Audio Engine & Routing
- **Playback & Playlists**: Play local audio files and **Playlists** (sequential or shuffle, loop, auto-next, configurable crossfade duration, per-playlist volume) alongside video audio and external streams.
- **Audio Routing Matrix**: Configurable node graph connecting:
  - **Inputs**: Media/audio library playback, microphones/capture devices, metronome, output window video audio, optional desktop audio.
  - **Channels**: Named mixing buses with per-channel volume, mute, delay (ms), fade duration, dB metering, output linking, and **sidechain** routing.
  - **Outputs**: Physical speakers/audio interfaces, network streams, Icecast broadcast servers.
  - Supports multichannel device routing.
- **Real-Time DSP Effects Chain**: Per-channel audio effects with savable presets:
  - Equalizer (EQ), Compressor (with optional sidechain trigger), Limiter, Noise Gate, De-Esser, Delay, Reverb, Filter, and Stereo Shaper.
- **Metronome**: Built-in click track with configurable BPM tempo, beats per bar, accent volume, and secondary beat volume.
- **Channel Recording**: Record individual routed audio channels to disk.
- **Now Playing & Icecast**: Export current playing track metadata and cover artwork (for external apps/overlays) and stream mixed audio to Icecast servers.

### 2.8 Scripture & Bible Database Management
- **Structured Bible Data Model**: Each Bible database stores translation metadata (`name`, optional custom display name, copyright, attribution string/requirement flag, favorite flag) and a normalized hierarchy of **Books** (book number, canonical name, optional custom name override, abbreviation) → **Chapters** → **Verses** (verse number/label and text).
- **Database Lifecycle Management**:
  - **Import & Storage**: Import local Bible databases from standard formats (OSIS, Zefania, Beblia, OpenSong, JSON Bible) into the portable user data store.
  - **API-Backed Translations**: Connect to external Bible APIs with on-demand fetching, local caching, and mandatory copyright/attribution compliance.
  - **Administration**: Rename translations (custom display names), normalize or override malformed book names, mark favorites, reorder translations, and delete local databases.
- **Multi-Version Collections**: Group multiple Bible databases (e.g., NIV + ESV, or bilingual English + Spanish) into a reusable **Scripture Collection** with a configurable preview translation and per-version verse offsets (to align versification differences), displaying parallel translations simultaneously on slides.
- **Search, Lookup & Presentation**:
  - Fast navigation by book, chapter, and single/multi-verse selection (both list and grid modes), natural reference parsing (e.g., `"John 3:16-18"`), and full-text keyword search across a Bible database.
  - Configurable slide generation rules (verses per slide, verse numbering, reference & version formatting, attribution display, and scripture-specific templates scaled by number of active translations).
  - Present passages directly to live outputs on the fly or save them as a reusable **Show** in the active Project.

### 2.9 Calendar & Scheduled Events
- **Event Types**: `event` (informational), `action` (triggers an automation action at scheduled time), `show` (starts a presentation), and `timer` (drives an event countdown timer).
- **Recurrence**: Daily, weekly (specific weekdays), monthly, or yearly recurrence ending by date, after N occurrences, or never.
- **External Sync**: Import and periodically synchronize external `.ics` (iCalendar) feeds.

### 2.10 Automation: Timers, Variables, Actions, Timelines & Emitters
- **Timers**:
  - Types: `counter` (count down or up between start/end or dynamic values), `clock` (count down to a wall-clock time), `event` (count down to a Calendar event), and `pco_live` (synced to Planning Center Live service timing).
  - Visual states: Optional warning threshold (offset, color, flash) and overflow mode (continue counting past zero with overflow color/flash).
- **Variables**: Named global state values (text, numbers, counters, toggles) that can be mutated by actions and displayed in slides/stage items or tested in conditions.
- **Actions & Triggers**:
  - Reusable named sequences of operations (change slide/show/layout, clear layers, toggle overlays/effects, play/stop audio, control timers, update variables, switch output styles, send outbound emitter messages, control OBS/presentations, run custom scripts/webhooks).
  - **Activation Sources**: Manual button/shortcut, startup, slide/show change, category presentation, calendar event, timer completion, MIDI message, HID device input, OSC message, WebSocket/REST API call.
- **Timelines**:
  - Attached to a Slide, Show Layout, or Project.
  - Sequences timestamped actions (`slide`, `show`, `audio`, `action`, and `style` property keyframes with cubic-bezier easing) with optional looping and playback speed control.
  - Supports external synchronization via **LTC** (Linear Timecode over audio) and **MTC** (MIDI Timecode).
- **Emitters**: Outbound signal definitions (MIDI, OSC, HTTP/REST, WebSocket) invoked by actions to drive lighting consoles, audio mixers, cameras, or streaming software.

### 2.11 Profiles & Access Control
- **Profiles**: Switchable operator profiles (including an admin profile) that define which top-level views, drawer tabs, settings tabs, shows/categories, and actions are accessible, enabling safe volunteer handoff.

---

## 3. Core User Interface & Workflows

### 3.1 Top-Level Workspaces
1. **Show (Live Control)**: Project tree/list, active show slide grid/list with group colors and layout switcher, live multi-output preview, layer clear controls, and media/audio playback controls.
2. **Edit**: Visual WYSIWYG canvas editor for slides, templates, overlays, media, and effects—with snaplines, alignment/arrangement tools, item properties, styling panels, and three editing modes:
   - **Default (Visual Canvas)**
   - **Chords** (inline chord placement and transposition)
   - **Text Edit** (bulk plain-text editing of slide groups and lyrics)
3. **Reflow**: Rapid structured text editor for splitting, merging, and re-grouping lyrics/slides across a show.
4. **Draw (Live Annotations)**: Real-time interactive tools rendered over active outputs:
   - `focus` (spotlight/dimmed surround)
   - `pointer` (laser dot)
   - `zoom` (magnifier lens)
   - `particles` (interactive particle trail)
   - `fill` (solid/color fill)
   - `paint` (freehand drawing with per-slide stroke persistence)
5. **Stage**: Visual editor for designing and managing Stage Layouts and monitoring connected stage displays.
6. **Calendar**: Month/day calendar view for scheduling events, recurring automation actions, and ICS feeds.
7. **Settings**: Organized into General, Files/Data, Display/Outputs, Audio, Styles, Connections/Servers, Profiles, Themes, AI, and Other/Hardware.

### 3.2 Persistent Asset Drawer
A collapsible bottom/side drawer providing tabbed access to all reusable assets and live tools:
- **Shows** (categorized, tagged, searchable library)
- **Media** (local folders, online video/web players, live cameras, screen/window captures, video markers)
- **Overlays** & **Effects**
- **Audio** (folders, playlists, streams, microphones, effects, routing)
- **Scripture** (Bibles and multi-version collections)
- **Calendar** (upcoming events)
- **Timers**
- **Templates**
- **Functions** (Actions, Variables, Triggers, Emitters)

### 3.3 Operator Ergonomics & Productivity
- **Quick Search**: Global command/search palette to instantly jump to or trigger shows, scripture passages, media, actions, and settings.
- **Focus Mode**: Streamlined single-column live operation mode for small screens or simplified service execution.
- **Context Menus & Drag-and-Drop**: Drag media, audio, overlays, actions, or templates directly onto slides, layout entries, or projects; rich context menus for bulk slide/item operations.
- **Keyboard Shortcuts & IME Safety**: Comprehensive customizable keyboard navigation for live slide stepping, group jumping (via group shortcuts), and layer clearing—safely ignoring shortcuts while typing in inputs or composing IME text.
- **Onboarding & In-App Guide**: First-run setup (language, data folder) and optional guided walkthrough.
- **Undo / Redo**: Consistent multi-step undo/redo across all user edits to shows, slides, items, projects, templates, overlays, and stage layouts.

---

## 4. Networked Companion Apps & External Control

### 4.1 Local-Network Companion Web Apps
Built-in local HTTP + real-time bidirectional servers (with mDNS/Bonjour discovery, configurable ports, connection limits, and optional password protection):
- **Remote**: Browse projects and shows, step slides, search and present scripture, control outputs and media playback, view live preview.
- **Stage**: Render assigned Stage Layouts with real-time slide, timer, clock, variable, output mirror, and chat updates (including optional text-to-speech readout).
- **Controller**: Simplified touch/button surface for triggering actions and basic show controls.
- **Output Stream**: Low-latency live mirror of an audience output in any browser.

### 4.2 Broadcast, Video & Hardware Integrations
- **Physical Displays**: Multi-monitor full-screen or borderless windowed outputs with DPI-aware positioning, monitor identification overlays, and always-on-top control.
- **Network Video**:
  - **NDI**: Send outputs (with alpha/audio) and receive NDI sources as live media inputs.
  - **OMT (Open Media Transport)**: Send outputs and receive OMT video/audio streams.
  - **WebRTC**: Low-latency peer streaming of outputs.
- **Hardware Video**:
  - **Blackmagic DeckLink**: SDI/HDMI output (including key/fill alpha) and capture input.
- **Live Streaming & Recording**:
  - **RTMP**: Simultaneous multi-destination streaming with hardware/software encoder detection, CBR/VBR bitrate control, FPS selection, automatic reconnection, and persistent per-destination health/restart telemetry.
  - **Local Recording**: Record live outputs directly to local video files.
- **External Control & APIs**:
  - **MIDI** (in/out), **HID** (USB controllers/foot pedals), **OSC** (in/out), **WebSocket**, and **REST API** for bidirectional control and status queries (e.g., Stream Deck / Companion integration).
  - **OBS Studio** integration and native external presentation control (PowerPoint, Keynote, LibreOffice Impress).
  - **Spotify / Now Playing** integration for music metadata.

### 4.3 Agentic Coworking & MCP Control Surface
- **Command-First Control Surface**: The application is architected around a typed, serializable `Command` / `Query` / `Event` control-surface API (with machine-readable schema metadata) decoupled from the operator UI.
- **MCP-Ready Workflows**: All core capabilities—live show and layer control, show/project/slide authoring, scripture lookup and projection, stage messaging, output lock, and state inspection—are accessible through this surface so Model Context Protocol (MCP) servers and agentic coworking assistants can collaborate with human operators safely and deterministically without UI scraping or duplicated logic.

---

## 5. Interoperability, Sync & AI Capabilities

### 5.1 Content Importers & Exporters
- **Presentation & Song Importers**: ProPresenter (protobuf & legacy XML), PowerPoint (`.pptx` native slide/shape conversion & PDF conversion), PDF (page-to-image / slide import), EasyWorship, OpenLP, OpenSong, ChordPro, SongBeamer, VideoPsalm, MediaShout, Quelea, EasySlides, SoftProjector, VerseVIEW, Word documents, CSV, plain text (with automatic section/group detection), and JSON.
- **Bible Importers**: OSIS, Zefania, Beblia, OpenSong, and JSON Bible formats.
- **Exporters**: Export shows/projects to portable souffleur bundles (optionally bundling referenced media), PDF, plain text, ChordPro, and images.

### 5.2 External Content Providers & Cloud Sync
- **Content Providers**: Pluggable OAuth/API connectors for importing service plans, songs, media, and live timers from external ecosystems (e.g., Planning Center Online, ChurchApps / souffleur Cloud, Canva presentations, AmazingLife / Lessons.church, OnStage), with change detection and non-destructive re-sync.
- **Cloud Sync & Backups**:
  - Sync portable user data across devices via cloud providers (e.g., S3-compatible object storage, ChurchApps sync) using a sync ledger and conflict-aware merge strategy.
  - Automatic and manual local backups (with restore and backup pruning) plus media bundling/missing-media relocation.

### 5.3 AI-Assisted Features (Optional & Pluggable)
- **Speech-to-Text (STT)**: Real-time transcription via local offline models or cloud providers, feeding live captions and spoken-reference detection.
- **Automatic Scripture Detection**: Parses spoken transcripts (handling spoken numbers, book names, and common mishearings) to suggest or auto-cue matching Bible verses in real time.
- **LLM Assistant**: Pluggable local (e.g., Ollama) and cloud LLM providers supporting operator chat and structured tool/action execution.

---

## 6. Non-Functional Requirements & System Invariants

1. **Live-Show Reliability**: Active audience and stage outputs must never crash, stutter, or drop frames due to background operations (file imports, thumbnail generation, cloud sync, network hiccups, or disconnected hardware). All optional hardware and network integrations must fail gracefully and recover automatically.
2. **Offline-First Operation**: Every core presentation, editing, audio, scripture, and local-network companion workflow must function with zero internet connectivity.
3. **Portable vs. Machine-Local Data Separation**:
   - *Portable data* (shows, projects, templates, overlays, stage layouts, themes, calendar events, synced settings) must be stored independently from *machine-local state* (window positions, local display bounds, hardware device IDs, caches, thumbnails, error logs, credentials) to enable effortless backup, migration, and multi-device sync.
   - All persistence must be atomic (preventing corruption on sudden power loss) with automatic corruption recovery and backup support.
4. **Synchronized, Low-Latency Rendering**:
   - Multi-output rendering, video playback, and layer transitions must remain frame-accurate and smoothly synchronized across physical displays and broadcast feeds (including concurrent 4K outputs).
   - Transition timing must use a consistent monotonic clock across all windows/outputs.
5. **Content / Presentation Separation**: Raw content (lyrics, scripture text, chords, metadata) must remain decoupled from visual presentation (templates, output styles, stage layouts) so a single edit updates every output format consistently.
6. **Internationalization & RTL**:
   - All user-facing strings must be externalized into locale dictionaries with automatic fallback to a default language.
   - The operator UI must support both LTR and RTL reading directions using logical layout properties.
7. **Cross-Platform Parity**: Full support for Windows, macOS, and Linux, isolating OS-specific windowing, media codecs, audio devices, GPU selection, and hardware capture drivers behind clean platform abstractions.
8. **Hardware Acceleration & Diagnostics**: Support selectable GPU/hardware acceleration with startup-consistent compositor configuration, automatic GPU health diagnostics, and graceful software fallback when hardware acceleration is disabled or unavailable.
9. **Testability**: Core domain logic (layout resolution, scripture reference parsing, chord transposition, importers/exporters, condition evaluation, timeline/timecode math, sync ledger/merge) must be cleanly isolated from UI and platform shells to allow fast, deterministic automated verification.
10. **Agentic Coworking & Surface Controllability**: All state mutations, live controls, and state queries must be exposed through a clear, typed, serializable control-surface API decoupled from the operator UI so human operators and MCP-based agentic workflows operate on the exact same invariant-checked surface.
