---
type: work-unit
title: "{Feature or Subsystem Name}"
description: "{One-sentence scope of this work unit}"
status: planned
---

# {slug} — {job in five words}

One job: {single cohesive deliverable for this work unit}.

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
- Target Rust crates, modules and harnesses: `{list paths once designed}`

## Check
{Concrete pass/fail check: build and type checks pass; runtime invariant checks, headless fuzzers and real-runtime harnesses pass (including release fallback paths); and MVP Acceptance Scenario #{N} behavior is verified. Non-human checks write `check.md` beside this file with a first line of `pass` or `fail: <why>`.}
