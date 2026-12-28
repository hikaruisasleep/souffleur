fail: vertical-slice persistence, backups, lyrics import, and portable/PDF export are wired into AppRuntime and Settings, but PDF page rasterization is still missing.

- Verified (`vertical_slice_harness` + `storage_harness`): `StoragePaths::default_app_paths`, `AppRuntime::with_storage` crash recovery and atomic save on edits/undo/redo, manual backup create/restore in Settings, and PDF/bundle export via `ControlSurface`.
- Remaining: real PDF page rasterization into slide images.
