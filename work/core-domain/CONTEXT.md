---
type: work-unit
title: "Core Domain Model and Undo/Redo"
description: "Implement pure Rust domain models for projects, shows, slide groups, layouts, slide items, templates, overlays, and undo/redo history."
status: planned
---

# core-domain — domain model and undo history

One job: implement the Phase 1 pure Rust domain model and multi-step undo/redo history.

## Inputs
- Reference (every run): `../../_shared/invariants.md`
- Reference (every run): `../../_shared/stack.md`
- Reference (every run): `../../_shared/engineering-style.md`
- Reference (every run): `../../_shared/MVP.md`
- Working (this unit): `design.md`

Do NOT load: unrelated `work/` folders or full `_shared/SPECIFICATION.md` unless you are designing an extensibility boundary.

## Process
1. Confirm prerequisite work units in `../CONTEXT.md` are `verified` (or have agreed interfaces).
2. Cut a feature branch from `dev` as described in `../../_shared/engineering-style.md`.
3. Draft the design, crate and module boundaries, runtime invariants and verification plan in `design.md`.
4. Implement in Rust with strict debug assertions, safe release fallbacks and validated untrusted-input boundaries.
5. Run verification commands from the repository root: `cargo build`, `cargo clippy --all-targets --all-features`, `cargo fmt --check`, fuzzers or real-runtime harnesses, and `python -I _tools/links.py`.

## Outputs
- `design.md` (design notes and decisions for this unit)
- Target Rust crates, modules and harnesses: `crates/souffleur-domain/` (to be designed)

## Check
Phase 1 domain invariants, undo/redo round-trips, and control-surface integration harnesses pass in debug and release builds.
