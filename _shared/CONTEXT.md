# _shared - factory references

Stable reference material that governs every work unit. Load only the file(s) listed in your work unit's `## Inputs` — never slurp the entire folder.

| File | Load when you need... |
|---|---|
| [MVP.md](MVP.md) | Current target scope, deferred features, and MVP acceptance scenarios (Definition of Done) |
| [SPECIFICATION.md](SPECIFICATION.md) | Full product vision & Phases 2–5 details (to keep MVP schemas/traits extensible) |
| [invariants.md](invariants.md) | Non-negotiable system invariants, scope guardrails, and core domain model quick reference |
| [stack.md](stack.md) | Rust / `egui` / Vulkan (+ D3D12 fallback) architecture rules and Cargo build/test/lint commands |
| [engineering-style.md](engineering-style.md) | Git branching/commits, runtime safety ("write asserts, not tests"), verification gates, doc style, and end-of-session reporting |
