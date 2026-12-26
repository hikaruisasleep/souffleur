---
type: design
title: "Core Domain Model and Undo/Redo — Design"
---

# Core Domain Model and Undo/Redo — Design

## Goal
Deliver Phase 1 of `BACKLOG.md` and satisfy `MVP.md` Sections 2.1–2.3 and 2.8 (Undo/Redo) in a pure Rust crate (`souffleur-domain`) isolated from `egui`, graphics APIs, and OS shells, wired into `souffleur-control` and `souffleur-app`.

## Interfaces and Data Model
- `crates/souffleur-domain`:
  - `color`: `ColorRgba` (validated hex parsing), `Rect` (non-negative bounds invariant), `CropInsets`.
  - `item`: `RichTextItem` (with deterministic `compute_effective_font_size` shrink-to-fit), `MediaItem`, `ShapeItem`, `TimerItem`, `DigitalClockItem`, `SlideItem`.
  - `show`: `GlobalGroupDefinition`, `ShowMetadata`, `Slide`, `SlideGroup` (parent + child slides), `Layout`, `LayoutEntry`, `LayoutSlideAttachment`, `ResolvedSlide`, `Show` (`resolve_layout`, `duplicate`, `matches_query`).
  - `template`: `Template`, `apply_template_to_slide`, `apply_template_to_show` (preserves text content; replaces `template_decorative` items cleanly).
  - `overlay`: `Overlay` (with `locked` flag), `ActiveOverlays` (`clear_unlocked` preserves locked overlays).
  - `project`: `Folder`, `Project`, `ProjectItem`, `ProjectItemKind` (Show, Media, Audio, Overlay, Pdf, Section), `SessionPlayedState`.
  - `stage`: `StageLayout`, `StageItem`, `StageItemKind`.
  - `history`: `UndoHistory<T>` bounded multi-step undo/redo stack.
  - `workspace`: `DomainDocument` with cycle-safe folder nesting and CRUD helpers.
- `crates/souffleur-control` & `crates/souffleur-app`:
  - Expose domain commands, queries, and events through `ControlSurface` and record undo snapshots before every domain mutation.

## Edge Cases and Invariants
- **Folder cycle prevention**: `DomainDocument::move_folder` rejects self-parenting and ancestor cycles without mutating state.
- **Non-negative bounds**: `Rect::new` enforces `width >= 0.0` and `height >= 0.0` via `invariant!`, clamping to `0.0` in release builds.
- **Content vs. presentation separation**: `Layout` references `GroupId`s in any order (including repeats) without duplicating slide text; `apply_template_to_slide` replaces only `template_decorative` items and preserves `RichTextItem.text`.
- **Locked overlays**: `ClearLayer { layer: LayerKind::Overlays }` preserves locked overlays; `ClearAll` clears all layers.

## Verification Plan
- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo build` and `cargo build --release`
- `cargo test` and `cargo test --release` running both `foundation_harness` and `domain_harness`
- `python -I _tools/links.py` and `python -I _tools/index.py work`
