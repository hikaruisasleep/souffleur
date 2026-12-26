---
type: work-unit
title: "Live Compositor, Vulkan Renderer and Multi-Output"
description: "Implement the 3-layer compositor, clock-synced transitions, output styles, output lock, multi-monitor outputs, and Vulkan/broadcast rendering."
status: planned
---

# live-compositor-vulkan — live compositor and vulkan renderer

One job: implement Phase 4 backend-agnostic 3-layer compositing and Vulkan (plus D3D12-ready) multi-output rendering.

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
- Target Rust crates, modules and harnesses: `crates/souffleur-compositor/`, `crates/souffleur-render-vk/` (to be designed)

## Check
Phase 4 compositor, transition timing, output lock, and Vulkan/broadcast rendering checks pass.
