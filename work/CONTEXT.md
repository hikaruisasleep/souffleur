# work - active work units & order tracker

This folder is a **Record Library** of unnumbered kebab-case work units (subsystems and vertical slices), each stamped from `_templates/feature/`.

> **Intentional ICM deviation**: Directories under `work/` are **not** prefixed with `NN_` numbers so folder names and links remain stable if priorities change. Instead, this file (`work/CONTEXT.md`) serves as the **reader-facing overview** of work order and completeness. Workers edit `status:` **only** in each unit's `work/<slug>/CONTEXT.md` frontmatter and run `python -I _tools/index.py work`, which regenerates `work/_index.md` and automatically syncs the `Status` column below (never hand-edit statuses in this table).

## Lifecycle

Each work unit tracks its own `status:` in its `CONTEXT.md` frontmatter:
- `planned` — scoped in the work order below, not yet designed
- `design` — `design.md` drafted and awaiting review/approval
- `implementing` — Rust code, runtime invariants, and real-runtime harnesses in progress
- `verified` — implementation complete and `check.md` (or human check) passed

## Adding a work unit

1. Copy `_templates/feature/` to `work/<kebab-slug>/`.
2. Fill in `work/<kebab-slug>/CONTEXT.md` (exact `## Inputs`, `## Outputs`, and `## Check`).
3. Add a row to the **Work Order** table below linking to `[{slug}]({slug}/CONTEXT.md)` (leave `Status` blank or `planned`).
4. Run `python -I _tools/index.py work` and `python -I _tools/links.py`.

## Work Order & Completeness

| Order | Work Unit | Status | Depends On | Notes |
|---:|---|---|---|---|
| _—_ | _No work units started yet_ | — | — | _Copy `_templates/feature/` to begin_ |
