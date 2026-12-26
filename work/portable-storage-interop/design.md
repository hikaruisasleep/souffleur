---
type: design
title: "Portable Storage, Atomic Persistence and Starter Interop — Design"
---

# Portable Storage, Atomic Persistence and Starter Interop — Design

## Goal
Deliver Phase 2 of `BACKLOG.md` and satisfy `MVP.md` Section 2.9 in pure Rust (`crates/souffleur-storage`): separate portable user data from machine-local state, perform crash-safe atomic persistence with autosave and backup recovery, import plain-text lyrics and PDFs, and export portable bundles and PDFs.

## Interfaces and Data Model
- `layout`: `StoragePaths` (`portable_root`, `local_root`), `MachineLocalState` (window bounds, display assignments, last project ID, UI theme).
- `atomic`: `atomic_write_bytes`, `atomic_write_json`, `read_json_validated` (temp file in target directory -> flush + `sync_all` -> atomic rename).
- `store`: `StorageStore` with `save_document`, `autosave_document`, `load_document_with_recovery` (fallback chain: primary -> autosave -> shadow backup -> newest valid backup -> fresh empty), `save_machine_local`, `load_machine_local`.
- `backup`: `BackupKind`, `BackupManifest`, `create_backup`, `list_backups`, `restore_backup` (path-traversal guarded), `prune_automatic_backups`.
- `import_text`: `import_plain_text_lyrics` with automatic Verse/Chorus/Bridge/Pre-Chorus/Intro/Outro/Tag detection and layout reuse.
- `import_pdf`: `inspect_pdf_bytes` (`MAX_PDF_BYTES` bounded), `import_pdf_as_project_item`, `import_pdf_as_show_slides`.
- `export`: `PortableBundle` (`export_portable_bundle`, `import_portable_bundle`), `export_show_to_pdf_bytes`, `export_show_to_pdf_file`.

## Edge Cases and Invariants
- **Portable vs. local separation**: `MachineLocalState` is persisted only under `local_root`; `DomainDocument` contains zero machine-local paths or window bounds.
- **Untrusted-input boundary**: `read_json_validated`, `restore_backup`, `import_plain_text_lyrics`, `inspect_pdf_bytes`, and `import_portable_bundle` validate all inputs without panicking.
- **Crash-safe writes**: All user data writes flush and `fsync` to a sibling temp file before atomic rename.

## Verification Plan
- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, `cargo build --release`
- `cargo test` and `cargo test --release` running `storage_harness` (atomic recovery, backups + traversal guard, lyrics import + fuzz, PDF roundtrip + fuzz, portable bundle with media)
- `python -I _tools/links.py` and `python -I _tools/index.py work`
