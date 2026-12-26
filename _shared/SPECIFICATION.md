# souffleur — Product and Functional Specification

> **Scope**: This document is a language-agnostic, architecture-agnostic functional specification for **souffleur**. It defines what the application does, its domain model, user workflows, behavioral semantics, interoperability requirements and non-functional invariants so any implementation can deliver full product capability without inheriting legacy constraints.

---

## 1. Product Purpose and User Personas

**souffleur** is a live presentation and production application for churches, conferences, concerts and live venues. It targets Windows first, with Linux planned. macOS is not supported. Teams use souffleur to prepare, organize and present lyrics, scripture, slideshows, media, audio, live graphics and performer confidence displays in real time.

### User Personas
1. **Service / Content Editor**: Prepares songs, sermon decks, scripture readings, media playlists, templates, overlays and service schedules ahead of an event.
2. **Live Operator**: Runs the presentation during a live event — triggering slides, switching backgrounds and overlays, managing audio and timers, handling ad-hoc lookups and monitoring outputs and streams under time pressure.
3. **Performer / Speaker (Stage)**: Views a dedicated stage display showing current and next lyrics, chords, slide notes, countdown timers, clocks and operator messages.
4. **Remote / Secondary Operator**: Controls presentations, views stage cues or monitors outputs from phones, tablets or secondary browsers on the local network.

---

## 2. Core Domain Model

### 2.1 Projects, Folders and Service Planning
- **Folders**: Hierarchical tree structure for organizing projects. Folders support nesting, renaming and soft deletion for sync.
- **Projects**: Ordered service playlists containing a sequence of **Project Items**. A project can be:
  - Created from scratch or from a reusable **Project Template**.
  - Archived, section-collapsed or section-locked to prevent accidental structure edits during a service.
  - Linked to an external service-planning provider, tracking provider origin, item IDs and content hashes for incremental re-sync.
  - Equipped with a **Project Timeline** for automated time-based playback.
- **Project Items**: Ordered references inside a project. Each item points to one of the following:
  - A **Show** (with an optional layout override and per-occurrence notes)
  - A **Media** asset (image, video, live camera, screen capture, online video or website) with per-item mute, loop and filter settings
  - An **Audio** track or **Audio Playlist**
  - An **Overlay** or standalone **PDF**
  - A **Section** divider (colored header grouping subsequent items, with optional notes and scheduled duration)
  - Played-state tracking so operators can see progress through a service.

### 2.2 Shows, Slide Groups and Layouts
- **Show**: The primary presentation unit (song, sermon, announcement loop, scripture reading, lesson or imported deck).
  - **Metadata**: Title, number, artist, author, composer, publisher, copyright, CCLI number, year, musical key, custom tags, custom metadata fields and timestamps (created, modified and last used).
  - **Flags**: `private` (hidden from the general show library), `locked` (read-only), `category`, `origin` (for example, an external provider or importer) and an optional `reference` link (calendar, scripture, lessons, presentation provider or interactive session).
  - **Show Settings**: Active layout ID, default template ID, optional custom trigger action and embedded or referenced custom fonts (local font files or web fonts).
  - **Show Media Table**: Local registry of media and audio assets referenced by the show's layouts.
- **Slide Groups and Parent/Child Slides**:
  - Group slides into named, color-coded **Groups** (for example, Intro, Verse 1, Chorus, Bridge and Outro).
  - A **Parent Slide** defines a group and owns an ordered list of **Child Slides**. Global group definitions supply default names, colors, templates and keyboard shortcuts across all shows.
  - Lock individual slide groups to prevent accidental edits.
- **Layouts (Arrangements)**:
  - A Show can have multiple named **Layouts** (for example, "Standard", "Acoustic" and "Short") that reference the Show's slide groups in any order — including repeating groups such as a Chorus — without duplicating slide text.
  - Each layout entry (`SlideData`) can attach per-occurrence overrides to the parent slide and each child slide:
    - Disabled or skipped state
    - Next-slide auto-advance timer (`nextTimer`) and end-of-show loop (`end`)
    - Break countdown duration (`breakDuration`)
    - Slide transition and media transition overrides
    - Background media, overlays, procedural effects, audio tracks and microphone inputs triggered when the slide goes live
    - Layer clear flags (clear background, clear overlays, clear audio and stop timers)
    - Slide actions (automation triggers, start another show, receive MIDI, advance after media finishes and keyboard shortcuts)
    - Output bindings that restrict a slide to specific outputs
    - Layout-level **Timeline**.

### 2.3 Slide Content and Items
A **Slide** contains slide notes, optional settings overrides (template, background color or image, and resolution), optional dynamic values (for example, scripture reference and text mappings), an optional **Slide Timeline** and an ordered stack of **Items**.

Each **Item** has spatial geometry, visual styling (position, size, rotation, typography, colors, borders, shadows, opacity, alignment, line gap and line background), optional **Output/Stage Bindings**, optional timed **Show/Hide Actions**, optional **Conditional Visibility** (boolean logic combining nested AND/OR rules evaluated against live state, variables and outputs) and type-specific content:

1. **Rich Text**:
   - Ordered **Lines**, each containing styled text spans and optional **Chords** (positioned by character offset with chord key, color, size, vertical offset and live transposition).
   - **Auto-sizing**: Shrink-to-fit, grow-to-fit or fixed sizing.
   - **Progressive Reveal**: Click-reveal (reveal items step by step) and line-reveal (reveal lines one at a time).
   - **Scrolling / Marquee**: Continuous scrolling (`top_bottom`, `bottom_top`, `left_right`, `right_left`) with configurable speed and gap.
   - **Dynamic Value Substitution**: Inline placeholders resolved at render time (time, date, show metadata, slide numbers, scripture references, timers, variables, weather, RSS and Now Playing track info).
   - **Virtual Line Breaks**: Optional break markers that change line splitting based on the output style or template.
2. **Lists**: Ordered or icon-bulleted lists with optional timed interval reveal.
3. **Media and Live Inputs**:
   - Static images, videos or live camera and capture device inputs.
   - Supports fit modes (contain, cover, fill and blur-fill), percentage cropping, horizontal and vertical flip, blend modes, visual filters, mute, loop, volume, playback speed and in/out trim timestamps (`fromTime` and `toTime`).
4. **Vector Shapes and Custom SVG**: Built-in shapes and custom SVG artwork, including imported presentation shapes.
5. **Timers**: Displays a live **Timer** as formatted text (`time`), a progress bar (`line`) or a radial progress indicator (`circle`, with optional mask), including warning and overflow visual states.
6. **Clocks**: `digital`, `analog` or `custom`-formatted date and time clocks with optional seconds and day offsets.
7. **Calendar / Dynamic Events**: Displays upcoming scheduled events filtered by date window, day count and maximum event count.
8. **Variables**: Renders the live value of a global **Variable**.
9. **Web Embeds**: Displays a live web page inside a slide item.
10. **QR Codes**: Dynamically generated QR code with customizable text or URL, foreground color and background color.
11. **Charts and Tables**: Data-driven charts (for example, bar, pie or donut with configurable hole size) and styled tables with optional headers and per-cell styling.
12. **Weather**: Location-based current and forecast weather (latitude, longitude, altitude and Celsius or Fahrenheit).
13. **Audio Visualizer**: Real-time reactive visual meter or spectrum driven by live audio.
14. **Live Captions**: Real-time caption display fed by external caption sources or the control-surface API.
15. **Slide Progress Tracker**: Visual indicator of current slide position inside the active show and layout.
16. **Interactive Buttons**: Clickable items (primarily for Stage and Controller views) with press and release actions.

### 2.4 Layered Output Compositing and Output Styles
An **Output** represents an independent visual destination: a physical display or window (with explicit bounds, screen assignment, always-on-top, taskbar visibility and bounds locking), a virtual offscreen output, a transparent (alpha-channel) output for broadcast key/fill or a network/hardware video feed.

#### Layer Stack (Bottom to Top)
Every audience output composites four independently controllable, clearable and transitionable layers:
1. **Background / Media Layer**: Video, image, camera, screen/window capture or web background.
2. **Effects Layer (optional under-slide placement)**: Procedural animated visual effects placed either below or above the slide layer.
3. **Slide Layer**: Active slide items plus optional style-driven metadata and message rendering.
4. **Overlays Layer**: One or more simultaneous persistent graphics (lower thirds, logos, countdown bugs and announcements) that remain active across slide transitions until cleared, expired by display duration or unlocked.

#### Transitions and Animations
- Independent transition definitions (`type`, `duration`, `easing`, `delay`, `fadeInOffset` and direction or custom parameters) for enter (`in`), exit (`out`) and slide-to-slide (`between`) per layer (background, slide, text and overlays).
- Keyframed property animations supporting chained `change`, `set` and `wait` steps with optional repeat and easing.

#### Output Styles (Content and Presentation Decoupling)
Each output binds to an **Output Style** that transforms how the same underlying slide renders on that destination. One operator click can simultaneously drive a full-screen auditorium display, a lower-third livestream overlay and a cropped LED wall:
- **Enabled Layers**: Select which layers (`background`, `slide`, `overlays`) are active on the output.
- **Aspect Ratio, Resolution and Cropping**: Forced resolution, aspect ratio alignment (`start`, `center` or `end`), font-size scaling ratio and edge cropping (`top`, `right`, `bottom`, `left`).
- **Multi-Projector Edge Blending**: Configurable left and right blend feathering, rotation, opacity, centering and offset.
- **Background and Media Fit**: Fallback background color or image, optional clear-background-on-text, media fit and position, blur-fill amount and opacity, and output-level media volume.
- **Line Slicing and Fading**: Limit maximum visible lines per slide (automatically paginating or showing remaining lines faded at configurable opacity) and optionally honor or skip virtual breaks.
- **Template Overrides**: Override the default slide template and specify distinct templates for one-, two-, three- or four-translation scripture displays.
- **Metadata Display**: Automatically render show metadata (song title, author and CCLI copyright) on the first slide, last slide or all slides, with an option to suppress on empty slides.

#### Output Synchronization and Locking
- **Synced Outputs**: One output can mirror another output's live state.
- **Output Lock / Live Prepare**: Operators can freeze live outputs while navigating or editing shows, then unlock and push changes cleanly.

### 2.5 Templates, Overlays, Effects and Themes
- **Templates**: Reusable collections of styled slide items and slide settings. Applying a template updates slide styling while preserving text content. Tag template-generated decorative items so re-applying another template replaces them cleanly without duplicating them.
- **Overlays**: Reusable slide-like canvases containing any slide items, with optional display duration, output bindings and lock state. Locked overlays survive "Clear Overlays" unless explicitly unlocked.
- **Procedural Effects**: Real-time animated generative visuals (geometric shapes, waves, bubbles, stars, galaxy, rain, snow, sun, lens flare, spotlight, aurora, bloom, fog, city skyline, rays, fireworks, confetti, candle, color cycle, grass, mountains, lightning, rainbow, mesh gradient and custom assets) configurable by parameters, opacity, display duration, output bindings and z-order (above or below slides).
- **UI Themes**: Customizable operator interface themes specifying font family, base font size, border radius and semantic color tokens (primary surfaces, accents, text, interactive states and connection status).

### 2.6 Stage Displays
A **Stage Layout** defines a dedicated view for performers, worship leaders or speakers — rendered either on a physical stage monitor output or over the local network via the Stage companion web app.
- **Settings**: Assigned audience output to follow, resolution, auto-stretch, background color, optional item labels (with an option to show labels on empty slides) and optional access password.
- **Stage Items**:
  - Current slide text and media, plus offset slide previews (for example, `+1` next slide and `+2`) with configurable max line count, item index filtering, item inversion (for example, scripture reference vs. body), keep-original-style toggle and inline chord rendering.
  - Slide notes, slide progress tracker, timers, clocks, variables and media or camera feeds.
  - Live mirror of a selected audience output.
  - **Stage Chat / Messages**: Real-time operator-to-stage text announcements with optional visual attention flash (configurable color and flash count).
  - **Interactive Buttons**: Triggerable directly from touch or browser stage displays.
  - **Conditional Visibility**: Show or hide stage items dynamically based on live state.

### 2.7 Audio Engine and Routing
- **Playback and Playlists**: Play local audio files and **Playlists** (sequential or shuffle, loop, auto-next, configurable crossfade duration and per-playlist volume) alongside video audio and external streams.
- **Audio Routing Matrix**: Configurable node graph connecting:
  - **Inputs**: Media and audio library playback, microphones and capture devices, metronome, output window video audio and optional desktop audio.
  - **Channels**: Named mixing buses with per-channel volume, mute, delay (ms), fade duration, dB metering, output linking and **sidechain** routing.
  - **Outputs**: Physical speakers and audio interfaces, network streams and Icecast broadcast servers.
  - Supports multichannel device routing.
- **Real-Time DSP Effects Chain**: Per-channel audio effects with savable presets:
  - Equalizer (EQ), Compressor (with optional sidechain trigger), Limiter, Noise Gate, De-Esser, Delay, Reverb, Filter and Stereo Shaper.
- **Metronome**: Built-in click track with configurable BPM tempo, beats per bar, accent volume and secondary beat volume.
- **Channel Recording**: Record individual routed audio channels to disk.
- **Now Playing and Icecast**: Export current playing track metadata and cover artwork (for external apps and overlays) and stream mixed audio to Icecast servers.

### 2.8 Scripture and Bible Database Management
- **Structured Bible Data Model**: Each Bible database stores translation metadata (`name`, optional custom display name, copyright, attribution string and requirement flag, and favorite flag) and a normalized hierarchy of **Books** (book number, canonical name, optional custom name override and abbreviation) -> **Chapters** -> **Verses** (verse number or label and text).
- **Database Lifecycle Management**:
  - **Import and Storage**: Import local Bible databases from standard formats (OSIS, Zefania, Beblia, OpenSong and JSON Bible) into the portable user data store.
  - **API-Backed Translations**: Connect to external Bible APIs with on-demand fetching, local caching and mandatory copyright/attribution compliance.
  - **Administration**: Rename translations with custom display names, normalize or override malformed book names, mark favorites, reorder translations and delete local databases.
- **Multi-Version Collections**: Group multiple Bible databases (for example, NIV and ESV, or bilingual English and Spanish) into a reusable **Scripture Collection** with a configurable preview translation and per-version verse offsets to align versification differences, displaying parallel translations simultaneously on slides.
- **Search, Lookup and Presentation**:
  - Navigate quickly by book, chapter and single- or multi-verse selection (list and grid modes), natural reference parsing (for example, `"John 3:16-18"`) and full-text keyword search across a Bible database.
  - Configure slide generation rules (verses per slide, verse numbering, reference and version formatting, attribution display and scripture templates scaled by number of active translations).
  - Present passages directly to live outputs on the fly or save them as a reusable **Show** in the active Project.

### 2.9 Calendar and Scheduled Events
- **Event Types**: `event` (informational), `action` (triggers an automation action at a scheduled time), `show` (starts a presentation) and `timer` (drives an event countdown timer).
- **Recurrence**: Daily, weekly (specific weekdays), monthly or yearly recurrence ending by date, after N occurrences or never.
- **External Sync**: Import and periodically synchronize external `.ics` (iCalendar) feeds.

### 2.10 Automation: Timers, Variables, Actions, Timelines and Emitters
- **Timers**:
  - Types: `counter` (count down or up between start and end or dynamic values), `clock` (count down to a wall-clock time), `event` (count down to a Calendar event) and `pco_live` (synced to Planning Center Live service timing).
  - Visual states: Optional warning threshold (offset, color and flash) and overflow mode (continue counting past zero with overflow color and flash).
- **Variables**: Named global state values (text, numbers, counters and toggles) mutated by actions and displayed in slides or stage items or tested in conditions.
- **Actions and Triggers**:
  - Reusable named sequences of operations: change slide, show or layout; clear layers; toggle overlays or effects; play or stop audio; control timers; update variables; switch output styles; send outbound emitter messages; control OBS or external presentations; and run custom scripts or webhooks.
  - **Activation Sources**: Manual button or shortcut, startup, slide or show change, category presentation, calendar event, timer completion, MIDI message, HID device input, OSC message and WebSocket or REST API call.
- **Timelines**:
  - Attached to a Slide, Show Layout or Project.
  - Sequences timestamped actions (`slide`, `show`, `audio`, `action` and `style` property keyframes with cubic-bezier easing) with optional looping and playback speed control.
  - Supports external synchronization via **LTC** (Linear Timecode over audio) and **MTC** (MIDI Timecode).
- **Emitters**: Outbound signal definitions (MIDI, OSC, HTTP/REST and WebSocket) invoked by actions to drive lighting consoles, audio mixers, cameras or streaming software.

### 2.11 Profiles and Access Control
- **Profiles**: Switchable operator profiles (including an admin profile) that control which top-level views, drawer tabs, settings tabs, shows, categories and actions are accessible, enabling safe volunteer handoff.

---

## 3. Core User Interface and Workflows

### 3.1 Top-Level Workspaces
1. **Show (Live Control)**: Project tree/list, active show slide grid/list with group colors and layout switcher, live multi-output preview, layer clear controls and media/audio playback controls.
2. **Edit**: Visual WYSIWYG canvas editor for slides, templates, overlays, media and effects — with snaplines, alignment and arrangement tools, item properties, styling panels and three editing modes:
   - **Default (Visual Canvas)**
   - **Chords** (inline chord placement and transposition)
   - **Text Edit** (bulk plain-text editing of slide groups and lyrics)
3. **Reflow**: Rapid structured text editor for splitting, merging and regrouping lyrics and slides across a show.
4. **Draw (Live Annotations)**: Real-time interactive tools rendered over active outputs:
   - `focus` (spotlight with dimmed surround)
   - `pointer` (laser dot)
   - `zoom` (magnifier lens)
   - `particles` (interactive particle trail)
   - `fill` (solid or color fill)
   - `paint` (freehand drawing with per-slide stroke persistence)
5. **Stage**: Visual editor for designing and managing Stage Layouts and monitoring connected stage displays.
6. **Calendar**: Month and day calendar view for scheduling events, recurring automation actions and ICS feeds.
7. **Settings**: Organized into General, Files/Data, Display/Outputs, Audio, Styles, Connections/Servers, Profiles, Themes and Other/Hardware.

### 3.2 Persistent Asset Drawer
A collapsible bottom or side drawer providing tabbed access to reusable assets and live tools:
- **Shows** (categorized, tagged, searchable library)
- **Media** (local folders, online video and web players, live cameras, screen/window captures and video markers)
- **Overlays** and **Effects**
- **Audio** (folders, playlists, streams, microphones, effects and routing)
- **Scripture** (Bibles and multi-version collections)
- **Calendar** (upcoming events)
- **Timers**
- **Templates**
- **Functions** (Actions, Variables, Triggers and Emitters)

### 3.3 Operator Ergonomics and Productivity
- **Quick Search**: Global command and search palette to jump to or trigger shows, scripture passages, media, actions and settings immediately.
- **Focus Mode**: Streamlined single-column live operation mode for small screens or simplified service execution.
- **Context Menus and Drag-and-Drop**: Drag media, audio, overlays, actions or templates directly onto slides, layout entries or projects; provide context menus for bulk slide and item operations.
- **Keyboard Shortcuts and IME Safety**: Customizable keyboard navigation for live slide stepping, group jumping (via group shortcuts) and layer clearing — safely ignored while typing in text inputs or composing IME text.
- **Onboarding and In-App Guide**: First-run setup (language and data folder) and optional guided walkthrough.
- **Undo / Redo**: Consistent multi-step undo/redo across all edits to shows, slides, items, projects, templates, overlays and stage layouts.

---

## 4. Networked Companion Apps and External Control

### 4.1 Local-Network Companion Web Apps
Built-in local HTTP and real-time bidirectional servers with mDNS/Bonjour discovery, configurable ports, connection limits and optional password protection:
- **Remote**: Browse projects and shows, step slides, search and present scripture, control outputs and media playback, and view live preview.
- **Stage**: Render assigned Stage Layouts with real-time slide, timer, clock, variable, output mirror and chat updates (including optional text-to-speech readout).
- **Controller**: Simplified touch and button surface for triggering actions and basic show controls.
- **Output Stream**: Low-latency live mirror of an audience output in any browser.

### 4.2 Broadcast, Video and Hardware Integrations
- **Physical Displays**: Multi-monitor full-screen or borderless windowed outputs with DPI-aware positioning, monitor identification overlays and always-on-top control.
- **Network Video**:
  - **NDI**: Send outputs (with alpha and audio) and receive NDI sources as live media inputs.
  - **OMT (Open Media Transport)**: Send outputs and receive OMT video and audio streams.
  - **WebRTC**: Low-latency peer streaming of outputs.
- **Hardware Video**:
  - **Blackmagic DeckLink**: SDI/HDMI output (including key/fill alpha) and capture input.
- **Live Streaming and Recording**:
  - **RTMP**: Simultaneous multi-destination streaming with hardware/software encoder detection, CBR/VBR bitrate control, FPS selection, automatic reconnection and persistent per-destination health and restart telemetry.
  - **Local Recording**: Record live outputs directly to local video files.
- **External Control and APIs**:
  - **MIDI** (in/out), **HID** (USB controllers and foot pedals), **OSC** (in/out), **WebSocket** and **REST API** for bidirectional control and status queries (for example, Stream Deck and Companion integration).
  - **OBS Studio** integration and native external presentation control (PowerPoint and LibreOffice Impress).
  - **Spotify / Now Playing** integration for music metadata.

### 4.3 Agentic Coworking and MCP Control Surface
- **Command-First Control Surface**: Build the application around a typed, serializable `Command` / `Query` / `Event` control-surface API (with machine-readable schema metadata) decoupled from the operator UI.
- **MCP-Ready Workflows**: Expose all core capabilities — live show and layer control, show/project/slide authoring, scripture lookup and projection, stage messaging, output lock and state inspection — through this surface so Model Context Protocol (MCP) servers and agentic coworking assistants collaborate with human operators safely and deterministically without UI scraping or duplicated logic.

---

## 5. Interoperability and Cloud Sync

### 5.1 Content Importers and Exporters
- **Presentation and Song Importers**: ProPresenter (protobuf and legacy XML), PowerPoint (`.pptx` native slide/shape conversion and PDF conversion), PDF (standalone project item or page-to-image slide import), EasyWorship, OpenLP, OpenSong, ChordPro, SongBeamer, VideoPsalm, MediaShout, Quelea, EasySlides, SoftProjector, VerseVIEW, Word documents, CSV, plain text (with automatic section/group detection) and JSON.
- **Bible Importers**: OSIS, Zefania, Beblia, OpenSong and JSON Bible formats.
- **Exporters**: Export shows and projects to portable souffleur bundles (with optional media bundling), PDF, plain text, ChordPro and images.

### 5.2 External Content Providers and Cloud Sync
- **Content Providers**: Pluggable OAuth and API connectors for importing service plans, songs, media and live timers from external ecosystems (for example, Planning Center Online, ChurchApps / souffleur Cloud, Canva presentations, AmazingLife / Lessons.church and OnStage), with change detection and non-destructive re-sync.
- **Cloud Sync and Backups**:
  - Sync portable user data across devices through cloud providers (for example, S3-compatible object storage and ChurchApps sync) using a sync ledger and a conflict-aware merge strategy.
  - Provide automatic and manual local backups (with restore and backup pruning) plus media bundling and missing-media relocation.

---

## 6. Non-Functional Requirements and System Invariants

1. **Live-Show Reliability**: Active audience and stage outputs must not crash, stutter or drop frames because of background operations (file imports, thumbnail generation, cloud sync, network hiccups or disconnected hardware). Optional hardware and network integrations must fail gracefully and recover automatically.
2. **Offline-First Operation**: Every core presentation, editing, audio, scripture and local-network companion workflow must work with zero internet connectivity.
3. **Portable vs. Machine-Local Data Separation**:
   - Store *portable data* (shows, projects, templates, overlays, stage layouts, themes, calendar events and synced settings) independently from *machine-local state* (window positions, local display bounds, hardware device IDs, caches, thumbnails, error logs and credentials) to enable easy backup, migration and multi-device sync.
   - Make all persistence atomic (preventing corruption on sudden power loss) with automatic corruption recovery and backup support.
4. **Synchronized, Low-Latency Rendering**:
   - Keep multi-output rendering, video playback and layer transitions frame-accurate and smoothly synchronized across physical displays and broadcast feeds, including concurrent 4K outputs.
   - Drive transition timing from one consistent monotonic clock across all windows and outputs.
5. **Content and Presentation Separation**: Keep raw content (lyrics, scripture text, chords and metadata) decoupled from visual presentation (templates, output styles and stage layouts) so one edit updates every output format consistently.
6. **Internationalization and RTL**:
   - Externalize all user-facing strings into locale dictionaries with automatic fallback to a default language.
   - Support both LTR and RTL reading directions in the operator UI using logical layout properties.
7. **Platform Support**: Target **Windows** (primary) with **Linux** planned (macOS is not supported). Isolate OS-specific windowing, media codecs, audio devices, GPU selection and hardware capture drivers behind clean platform abstractions.
8. **Hardware Acceleration and Diagnostics**: Support selectable GPU/hardware acceleration with startup-consistent compositor configuration, automatic GPU health diagnostics and graceful software fallback when hardware acceleration is disabled or unavailable.
9. **Verification and Invariant Safety**: Keep core domain logic (layout resolution, scripture reference parsing, chord transposition, importers/exporters, condition evaluation, timeline/timecode math and sync ledger/merge) isolated from UI and platform shells to support continuous runtime invariant checking, headless fuzzing and real-runtime userspace verification.
10. **Agentic Coworking and Surface Controllability**: Expose all state mutations, live controls and state queries through one clear, typed, serializable control-surface API decoupled from the operator UI so human operators and MCP-based agentic workflows operate on the exact same invariant-checked surface.
