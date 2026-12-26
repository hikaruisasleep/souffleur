---
type: work-unit
title: "Foundation and Workspace Architecture"
description: "Scaffold the Cargo workspace, runtime invariants, monotonic clock, i18n primitives, and typed control-surface API."
status: verified
---

# foundation-workspace — scaffold workspace and control surface

One job: establish the pure Rust Cargo workspace, core runtime primitives, typed control-surface API, and headless transport seam.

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
- Target Rust crates, modules and harnesses:
  - `Cargo.toml`
  - `crates/souffleur-core/`
  - `crates/souffleur-control/`
  - `crates/souffleur-app/`
  - `crates/souffleur-harness/`

## Check
`cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, `cargo build --release`, `cargo test`, `cargo test --release`, and `python -I _tools/links.py` all pass with zero errors, and `check.md` starts with `pass`.
