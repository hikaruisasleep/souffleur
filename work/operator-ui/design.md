---
type: design
title: "egui Operator Workspaces and Ergonomics — Design"
---

# egui Operator Workspaces and Ergonomics — Design

## Goal
Deliver Phase 7 of `BACKLOG.md` and satisfy `MVP.md` Section 2.8 in `crates/souffleur-ui`: build the five operator workspaces (Show, Edit, Reflow, Stage, Settings), persistent collapsible Asset Drawer, Global Quick Search, and IME-safe keyboard navigation, all bound exclusively through `souffleur-control::ControlSurface`.

## Interfaces and Data Model
- `shortcuts`: `InputGuardState`, `ShortcutKey`, `ShortcutAction`, `KeyboardRouter::route` (suppresses live navigation/clear hotkeys when `text_input_focused || ime_composing || modal_open`).
- `workspaces`: `WorkspaceTab`, `DrawerTab`, `UiTheme` (`Dark`, `Light`, `HighContrast`), `SnapGuides` + `compute_snap`, `QuickSearchState`, and workspace/drawer/modal renderers.
- `app`: `OperatorApp` holding `Arc<dyn ControlSurface>`, cached query snapshots, `refresh_from_surface()` (queries + `poll_events`), `dispatch()`, `handle_shortcut()`, `render_ui()`, and `eframe::App`.
- `main`: Desktop entry point wiring `SystemMonotonicClock` and `AppRuntime`.

## Edge Cases and Invariants
- **Control-surface parity**: `OperatorApp` never mutates domain state directly; every mutation goes through `ControlSurface::execute`, and `refresh_from_surface` drains `poll_events` so external MCP edits appear in lockstep.
- **IME and text-input safety**: Live navigation (`ArrowRight`, `ArrowLeft`, `Space`, `GroupChar`, `Escape`, `F1..F4`) is strictly suppressed during text input focus, IME composition, or open modals.

## Verification Plan
- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, `cargo build --release`
- `cargo test` and `cargo test --release` running `ui_harness` (headless `egui::Context::run` across all workspaces/drawers/themes, MCP-to-UI lockstep, IME/text suppression, and Edit canvas snaplines)
- `python -I _tools/links.py` and `python -I _tools/index.py work`
