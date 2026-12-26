# souffleur — workspace flow

Pick the next work unit from [work/CONTEXT.md](work/CONTEXT.md), design it against `_shared/`, build it in Rust and pass its check.

## Structure (Record Library and Factory)

- **Backlog ([BACKLOG.md](BACKLOG.md))**: MVP checklist that turns [_shared/MVP.md](_shared/MVP.md) into dependency-ordered targets for `work/`.
- **Factory (`_shared/`)**: Stable reference files shared across all work — [_shared/MVP.md](_shared/MVP.md), [_shared/SPECIFICATION.md](_shared/SPECIFICATION.md), [_shared/invariants.md](_shared/invariants.md), [_shared/stack.md](_shared/stack.md) and [_shared/engineering-style.md](_shared/engineering-style.md). See [_shared/CONTEXT.md](_shared/CONTEXT.md).
- **Product (`work/`)**: One unnumbered kebab-case folder for each subsystem or vertical slice, copied from `_templates/feature/`. [work/CONTEXT.md](work/CONTEXT.md) tracks work order and shows completeness. `_tools/index.py` generates `work/_index.md`.
- **Codebase (when scaffolded)**: The Rust Cargo workspace (`Cargo.toml`, `crates/`) lives at the repository root beside this ICM layer.

## Lifecycle of a work unit

`planned` -> `design` -> `implementing` -> `verified`

1. Copy `_templates/feature/` to `work/<slug>/`.
2. Fill in `work/<slug>/CONTEXT.md`.
3. Add the unit in priority order to [work/CONTEXT.md](work/CONTEXT.md).
4. Run `python -I _tools/index.py work`.
5. Load only the unit's `CONTEXT.md` and its listed `## Inputs`. Keep total loaded context under 8,000 tokens.
6. Run the unit's `## Check`. Automated checks write `check.md` with a first line of `pass` or `fail: <why>`.
7. Update `status:` in `work/<slug>/CONTEXT.md`.
8. Run `python -I _tools/index.py work` to update `work/_index.md` and sync the `Status` column in [work/CONTEXT.md](work/CONTEXT.md).
9. Run `python -I _tools/links.py` to confirm zero broken links.
