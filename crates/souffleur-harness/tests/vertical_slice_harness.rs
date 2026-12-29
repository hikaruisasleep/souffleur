//! Real-runtime userspace harnesses for the end-to-end wired live presentation vertical slice.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use souffleur_app::AppRuntime;
use souffleur_compositor::output::{MonitorBounds, OutputConfig, OutputTargetKind};
use souffleur_compositor::style::OutputStyle;
use souffleur_control::{Command, ControlSurface, Query, QueryResponse};
use souffleur_core::clock::{ManualMonotonicClock, MonotonicDuration, MonotonicInstant};
use souffleur_core::ids::OutputId;
use souffleur_domain::item::SlideItemKind;
use souffleur_render_vk::monitors::enumerate_windows_monitors;
use souffleur_storage::layout::{MachineLocalState, StoragePaths};
use souffleur_storage::store::StorageStore;
use souffleur_ui::workspaces::{DrawerTab, UiTheme, WorkspaceTab};
use souffleur_ui::OperatorApp;

static VS_SEQ: AtomicU64 = AtomicU64::new(1);

struct TempAppDir {
    root: PathBuf,
}

impl TempAppDir {
    fn new(prefix: &str) -> Self {
        let id = VS_SEQ.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "souffleur_vs_{prefix}_{}_{}",
            std::process::id(),
            id
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create temp dir");
        Self { root }
    }
}

impl Drop for TempAppDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn harness_persistent_runtime_survives_restart_and_backups() {
    let tmp = TempAppDir::new("restart");
    let paths = StoragePaths::new(tmp.root.join("portable"), tmp.root.join("local"));
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        10_000_000,
    )));

    let show_id = {
        let store = StorageStore::new(paths.clone()).expect("init store 1");
        let rt = AppRuntime::with_storage(clock.clone(), store).expect("runtime 1");
        rt.execute(Command::ImportPlainTextLyrics {
            title: "Persisted Song".to_string(),
            category: "Worship".to_string(),
            text: "[Verse 1]\nPersisted verse\n\n[Chorus]\nPersisted chorus".to_string(),
        })
        .expect("import lyrics");
        rt.execute(Command::CreateBackup {
            label: "Before change".to_string(),
        })
        .expect("create backup");

        match rt.query(Query::ListShows { search: None }).expect("shows") {
            QueryResponse::Shows(s) => s[0].id,
            other => panic!("unexpected: {other:?}"),
        }
    };

    // Reopen a brand-new AppRuntime on the same StoragePaths.
    let store2 = StorageStore::new(paths).expect("init store 2");
    let rt2 = AppRuntime::with_storage(clock, store2).expect("runtime 2");
    match rt2.query(Query::GetShow { show_id }).expect("get show") {
        QueryResponse::Show(s) => assert_eq!(s.metadata.title, "Persisted Song"),
        other => panic!("unexpected: {other:?}"),
    }
    match rt2.query(Query::ListBackups).expect("list backups") {
        QueryResponse::Backups(b) => {
            assert_eq!(b.len(), 1);
            rt2.execute(Command::DeleteShow { show_id })
                .expect("delete show");
            rt2.execute(Command::RestoreBackup {
                filename: b[0].filename.clone(),
            })
            .expect("restore backup");
        }
        other => panic!("unexpected: {other:?}"),
    }
    assert!(rt2.query(Query::GetShow { show_id }).is_ok());

    let pdf_path = tmp.root.join("out.pdf");
    rt2.execute(Command::ExportShowPdf {
        show_id,
        path: pdf_path.to_string_lossy().to_string(),
    })
    .expect("export pdf");
    assert!(pdf_path.is_file());
}

#[test]
fn harness_live_compositor_output_lock_and_dual_styles_via_control_surface() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        1_000_000,
    )));
    let rt = AppRuntime::new(clock.clone());

    rt.execute(Command::ImportPlainTextLyrics {
        title: "Lock Test".to_string(),
        category: "Hymn".to_string(),
        text: "[Verse 1]\nLine A1\nLine A2\nLine A3\n\n[Chorus]\nLine B1".to_string(),
    })
    .expect("import");

    let show_id = match rt.query(Query::ListShows { search: None }).expect("shows") {
        QueryResponse::Shows(s) => s[0].id,
        _ => unreachable!(),
    };
    rt.execute(Command::ActivateShow {
        show_id,
        layout_override: None,
        project_item_id: None,
    })
    .expect("activate");

    let proj_output = OutputConfig {
        id: OutputId::new(),
        name: "Projector".to_string(),
        enabled: true,
        style: OutputStyle::fullscreen_projector("Projector"),
        target: OutputTargetKind::PhysicalDisplay {
            monitor_name: "DISPLAY1".to_string(),
            bounds: MonitorBounds {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                dpi_scale: 1.0,
            },
            always_on_top: false,
            identify_overlay: false,
        },
    };
    let bcast_output = OutputConfig {
        id: OutputId::new(),
        name: "Broadcast".to_string(),
        enabled: true,
        style: OutputStyle::broadcast_lower_third("Broadcast"),
        target: OutputTargetKind::BroadcastAlpha {
            key_fill: true,
            premultiplied_alpha: false,
        },
    };

    clock.advance(MonotonicDuration::from_millis(500));

    // Verify dual-style output rendering from the same slide.
    let bcast_frame = match rt
        .query(Query::ComposeOutputFrame {
            output: Box::new(bcast_output),
        })
        .expect("compose bcast")
    {
        QueryResponse::ComposedFrame(f) => f,
        other => panic!("unexpected: {other:?}"),
    };
    let bcast_slide = bcast_frame
        .slide
        .expect("slide")
        .current
        .expect("current slide");
    match &bcast_slide.items[0].kind {
        SlideItemKind::RichText(rt_item) => assert_eq!(rt_item.text, "Line A1\nLine A2"),
        other => panic!("expected RichText, got {other:?}"),
    }

    // Engage Output Lock, advance to Chorus, verify projector still renders Verse 1.
    rt.execute(Command::SetOutputLock { locked: true })
        .expect("lock");
    rt.execute(Command::NextSlide).expect("next slide");
    clock.advance(MonotonicDuration::from_millis(400));

    let locked_frame = match rt
        .query(Query::ComposeOutputFrame {
            output: Box::new(proj_output.clone()),
        })
        .expect("compose locked")
    {
        QueryResponse::ComposedFrame(f) => f,
        other => panic!("unexpected: {other:?}"),
    };
    match &locked_frame
        .slide
        .expect("slide")
        .current
        .expect("current")
        .items[0]
        .kind
    {
        SlideItemKind::RichText(rt_item) => assert!(rt_item.text.contains("Line A1")),
        other => panic!("expected RichText, got {other:?}"),
    }

    // Unlock and advance past transition -> Chorus goes live.
    rt.execute(Command::SetOutputLock { locked: false })
        .expect("unlock");
    clock.advance(MonotonicDuration::from_millis(400));

    let unlocked_frame = match rt
        .query(Query::ComposeOutputFrame {
            output: Box::new(proj_output),
        })
        .expect("compose unlocked")
    {
        QueryResponse::ComposedFrame(f) => f,
        other => panic!("unexpected: {other:?}"),
    };
    match &unlocked_frame
        .slide
        .expect("slide")
        .current
        .expect("current")
        .items[0]
        .kind
    {
        SlideItemKind::RichText(rt_item) => assert_eq!(rt_item.text, "Line B1"),
        other => panic!("expected RichText, got {other:?}"),
    }
}

#[test]
fn harness_ui_vertical_slice_edit_reflow_stage_drawer_and_group_shortcuts() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(0)));
    let rt = Arc::new(AppRuntime::new(clock.clone()));
    rt.execute(Command::ImportPlainTextLyrics {
        title: "Slice Song".to_string(),
        category: "Worship".to_string(),
        text: "[Verse 1]\nFirst verse\n\n[Chorus]\nChorus line".to_string(),
    })
    .expect("import");
    let show_id = match rt.query(Query::ListShows { search: None }).expect("shows") {
        QueryResponse::Shows(s) => s[0].id,
        _ => unreachable!(),
    };
    rt.execute(Command::ActivateShow {
        show_id,
        layout_override: None,
        project_item_id: None,
    })
    .expect("activate");

    let mut app = OperatorApp::new(rt.clone());
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| app.render_ui(ctx));

    // Verify GroupChar 'C' via egui RawInput jumps to Chorus (index 1).
    let mut raw = egui::RawInput {
        focused: true,
        ..Default::default()
    };
    raw.events.push(egui::Event::Key {
        key: egui::Key::C,
        physical_key: Some(egui::Key::C),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    let _ = ctx.run(raw, |ctx| app.render_ui(ctx));
    assert_eq!(app.last_error, None);
    assert_eq!(
        app.live_state.as_ref().and_then(|s| s.current_slide_index),
        Some(1)
    );

    // Verify ReplaceShowFromReflow updates active show in place.
    rt.execute(Command::ReplaceShowFromReflow {
        show_id,
        title: "Slice Song Updated".to_string(),
        category: "Worship".to_string(),
        text: "[Verse 1]\nReflowed verse\n\n[Bridge]\nBridge line".to_string(),
    })
    .expect("reflow replace");

    // Verify countdown timer ticks in GetStageSnapshot.
    rt.execute(Command::StartCountdownTimer { duration_secs: 180 })
        .expect("start timer");
    clock.advance(MonotonicDuration::from_secs(30));

    app.refresh_from_surface();
    let stage = app.stage_snapshot.as_ref().expect("stage snapshot");
    assert_eq!(stage.timer_remaining_secs, Some(150));
    assert_eq!(stage.current_slide_text, "Reflowed verse");
    assert_eq!(stage.next_slide_text, "Bridge line");

    // Exercise all workspaces & drawer tabs cleanly.
    for theme in UiTheme::ALL {
        app.theme = theme;
        for tab in WorkspaceTab::ALL {
            app.active_tab = tab;
            for drawer in DrawerTab::ALL {
                app.drawer_tab = drawer;
                let out = ctx.run(egui::RawInput::default(), |ctx| app.render_ui(ctx));
                assert!(!out.shapes.is_empty());
            }
        }
    }
}

#[test]
fn harness_real_windows_monitor_enumeration() {
    let monitors = enumerate_windows_monitors();
    assert!(!monitors.is_empty());
    for m in monitors {
        assert!(m.bounds.width > 0 && m.bounds.height > 0);
    }
}

#[test]
fn harness_hot_reload_session_save_restore_and_sentinel() {
    let temp = TempAppDir::new("hot_reload");
    let paths = StoragePaths {
        portable_root: temp.root.join("portable"),
        local_root: temp.root.join("local"),
    };
    let store = StorageStore::new(paths.clone()).expect("init store");
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        10_000_000,
    )));
    let rt = Arc::new(
        AppRuntime::with_storage(clock.clone(), store.clone()).expect("runtime with storage"),
    );

    rt.execute(Command::CreateShow {
        title: "Show Alpha".to_string(),
        category: "Worship".to_string(),
    })
    .expect("create show A");
    rt.execute(Command::ImportPlainTextLyrics {
        title: "Show Beta".to_string(),
        category: "Sermon".to_string(),
        text: "[Point 1]\nFirst point\n\n[Point 2]\nSecond point".to_string(),
    })
    .expect("create show B");

    let shows = match rt.query(Query::ListShows { search: None }).expect("shows") {
        QueryResponse::Shows(s) => s,
        other => panic!("unexpected: {other:?}"),
    };
    let show_a = shows
        .iter()
        .find(|s| s.title == "Show Alpha")
        .expect("show A")
        .id;
    let show_b = shows
        .iter()
        .find(|s| s.title == "Show Beta")
        .expect("show B")
        .id;

    rt.execute(Command::ActivateShow {
        show_id: show_b,
        layout_override: None,
        project_item_id: None,
    })
    .expect("activate show B");
    rt.execute(Command::JumpToSlide { slide_index: 1 })
        .expect("jump slide 1");
    rt.execute(Command::SetOutputLock { locked: true })
        .expect("lock output");

    let token_path = temp.root.join("reload.token");
    let mut app = OperatorApp::new(rt.clone());
    app.attach_local_store(store.clone(), MachineLocalState::default());
    app.set_reload_token_path(Some(token_path.clone()));
    app.active_tab = WorkspaceTab::Edit;
    app.drawer_open = false;
    app.drawer_tab = DrawerTab::Templates;
    app.audience_window_open = true;
    app.broadcast_window_open = true;
    app.stage_window_open = true;

    fs::write(&token_path, "reload\n").expect("write sentinel");

    let ctx = egui::Context::default();
    let out = ctx.run(egui::RawInput::default(), |ctx| app.render_ui(ctx));
    assert!(
        !token_path.exists(),
        "poll_reload_token should consume the reload sentinel file"
    );
    let close_requested = out
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .is_some_and(|v| v.commands.contains(&egui::ViewportCommand::Close));
    assert!(
        close_requested,
        "reload sentinel should request viewport close"
    );

    // Re-open fresh runtime + app from persisted machine-local state.
    let store2 = StorageStore::new(paths).expect("reopen store");
    let loaded_local = store2.load_machine_local().expect("load machine local");
    let saved_session = loaded_local
        .session
        .as_ref()
        .expect("persisted UI session state");
    assert_eq!(saved_session.active_show_id, Some(show_b));
    assert_eq!(saved_session.live_slide_index, 1);
    assert!(saved_session.output_locked);
    assert_ne!(saved_session.active_show_id, Some(show_a));

    let rt2 = Arc::new(AppRuntime::with_storage(clock, store2).expect("reopen runtime"));
    let mut app2 = OperatorApp::new(rt2);
    app2.restore_session(saved_session);

    assert_eq!(app2.active_tab, WorkspaceTab::Edit);
    assert!(!app2.drawer_open);
    assert_eq!(app2.drawer_tab, DrawerTab::Templates);
    assert!(app2.audience_window_open);
    assert!(app2.broadcast_window_open);
    assert!(app2.stage_window_open);

    let live2 = app2.live_state.as_ref().expect("restored live state");
    assert_eq!(live2.active_show_id, Some(show_b));
    assert_eq!(live2.current_slide_index, Some(1));
    assert!(live2.output_locked);
}
