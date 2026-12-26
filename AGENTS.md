# souffleur

Offline-first live presentation and production software built in Rust (Windows MVP, Linux planned after MVP, no macOS; `egui` operator UI; Vulkan primary and Direct3D 12 planned fallback for live audience and stage displays; MCP-ready control-surface API).

## Where things live

| Folder or file | Purpose |
|---|---|
| [CONTEXT.md](CONTEXT.md) | Workspace workflow (factory vs. product, checks and scripts) |
| [BACKLOG.md](BACKLOG.md) | MVP checklist split into small, dependency-ordered targets |
| [_shared/](_shared/CONTEXT.md) | Factory: stable specifications, MVP scope, system invariants and tech stack |
| [work/](work/CONTEXT.md) | Product: active work units (unnumbered kebab-case records) and work-order tracker |
| `_templates/` | Blank starters (`feature/`): copy a template to start new work |
| `_tools/` | Verification and index scripts (`links.py`, `index.py`) |

## Route by task

| If you need to... | Open | Stop at |
|---|---|---|
| Check project status or work order | [work/CONTEXT.md](work/CONTEXT.md) | Pick the next incomplete work unit |
| Work on an existing subsystem or slice | `work/<slug>/CONTEXT.md` | The unit's `## Check` (writes `check.md`) |
| Start a new subsystem or feature slice | Copy `_templates/feature/` to `work/<slug>/` | Register in [work/CONTEXT.md](work/CONTEXT.md) and run `python -I _tools/index.py work` |
| Check scope, invariants or domain rules | [_shared/CONTEXT.md](_shared/CONTEXT.md) | Load only the specific reference file you need |
| Check Git workflow, runtime safety or session reporting | [_shared/engineering-style.md](_shared/engineering-style.md) | Follow before branching, committing or ending a session |
| Verify workspace links and contracts | Run `python -I _tools/links.py` | Zero broken links or inputs |

## The one rule

Follow [_shared/MVP.md](_shared/MVP.md) scope unless the user asks for a post-MVP feature. Do not mark a work unit `verified` until its named check passes.
