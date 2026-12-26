# _shared — factory references

Stable reference files that govern every work unit. Load only the files listed in your work unit's `## Inputs`. Do not load the entire folder.

| File | Load when you need... |
|---|---|
| [MVP.md](MVP.md) | Current target scope, deferred features and MVP acceptance scenarios (Definition of Done) |
| [SPECIFICATION.md](SPECIFICATION.md) | Full product vision and Phases 2–5 details to keep MVP schemas and traits extensible |
| [invariants.md](invariants.md) | Non-negotiable system invariants, scope guardrails and core domain model reference |
| [stack.md](stack.md) | Rust, `egui` and Vulkan (plus Direct3D 12 fallback) architecture rules and Cargo commands |
| [engineering-style.md](engineering-style.md) | Git workflow, runtime safety ("write asserts, not tests"), verification gates, doc style and session reporting |
