# souffleur

Offline-first live presentation and production software built in Rust (Windows MVP, Linux planned post-MVP, no macOS; `egui` operator UI; Vulkan primary / Direct3D 12 planned fallback for live audience and stage displays; MCP-ready control-surface API).

## Where things live

| Folder / File | What it holds |
|---|---|
| [CONTEXT.md](CONTEXT.md) | How work flows in this workspace (factory vs. product, checks, scripts) |
| [BACKLOG.md](BACKLOG.md) | MVP checklist broken down into smaller, dependency-ordered targets |
| [_shared/](_shared/CONTEXT.md) | Factory: stable specs, MVP scope, system invariants, and tech stack |
| [work/](work/CONTEXT.md) | Product: active work units (unnumbered kebab-case records) + work-order tracker |
| `_templates/` | Blank starters (`feature/`): new work is a copy, not a blank page |
| `_tools/` | Verification & index scripts (`links.py`, `index.py`) |

## Route by task

| If you are... | Go to | Then stop at |
|---|---|---|
| Starting or checking project status / work order | [work/CONTEXT.md](work/CONTEXT.md) | Pick the next uncompleted work unit |
| Working on an existing subsystem / slice | `work/<slug>/CONTEXT.md` | The unit's `## Check` (writes `check.md`) |
| Starting a new subsystem / feature slice | Copy `_templates/feature/` into `work/<slug>/` | Register in [work/CONTEXT.md](work/CONTEXT.md) & run `python -I _tools/index.py work` |
| Checking scope, invariants, or domain rules | [_shared/CONTEXT.md](_shared/CONTEXT.md) | Load only the specific reference needed |
| Checking Git workflow, runtime safety, or session reporting | [_shared/engineering-style.md](_shared/engineering-style.md) | Follow before branching, committing, or finishing a session |
| Verifying workspace links & contracts | Run `python -I _tools/links.py` | 0 broken links/inputs |

## The one rule

Default to [_shared/MVP.md](_shared/MVP.md) scope unless explicitly asked for a post-MVP feature, and do not mark a work unit `verified` until its named check passes.
