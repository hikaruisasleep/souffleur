---
type: design
title: "Foundation and Workspace Architecture — Design"
---

# Foundation and Workspace Architecture — Design

## Goal
Deliver Phase 0 of `BACKLOG.md` and satisfy `MVP.md` Section 2.10 (Agentic Coworking and Control-Surface API) and Section 2.9 (Localization Readiness) with a clean Cargo workspace isolated from `egui`, graphics APIs, and OS shells.

## Interfaces and Data Model
- `crates/souffleur-core`:
  - `invariants`: `invariant!` (panics in debug builds; records violation count, logs to stderr, and runs fallback in release builds) and `fatal_invariant!`.
  - `clock`: `MonotonicInstant`, `MonotonicDuration`, `MonotonicClock`, `SystemMonotonicClock`, `ManualMonotonicClock`, and `transition_progress`.
  - `i18n`: `TextDirection`, `LogicalAlignment`, `PhysicalAlignment`, `LogicalInsets`, `LocaleMetadata`, `LocaleDictionary::from_json`, and `Localization` with `en-US` default fallback.
  - `ids`: strongly-typed UUID wrappers (`ProjectId`, `FolderId`, `ShowId`, `GroupId`, `SlideId`, `ItemId`, `LayoutId`, `TemplateId`, `OverlayId`, `OutputId`, `OutputStyleId`, `StageLayoutId`, `TimerId`, `BibleId`).
- `crates/souffleur-control`:
  - `protocol`: `PROTOCOL_VERSION`, `LayerKind`, `Command`, `Query`, `QueryResponse`, `EventEnvelope`, `Event`, `ControlError`.
  - `schema`: `SchemaCatalog`, `OperationSchema`, `OperationKind`, `build_schema_catalog()`.
  - `surface`: `ControlSurface` trait (`execute`, `query`, `poll_events`).
  - `transport`: `TransportRequest`, `TransportResponse`, `MAX_TRANSPORT_LINE_BYTES`, `LocalTransportDispatcher::handle_line` and `serve_ndjson`.
- `crates/souffleur-app`:
  - `AppRuntime`: coordinates clock, localization, live layer state, output lock, stage message, and bounded event ring buffer, implementing `ControlSurface`.
- `crates/souffleur-harness`:
  - `tests/foundation_harness.rs`: real-runtime userspace harnesses and untrusted-input fuzz passes.

## Edge Cases and Invariants
- **No unit tests**: All verification lives in `crates/souffleur-harness/tests/` as real-runtime userspace harnesses.
- **Untrusted-input boundary**: `LocalTransportDispatcher::handle_line` enforces `MAX_TRANSPORT_LINE_BYTES` (1 MiB) and validates JSON without panicking. `LocaleDictionary::from_json` rejects empty locale codes and malformed payloads without panicking.
- **Release fallback**: `transition_progress` uses `invariant!(now >= start, else { return 0.0; }, ...)` so backwards timestamps fail loudly in debug and clamp safely to `0.0` in release.

## Verification Plan
- `cargo fmt --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo build` and `cargo build --release`
- `cargo test` (debug real-runtime harness + untrusted-input fuzz pass)
- `cargo test --release` (release real-runtime harness + release invariant fallback verification)
- `python -I _tools/links.py` and `python -I _tools/index.py work`
