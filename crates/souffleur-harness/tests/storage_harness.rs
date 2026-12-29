//! Real-runtime userspace harnesses for Phase 2 (`portable-storage-interop`).

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use souffleur_app::AppRuntime;
use souffleur_control::{Command, ControlSurface, Query, QueryResponse};
use souffleur_core::clock::{ManualMonotonicClock, MonotonicInstant};
use souffleur_core::ids::OutputId;
use souffleur_domain::project::ProjectItemKind;
use souffleur_domain::workspace::DomainDocument;
use souffleur_storage::backup::BackupKind;
use souffleur_storage::export::{
    export_portable_bundle, export_show_to_pdf_file, import_portable_bundle,
};
use souffleur_storage::import_pdf::{
    import_pdf_as_project_item, import_pdf_as_show_slides, inspect_pdf_bytes,
};
use souffleur_storage::import_text::import_plain_text_lyrics;
use souffleur_storage::layout::{DisplayAssignment, MachineLocalState, StoragePaths, WindowBounds};
use souffleur_storage::store::{RecoverySource, StorageStore};

static HARNESS_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempWorkspace {
    root: PathBuf,
}

impl TempWorkspace {
    fn new(prefix: &str) -> Self {
        let id = HARNESS_SEQ.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("souffleur_{prefix}_{}_{}", std::process::id(), id));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create temp workspace");
        Self { root }
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn harness_portable_vs_local_separation_and_atomic_recovery() {
    let tmp = TempWorkspace::new("atomic");
    let portable = tmp.root.join("portable");
    let local = tmp.root.join("local");
    let store = StorageStore::new(StoragePaths::new(&portable, &local)).expect("init store");

    let mut doc = DomainDocument::new();
    let show = doc
        .create_show("Morning Hymn", "Worship", 100)
        .expect("create show");
    store.save_document(&doc).expect("save primary");
    store.autosave_document(&doc).expect("save autosave");

    let local_state = MachineLocalState {
        window_bounds: Some(WindowBounds {
            x: 100,
            y: 50,
            width: 1600,
            height: 900,
            maximized: false,
        }),
        display_assignments: vec![DisplayAssignment {
            output_id: OutputId::new(),
            monitor_name: "DISPLAY1".to_string(),
            bounds: WindowBounds {
                x: 1920,
                y: 0,
                width: 1920,
                height: 1080,
                maximized: true,
            },
        }],
        last_project_id: None,
        ui_theme: "dark".to_string(),
        session: None,
        keybindings: souffleur_storage::layout::KeyBindingsConfig::default(),
        output_routing: souffleur_storage::layout::OutputMonitorRouting::default(),
    };
    store
        .save_machine_local(&local_state)
        .expect("save machine local");

    assert!(!portable.join("machine_local.json").exists());
    assert!(!local.join("document.json").exists());

    // Simulate crash/truncation of primary document.json.
    fs::write(store.paths.document_path(), b"{corrupted_partial_write").expect("corrupt primary");
    let (recovered, report) = store
        .load_document_with_recovery()
        .expect("recover document");
    assert_eq!(report.source, RecoverySource::Autosave);
    assert!(!report.warnings.is_empty());
    assert!(recovered.shows.contains_key(&show.id));

    let loaded_local = store.load_machine_local().expect("load local");
    assert_eq!(loaded_local, local_state);
}

#[test]
fn harness_backups_create_list_restore_and_traversal_guard() {
    let tmp = TempWorkspace::new("backups");
    let store = StorageStore::new(StoragePaths::new(
        tmp.root.join("portable"),
        tmp.root.join("local"),
    ))
    .expect("init store");

    let mut doc = DomainDocument::new();
    let s1 = doc.create_show("Song One", "Worship", 10).expect("s1");
    let b1 = store
        .create_backup(&doc, BackupKind::Manual, "Before edit", 100)
        .expect("backup 1");

    doc.create_show("Song Two", "Worship", 20).expect("s2");
    store
        .create_backup(&doc, BackupKind::Automatic, "Auto 1", 200)
        .expect("backup 2");
    store
        .create_backup(&doc, BackupKind::Automatic, "Auto 2", 300)
        .expect("backup 3");

    let list = store.list_backups().expect("list backups");
    assert_eq!(list.len(), 3);

    // Path traversal must be rejected cleanly.
    assert!(store.restore_backup("../secret.json").is_err());
    assert!(store.restore_backup("sub/backup.json").is_err());

    let restored = store.restore_backup(&b1.filename).expect("restore b1");
    assert_eq!(restored.shows.len(), 1);
    assert!(restored.shows.contains_key(&s1.id));

    let pruned = store.prune_automatic_backups(1).expect("prune");
    assert_eq!(pruned, 1);
}

#[test]
fn harness_plain_text_lyrics_importer_and_fuzz() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        5_000_000,
    )));
    let runtime = AppRuntime::new(clock);

    let lyrics = "\
[Verse 1]
Line one of verse
Line two of verse

[Chorus]
Sing hallelujah
Sing forevermore

[Verse 2]
Second verse line

[Chorus]
Sing hallelujah
Sing forevermore

[Bridge]
Bridge refrain";

    runtime
        .execute(Command::ImportPlainTextLyrics {
            title: "Hallelujah".to_string(),
            category: "Worship".to_string(),
            text: lyrics.to_string(),
        })
        .expect("import lyrics via ControlSurface");

    let shows = match runtime
        .query(Query::ListShows { search: None })
        .expect("list shows")
    {
        QueryResponse::Shows(list) => list,
        other => panic!("unexpected response: {other:?}"),
    };
    assert_eq!(shows.len(), 1);
    // Verse 1, Chorus (deduplicated), Verse 2, Bridge = 4 unique groups.
    assert_eq!(shows[0].group_count, 4);

    let show = match runtime
        .query(Query::GetShow {
            show_id: shows[0].id,
        })
        .expect("get show")
    {
        QueryResponse::Show(s) => s,
        other => panic!("unexpected response: {other:?}"),
    };
    let resolved = show.resolve_layout(None);
    assert_eq!(resolved.len(), 5);
    assert_eq!(resolved[1].group_id, resolved[3].group_id);

    // Undo removes imported show cleanly.
    runtime.execute(Command::Undo).expect("undo import");
    match runtime
        .query(Query::ListShows { search: None })
        .expect("list shows")
    {
        QueryResponse::Shows(list) => assert!(list.is_empty()),
        other => panic!("unexpected response: {other:?}"),
    }

    // Fuzz untrusted plain-text inputs.
    for bad in ["", "   \n\t  ", "[Verse 1]\n\n[Chorus]\n"] {
        assert!(import_plain_text_lyrics("Title", "Cat", bad, 1).is_err());
    }
    assert!(import_plain_text_lyrics("   ", "Cat", "Valid lyric line", 1).is_err());
}

#[test]
fn harness_pdf_export_import_roundtrip_and_fuzz() {
    let tmp = TempWorkspace::new("pdf");
    let show = import_plain_text_lyrics(
        "PDF Export Test",
        "Test",
        "[Verse 1]\nFirst slide line\n\n[Chorus]\nSecond slide line",
        10,
    )
    .expect("create show");

    let pdf_path = tmp.root.join("exported.pdf");
    export_show_to_pdf_file(&pdf_path, &show, None).expect("export pdf");

    let pdf_bytes = fs::read(&pdf_path).expect("read pdf");
    let info = inspect_pdf_bytes(&pdf_bytes).expect("inspect pdf");
    assert_eq!(info.page_count, 2);

    let item = import_pdf_as_project_item(&pdf_path).expect("import pdf item");
    assert!(matches!(item, ProjectItemKind::Pdf { .. }));

    let imported_show =
        import_pdf_as_show_slides(&pdf_path, "Imported PDF", 20).expect("import pdf slides");
    assert_eq!(imported_show.resolve_layout(None).len(), 2);

    // Fuzz untrusted PDF payloads without panicking.
    for bad in [
        &b""[..],
        &b"not a pdf"[..],
        &b"%PDF-1."[..],
        &[0xFF, 0x00, 0xFE, 0x12, 0x80],
    ] {
        assert!(inspect_pdf_bytes(bad).is_err());
    }
}

#[test]
fn harness_portable_bundle_export_with_media() {
    let tmp = TempWorkspace::new("bundle");
    let media_file = tmp.root.join("bg_loop.mp4");
    fs::write(&media_file, b"fake_mp4_bytes").expect("write dummy media");

    let mut doc = DomainDocument::new();
    let show = doc.create_show("Bundle Show", "General", 50).expect("show");
    let project = doc.create_project("Sunday", None).expect("project");
    doc.add_project_item(
        project.id,
        ProjectItemKind::Show {
            show_id: show.id,
            layout_override: None,
        },
    )
    .expect("add show item");
    doc.add_project_item(
        project.id,
        ProjectItemKind::Media {
            path: media_file.to_string_lossy().to_string(),
            name: "BG".to_string(),
            is_video: true,
        },
    )
    .expect("add media item");

    let out_dir = tmp.root.join("bundle_out");
    let bundle_json = export_portable_bundle(&out_dir, &doc, &[show.id], &[project.id], true, 100)
        .expect("export bundle");

    assert!(out_dir.join("media").join("bg_loop.mp4").is_file());
    let imported = import_portable_bundle(&bundle_json).expect("import bundle");
    assert_eq!(imported.shows.len(), 1);
    assert_eq!(imported.projects.len(), 1);
    assert_eq!(
        imported.bundled_media,
        vec!["media/bg_loop.mp4".to_string()]
    );
}
