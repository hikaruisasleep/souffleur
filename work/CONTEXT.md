# work — active work units and order tracker

This folder is a **Record Library** of unnumbered kebab-case work units (subsystems and vertical slices). Copy `_templates/feature/` to create each unit.

> **Intentional ICM deviation**: Folder names under `work/` do not use `NN_` prefixes. This keeps paths and links stable when priorities change. This file (`work/CONTEXT.md`) is the **reader-facing overview** of work order and completeness. Workers edit `status:` only in each unit's `work/<slug>/CONTEXT.md` frontmatter. Run `python -I _tools/index.py work` to regenerate `work/_index.md` and sync the `Status` column below. Do not edit statuses in this table by hand.

## Lifecycle

Each work unit records its `status:` in its `CONTEXT.md` frontmatter:

- `planned` — scoped in the work order below, not yet designed
- `design` — `design.md` drafted and awaiting review or approval
- `implementing` — Rust code, runtime invariants and real-runtime harnesses in progress
- `verified` — implementation complete and `check.md` (or human check) passed

## Adding a work unit

1. Copy `_templates/feature/` to `work/<kebab-slug>/`.
2. Fill in `work/<kebab-slug>/CONTEXT.md` with exact `## Inputs`, `## Outputs` and `## Check` entries.
3. Add a row to the **Work Order** table below that links to `[{slug}]({slug}/CONTEXT.md)`. Leave `Status` blank or set it to `planned`.
4. Run `python -I _tools/index.py work`.
5. Run `python -I _tools/links.py`.

## Work Order and Completeness

| Order | Work Unit | Status | Depends On | Notes |
|---:|---|---|---|---|
| 1 | [foundation-workspace](foundation-workspace/CONTEXT.md) | verified | — | Phase 0: Cargo workspace, core invariants, clock, i18n, control-surface API |
| 2 | [core-domain](core-domain/CONTEXT.md) | verified | foundation-workspace | Phase 1: Domain model and undo/redo |
| 3 | [portable-storage-interop](portable-storage-interop/CONTEXT.md) | implementing | core-domain | Phase 2: Portable/local storage, atomic persistence, starter interop |
| 4 | [operator-ui](operator-ui/CONTEXT.md) | implementing | portable-storage-interop | Phase 7: `egui` operator workspaces and ergonomics |
| 5 | [live-compositor-vulkan](live-compositor-vulkan/CONTEXT.md) | implementing | operator-ui | Phase 4: 3-layer compositor and Vulkan multi-output renderer |
| 6 | [media-audio-playback](media-audio-playback/CONTEXT.md) | implementing | live-compositor-vulkan | Phase 5: Media library, off-thread thumbnails, live transport, audio playlists |
