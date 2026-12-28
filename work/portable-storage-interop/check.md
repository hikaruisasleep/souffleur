fail: storage library harnesses pass, but persistence, backups, PDF rasterization, and portable export are not wired into the live desktop application.

- Exists: `crates/souffleur-storage` (`StoragePaths`, atomic writes, `StorageStore` recovery, backups, `import_plain_text_lyrics`, PDF `/Type /Page` metadata inspection, portable bundle/PDF export) and `Command::ImportPlainTextLyrics` in `AppRuntime`/`Reflow`.
- Missing: startup load/autosave/recovery in `AppRuntime`/`souffleur-ui`, automatic backup scheduling and UI/control-surface restore, PDF page rasterization, and UI/control-surface wiring for portable export.
