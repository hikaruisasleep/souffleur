//! Real-runtime userspace harnesses for Phase 7 (`operator-ui`).

use std::sync::Arc;

use souffleur_app::AppRuntime;
use souffleur_control::{
    Command, ControlSurface, LocalTransportDispatcher, Query, QueryResponse, TransportResponse,
};
use souffleur_core::clock::{ManualMonotonicClock, MonotonicInstant};
use souffleur_domain::color::Rect;
use souffleur_ui::shortcuts::ShortcutKey;
use souffleur_ui::workspaces::{compute_snap, DrawerTab, UiTheme, WorkspaceTab};
use souffleur_ui::OperatorApp;

#[test]
fn harness_egui_all_workspaces_and_drawer_render() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        1_000,
    )));
    let runtime = Arc::new(AppRuntime::new(clock));
    runtime
        .execute(Command::ImportPlainTextLyrics {
            title: "UI Harness Song".to_string(),
            category: "Worship".to_string(),
            text: "[Verse 1]\nLine 1\n\n[Chorus]\nLine 2".to_string(),
        })
        .expect("seed show");

    let shows = match runtime
        .query(Query::ListShows { search: None })
        .expect("list shows")
    {
        QueryResponse::Shows(s) => s,
        other => panic!("unexpected response: {other:?}"),
    };
    runtime
        .execute(Command::ActivateShow {
            show_id: shows[0].id,
            layout_override: None,
            project_item_id: None,
        })
        .expect("activate show");

    let mut app = OperatorApp::new(runtime);
    let ctx = egui::Context::default();

    for theme in UiTheme::ALL {
        app.theme = theme;
        for tab in WorkspaceTab::ALL {
            app.active_tab = tab;
            for drawer in DrawerTab::ALL {
                app.drawer_tab = drawer;
                app.quick_search.open = tab == WorkspaceTab::Show && drawer == DrawerTab::Shows;
                let output = ctx.run(egui::RawInput::default(), |ctx| {
                    app.render_ui(ctx);
                });
                assert!(!output.shapes.is_empty());
            }
        }
    }
}

#[test]
fn harness_control_surface_mcp_and_ui_lockstep() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        5_000,
    )));
    let runtime = Arc::new(AppRuntime::new(clock));
    let mut app = OperatorApp::new(runtime.clone());

    // Simulate external MCP coworking client creating a show and sending a stage message.
    let create_req = r#"{"id":"mcp-1","op":"command","body":{"type":"import_plain_text_lyrics","payload":{"title":"MCP Song","category":"Live","text":"[Verse 1]\nHello MCP\n\n[Chorus]\nLockstep"}}}"#;
    let resp_json = LocalTransportDispatcher::handle_line(runtime.as_ref(), create_req);
    let resp: TransportResponse = serde_json::from_str(&resp_json).expect("valid response");
    assert!(resp.ok);

    let msg_req = r#"{"id":"mcp-2","op":"command","body":{"type":"send_stage_message","payload":{"text":"Cue Chorus","flash":true}}}"#;
    let msg_resp_json = LocalTransportDispatcher::handle_line(runtime.as_ref(), msg_req);
    let msg_resp: TransportResponse = serde_json::from_str(&msg_resp_json).expect("valid response");
    assert!(msg_resp.ok);

    app.refresh_from_surface();
    assert_eq!(app.shows.len(), 1);
    assert_eq!(app.shows[0].title, "MCP Song");
    assert_eq!(
        app.live_state
            .as_ref()
            .and_then(|s| s.stage_message.as_ref())
            .map(|m| m.text.as_str()),
        Some("Cue Chorus")
    );

    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        app.render_ui(ctx);
    });
}

#[test]
fn harness_keyboard_navigation_and_ime_suppression() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(0)));
    let runtime = Arc::new(AppRuntime::new(clock));
    runtime
        .execute(Command::ImportPlainTextLyrics {
            title: "Shortcut Song".to_string(),
            category: "Worship".to_string(),
            text: "[Verse 1]\nFirst\n\n[Chorus]\nSecond".to_string(),
        })
        .expect("import");

    let shows = match runtime
        .query(Query::ListShows { search: None })
        .expect("list")
    {
        QueryResponse::Shows(s) => s,
        _ => unreachable!(),
    };
    runtime
        .execute(Command::ActivateShow {
            show_id: shows[0].id,
            layout_override: None,
            project_item_id: None,
        })
        .expect("activate");

    let mut app = OperatorApp::new(runtime);
    assert_eq!(
        app.live_state.as_ref().and_then(|s| s.current_slide_index),
        Some(0)
    );

    // Suppressed when typing in text input.
    assert!(!app.handle_shortcut(ShortcutKey::ArrowRight, true));
    assert_eq!(
        app.live_state.as_ref().and_then(|s| s.current_slide_index),
        Some(0)
    );

    // Suppressed when IME is composing.
    app.ime_composing = true;
    assert!(!app.handle_shortcut(ShortcutKey::Space, false));
    assert!(!app.handle_shortcut(ShortcutKey::Escape, false));
    assert_eq!(
        app.live_state.as_ref().and_then(|s| s.current_slide_index),
        Some(0)
    );
    app.ime_composing = false;

    // Fires cleanly when neither text input nor IME nor modal is active.
    assert!(app.handle_shortcut(ShortcutKey::ArrowRight, false));
    assert_eq!(
        app.live_state.as_ref().and_then(|s| s.current_slide_index),
        Some(1)
    );

    assert!(app.handle_shortcut(ShortcutKey::ArrowLeft, false));
    assert_eq!(
        app.live_state.as_ref().and_then(|s| s.current_slide_index),
        Some(0)
    );

    // Group shortcut 'C' jumps to Chorus (index 1).
    assert!(app.handle_shortcut(ShortcutKey::GroupChar('c'), false));
    assert_eq!(
        app.live_state.as_ref().and_then(|s| s.current_slide_index),
        Some(1)
    );

    // F2 clears Slide layer.
    assert!(app.handle_shortcut(ShortcutKey::F2, false));
    assert_eq!(
        app.live_state.as_ref().and_then(|s| s.current_slide_index),
        None
    );

    // Ctrl+K toggles Quick Search modal, which then suppresses live keys.
    assert!(app.handle_shortcut(ShortcutKey::CtrlK, true));
    assert!(app.quick_search.open);
    assert!(!app.handle_shortcut(ShortcutKey::Space, false));
}

#[test]
fn harness_edit_canvas_snaplines() {
    let mut rect = Rect::new(852.0, 488.0, 200.0, 100.0);
    // Center is (952, 538), within 15px of (960, 540).
    let guides = compute_snap(&mut rect, 1920.0, 1080.0, 15.0);
    assert!(guides.vertical_center);
    assert!(guides.horizontal_center);
    assert_eq!(rect.x, 860.0);
    assert_eq!(rect.y, 490.0);
}

#[test]
fn harness_edit_canvas_inline_text_editing() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        2_000,
    )));
    let runtime = Arc::new(AppRuntime::new(clock));
    runtime
        .execute(Command::ImportPlainTextLyrics {
            title: "Inline Edit Song".to_string(),
            category: "Worship".to_string(),
            text: "[Verse 1]\nHello\n\n[Chorus]\nWorld".to_string(),
        })
        .expect("seed show");

    let shows = match runtime
        .query(Query::ListShows { search: None })
        .expect("list shows")
    {
        QueryResponse::Shows(s) => s,
        other => panic!("unexpected response: {other:?}"),
    };
    let show_id = shows[0].id;
    runtime
        .execute(Command::ActivateShow {
            show_id,
            layout_override: None,
            project_item_id: None,
        })
        .expect("activate show");

    let mut app = OperatorApp::new(runtime.clone());
    app.active_tab = WorkspaceTab::Edit;
    let ctx = egui::Context::default();

    // First frame selects the first slide.
    let _ = ctx.run(egui::RawInput::default(), |ctx| app.render_ui(ctx));
    let item_id = app
        .active_show
        .as_ref()
        .and_then(|s| s.resolve_layout(None).into_iter().next())
        .and_then(|rs| rs.slide.items.first().map(|i| i.id))
        .expect("first slide item");

    // Enter inline canvas editing and focus the inline TextEdit.
    app.edit_ws.selected_item_id = Some(item_id);
    app.edit_ws.editing_item_id = Some(item_id);
    app.edit_ws.focus_inline_editor = true;
    let _ = ctx.run(egui::RawInput::default(), |ctx| app.render_ui(ctx));

    // Type text directly into the canvas inline TextEdit.
    let mut text_input = egui::RawInput::default();
    text_input
        .events
        .push(egui::Event::Text(" Inline".to_string()));
    let _ = ctx.run(text_input, |ctx| app.render_ui(ctx));

    let updated_text = match runtime.query(Query::GetShow { show_id }).expect("get show") {
        QueryResponse::Show(s) => s.resolve_layout(None)[0]
            .slide
            .items
            .iter()
            .find(|i| i.id == item_id)
            .and_then(|i| match &i.kind {
                souffleur_domain::item::SlideItemKind::RichText(rt) => Some(rt.text.clone()),
                _ => None,
            })
            .expect("rich text item"),
        other => panic!("unexpected response: {other:?}"),
    };
    assert!(
        updated_text.contains("Inline"),
        "expected inline edit to update slide text, got {updated_text:?}"
    );

    // Space must NOT advance the live slide while inline-editing.
    let mut space_input = egui::RawInput::default();
    space_input.events.push(egui::Event::Key {
        key: egui::Key::Space,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    let _ = ctx.run(space_input, |ctx| app.render_ui(ctx));
    assert_eq!(
        app.live_state.as_ref().and_then(|l| l.current_slide_index),
        Some(0)
    );

    // Escape finishes inline editing without clearing live output.
    let mut esc_input = egui::RawInput::default();
    esc_input.events.push(egui::Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    let _ = ctx.run(esc_input, |ctx| app.render_ui(ctx));
    assert_eq!(app.edit_ws.editing_item_id, None);
    assert_eq!(
        app.live_state.as_ref().and_then(|l| l.current_slide_index),
        Some(0)
    );
}

#[test]
fn harness_slides_groups_clipboard_and_file_import() {
    let temp_dir = std::env::temp_dir().join(format!("souffleur_ui_import_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    std::fs::create_dir_all(&temp_dir).expect("create temp dir");

    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        3_000,
    )));
    let runtime = Arc::new(AppRuntime::new(clock));

    runtime
        .execute(Command::CreateShow {
            title: "Starter Show".to_string(),
            category: "Song".to_string(),
        })
        .expect("create show");
    let show_id = match runtime.query(Query::ListShows { search: None }).unwrap() {
        QueryResponse::Shows(s) => s[0].id,
        other => panic!("unexpected: {other:?}"),
    };
    let show = match runtime.query(Query::GetShow { show_id }).unwrap() {
        QueryResponse::Show(s) => s,
        other => panic!("unexpected: {other:?}"),
    };
    let first_group_id = *show.groups.keys().next().expect("first group");
    let first_slide = show.groups[&first_group_id].parent_slide.clone();

    // Cannot remove the only slide in a show.
    assert!(runtime
        .execute(Command::RemoveSlide {
            show_id,
            group_id: first_group_id,
            slide_id: first_slide.id,
        })
        .is_err());

    // Add a slide, copy/paste via clone_slide_with_fresh_ids + InsertSlide, and cut/remove.
    runtime
        .execute(Command::AddSlide {
            show_id,
            group_id: first_group_id,
            text: "Second Verse Line".to_string(),
        })
        .expect("add slide");
    let pasted = souffleur_ui::ws_edit::clone_slide_with_fresh_ids(&first_slide);
    assert_ne!(pasted.id, first_slide.id);
    assert_ne!(pasted.items[0].id, first_slide.items[0].id);
    runtime
        .execute(Command::InsertSlide {
            show_id,
            group_id: first_group_id,
            after_slide_id: Some(first_slide.id),
            slide: pasted.clone(),
        })
        .expect("insert pasted slide");

    let show = match runtime.query(Query::GetShow { show_id }).unwrap() {
        QueryResponse::Show(s) => s,
        other => panic!("unexpected: {other:?}"),
    };
    assert_eq!(show.resolve_layout(None).len(), 3);

    runtime
        .execute(Command::RemoveSlide {
            show_id,
            group_id: first_group_id,
            slide_id: pasted.id,
        })
        .expect("remove pasted slide");
    let show = match runtime.query(Query::GetShow { show_id }).unwrap() {
        QueryResponse::Show(s) => s,
        other => panic!("unexpected: {other:?}"),
    };
    assert_eq!(show.resolve_layout(None).len(), 2);

    // Add group and customize its shortcut.
    runtime
        .execute(Command::AddSlideGroup {
            show_id,
            name: "Bridge".to_string(),
            color: souffleur_domain::color::ColorRgba::new(168, 85, 247, 255),
            shortcut: Some('b'),
            initial_text: "Bridge line".to_string(),
        })
        .expect("add slide group");
    let show = match runtime.query(Query::GetShow { show_id }).unwrap() {
        QueryResponse::Show(s) => s,
        other => panic!("unexpected: {other:?}"),
    };
    let bridge_id = show
        .groups
        .values()
        .find(|g| g.name == "Bridge")
        .expect("bridge group")
        .id;
    runtime
        .execute(Command::SetGroupShortcut {
            show_id,
            group_id: bridge_id,
            shortcut: Some('r'),
        })
        .expect("set group shortcut");
    let show = match runtime.query(Query::GetShow { show_id }).unwrap() {
        QueryResponse::Show(s) => s,
        other => panic!("unexpected: {other:?}"),
    };
    assert_eq!(show.groups[&bridge_id].shortcut, Some('R'));

    // Import .txt and .pdf files into new shows.
    let txt_path = temp_dir.join("song.txt");
    std::fs::write(
        &txt_path,
        "[Verse 1]\nAmazing Grace\n\n[Chorus]\nHow sweet the sound",
    )
    .expect("write txt");
    runtime
        .execute(Command::ImportTextFile {
            path: txt_path.to_string_lossy().to_string(),
            title: "Amazing Grace".to_string(),
            category: "Song".to_string(),
        })
        .expect("import text file");

    let pdf_path = temp_dir.join("exported.pdf");
    runtime
        .execute(Command::ExportShowPdf {
            show_id,
            path: pdf_path.to_string_lossy().to_string(),
        })
        .expect("export pdf");
    runtime
        .execute(Command::ImportPdfShow {
            path: pdf_path.to_string_lossy().to_string(),
            title: "Imported PDF".to_string(),
        })
        .expect("import pdf show");

    let shows = match runtime.query(Query::ListShows { search: None }).unwrap() {
        QueryResponse::Shows(s) => s,
        other => panic!("unexpected: {other:?}"),
    };
    assert_eq!(shows.len(), 3);
    assert!(shows.iter().any(|s| s.title == "Amazing Grace"));
    assert!(shows.iter().any(|s| s.title == "Imported PDF"));

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn harness_custom_keybindings_and_multi_monitor_routing() {
    use souffleur_compositor::output::{MonitorBounds, MonitorInfo};
    use souffleur_storage::layout::{
        KeyBindingsConfig, MachineLocalState, OutputMonitorRouting, StoragePaths,
    };
    use souffleur_storage::store::StorageStore;
    use souffleur_ui::shortcuts::{
        resolve_group_jump_key, InputGuardState, KeyboardRouter, ShortcutAction,
    };

    let temp_dir = std::env::temp_dir().join(format!("souffleur_ui_cfg_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_dir);
    let paths = StoragePaths::new(temp_dir.join("portable"), temp_dir.join("local"));
    let store = StorageStore::new(paths.clone()).expect("init store");

    let mut bindings = KeyBindingsConfig {
        next_slide: "N".to_string(),
        previous_slide: "P".to_string(),
        clear_all: "F12".to_string(),
        clear_background: "F5".to_string(),
        ..Default::default()
    };
    bindings
        .section_jump_keys
        .insert("Chorus".to_string(), "H".to_string());

    let chorus_id = souffleur_core::ids::GroupId::new();
    let jump_key = resolve_group_jump_key("Chorus 1", None, &bindings).expect("chorus key");
    assert_eq!(jump_key, "H");
    let guard = InputGuardState::default();
    let group_bindings = vec![(jump_key, chorus_id)];

    assert_eq!(
        KeyboardRouter::route_with_bindings("N", false, guard, &bindings, &group_bindings),
        Some(ShortcutAction::Execute(Box::new(Command::NextSlide)))
    );
    assert_eq!(
        KeyboardRouter::route_with_bindings("F12", false, guard, &bindings, &group_bindings),
        Some(ShortcutAction::Execute(Box::new(Command::ClearAll)))
    );
    assert_eq!(
        KeyboardRouter::route_with_bindings("H", false, guard, &bindings, &group_bindings),
        Some(ShortcutAction::Execute(Box::new(Command::JumpToGroup {
            group_id: chorus_id
        })))
    );

    let mon2 = MonitorInfo {
        name: "DISPLAY2".to_string(),
        primary: false,
        bounds: MonitorBounds {
            x: 1920,
            y: 0,
            width: 1920,
            height: 1080,
            dpi_scale: 1.0,
        },
    };
    let (_, is_fullscreen) =
        souffleur_ui::app::resolve_output_viewport_spec("Audience", false, Some(&mon2), 1.0);
    assert!(is_fullscreen);
    let (_, is_windowed_fullscreen) =
        souffleur_ui::app::resolve_output_viewport_spec("Audience", false, None, 1.0);
    assert!(!is_windowed_fullscreen);

    let routing = OutputMonitorRouting {
        audience_monitor: Some("DISPLAY2".to_string()),
        broadcast_monitor: None,
        stage_monitor: Some("DISPLAY3".to_string()),
    };

    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        4_000,
    )));
    let rt = Arc::new(AppRuntime::with_storage(clock.clone(), store.clone()).expect("rt"));
    let mut app = OperatorApp::new(rt);
    let local = MachineLocalState {
        keybindings: bindings.clone(),
        output_routing: routing.clone(),
        ..Default::default()
    };
    app.attach_local_store(store, local);
    app.flush_local_state(None);

    let store2 = StorageStore::new(paths).expect("reopen store");
    let loaded = store2.load_machine_local().expect("load local state");
    assert_eq!(loaded.keybindings, bindings);
    assert_eq!(loaded.output_routing, routing);

    let _ = std::fs::remove_dir_all(&temp_dir);
}

#[test]
fn harness_opacity_stage_overflow_and_resizable_show_render() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        5_000,
    )));
    let runtime = Arc::new(AppRuntime::new(clock));
    let long_verse = "Very long lyrics line ".repeat(40);
    runtime
        .execute(Command::ImportPlainTextLyrics {
            title: "Overflow & Opacity Song".to_string(),
            category: "Worship".to_string(),
            text: format!(
                "[Verse 1]\n{long_verse}\n\n[Chorus]\nSecond long chorus line repeated many times"
            ),
        })
        .expect("import");
    let shows = match runtime.query(Query::ListShows { search: None }).unwrap() {
        QueryResponse::Shows(s) => s,
        other => panic!("unexpected: {other:?}"),
    };
    let show_id = shows[0].id;
    runtime
        .execute(Command::ActivateShow {
            show_id,
            layout_override: None,
            project_item_id: None,
        })
        .expect("activate");
    runtime
        .execute(Command::SendStageMessage {
            text: "This is a very long stage cue alert message for performers on stage".to_string(),
            flash: true,
        })
        .expect("stage msg");

    let show = match runtime.query(Query::GetShow { show_id }).unwrap() {
        QueryResponse::Show(s) => s,
        other => panic!("unexpected: {other:?}"),
    };
    let gid = show.resolve_layout(None)[0].group_id;
    let slide = &show.resolve_layout(None)[0].slide;
    let mut faded = slide.items[0].clone();
    faded.opacity = 0.25;
    runtime
        .execute(Command::UpdateSlideItem {
            show_id,
            group_id: gid,
            slide_id: slide.id,
            item: faded,
        })
        .expect("update opacity");

    let mut app = OperatorApp::new(runtime);
    let ctx = egui::Context::default();
    for theme in UiTheme::ALL {
        let p = theme.palette();
        assert_ne!(p.toolbar_bg, p.canvas_well_bg);
        assert_ne!(p.sidebar_bg, p.canvas_well_bg);
        assert_ne!(p.inspector_bg, p.canvas_well_bg);
        assert_ne!(p.drawer_bg, p.canvas_well_bg);
        app.theme = theme;
        for tab in [
            WorkspaceTab::Edit,
            WorkspaceTab::Show,
            WorkspaceTab::Stage,
            WorkspaceTab::Settings,
        ] {
            app.active_tab = tab;
            let out = ctx.run(egui::RawInput::default(), |ctx| app.render_ui(ctx));
            assert!(!out.shapes.is_empty());
        }
    }
}

#[test]
fn harness_leader_follower_slide_grouping_and_clear_group() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        6_000,
    )));
    let runtime = Arc::new(AppRuntime::new(clock));

    runtime
        .execute(Command::CreateShow {
            title: "Grouped Show".to_string(),
            category: "Song".to_string(),
        })
        .expect("create show");
    let show_id = match runtime.query(Query::ListShows { search: None }).unwrap() {
        QueryResponse::Shows(s) => s[0].id,
        other => panic!("unexpected: {other:?}"),
    };

    let fetch_slides = || match runtime.query(Query::GetShow { show_id }).unwrap() {
        QueryResponse::Show(s) => s.resolve_layout(None),
        other => panic!("unexpected: {other:?}"),
    };

    // 1. Blank show starts ungrouped; add 3 more ungrouped slides -> 4 ungrouped slides.
    let s1 = fetch_slides();
    assert_eq!(s1.len(), 1);
    assert!(!s1[0].is_group_leader);
    assert_eq!(s1[0].group_name, "");

    for text in ["Slide 2", "Slide 3", "Slide 4"] {
        runtime
            .execute(Command::AddSlide {
                show_id,
                group_id: s1[0].group_id,
                text: text.to_string(),
            })
            .expect("add slide");
    }
    let s = fetch_slides();
    assert_eq!(s.len(), 4);
    assert!(s
        .iter()
        .all(|r| !r.is_group_leader && r.group_name.is_empty()));

    // 2. Group slide 2 as Verse 1 -> slide 1 stays ungrouped; slides 2..4 become Verse 1.
    runtime
        .execute(Command::SetSlideGroup {
            show_id,
            group_id: s[1].group_id,
            slide_id: s[1].slide_id,
            name: "Verse 1".to_string(),
            color: souffleur_domain::color::ColorRgba::new(59, 130, 246, 255),
            shortcut: Some('V'),
        })
        .expect("group slide 2");
    let s = fetch_slides();
    assert!(!s[0].is_group_leader && s[0].group_name.is_empty());
    assert!(s[1].is_group_leader && s[1].group_name == "Verse 1");
    assert!(!s[2].is_group_leader && s[2].group_name == "Verse 1");
    assert!(!s[3].is_group_leader && s[3].group_name == "Verse 1");

    // 3. Group slide 3 (currently inheriting Verse 1) as Chorus -> slides 3 & 4 discard Verse 1.
    runtime
        .execute(Command::SetSlideGroup {
            show_id,
            group_id: s[2].group_id,
            slide_id: s[2].slide_id,
            name: "Chorus".to_string(),
            color: souffleur_domain::color::ColorRgba::new(220, 38, 38, 255),
            shortcut: Some('C'),
        })
        .expect("group slide 3");
    let s = fetch_slides();
    assert!(s[1].is_group_leader && s[1].group_name == "Verse 1");
    assert!(s[2].is_group_leader && s[2].group_name == "Chorus");
    assert!(!s[3].is_group_leader && s[3].group_name == "Chorus");

    // 4. Re-group leader slide 3 as Bridge -> slides 3 & 4 become Bridge; slide 2 stays Verse 1.
    runtime
        .execute(Command::SetSlideGroup {
            show_id,
            group_id: s[2].group_id,
            slide_id: s[2].slide_id,
            name: "Bridge".to_string(),
            color: souffleur_domain::color::ColorRgba::new(147, 51, 234, 255),
            shortcut: Some('B'),
        })
        .expect("regroup slide 3");
    let s = fetch_slides();
    assert!(s[1].is_group_leader && s[1].group_name == "Verse 1");
    assert!(s[2].is_group_leader && s[2].group_name == "Bridge");
    assert!(!s[3].is_group_leader && s[3].group_name == "Bridge");

    // 5. Clear group on leader slide 3 -> slides 3 & 4 flow back into Verse 1!
    runtime
        .execute(Command::ClearSlideGroup {
            show_id,
            group_id: s[2].group_id,
            slide_id: s[2].slide_id,
        })
        .expect("clear slide 3 group");
    let s = fetch_slides();
    assert!(s[1].is_group_leader && s[1].group_name == "Verse 1");
    assert!(!s[2].is_group_leader && s[2].group_name == "Verse 1");
    assert!(!s[3].is_group_leader && s[3].group_name == "Verse 1");

    // 6. Clear group on leader slide 2 -> slides 2..4 flow back into slide 1's ungrouped run!
    runtime
        .execute(Command::ClearSlideGroup {
            show_id,
            group_id: s[1].group_id,
            slide_id: s[1].slide_id,
        })
        .expect("clear slide 2 group");
    let s = fetch_slides();
    assert!(s
        .iter()
        .all(|r| !r.is_group_leader && r.group_name.is_empty()));

    // 7. Group slide 1 as Intro, then clear slide 1 -> all 4 slides ungrouped again.
    runtime
        .execute(Command::SetSlideGroup {
            show_id,
            group_id: s[0].group_id,
            slide_id: s[0].slide_id,
            name: "Intro".to_string(),
            color: souffleur_domain::color::ColorRgba::new(16, 185, 129, 255),
            shortcut: Some('I'),
        })
        .expect("group slide 1");
    let s = fetch_slides();
    assert!(s[0].is_group_leader && s[0].group_name == "Intro");
    assert!(!s[3].is_group_leader && s[3].group_name == "Intro");

    runtime
        .execute(Command::ClearSlideGroup {
            show_id,
            group_id: s[0].group_id,
            slide_id: s[0].slide_id,
        })
        .expect("clear slide 1");
    let s = fetch_slides();
    assert!(s
        .iter()
        .all(|r| !r.is_group_leader && r.group_name.is_empty()));

    // 8. Undo restores Intro on slide 1, Redo clears it again.
    runtime.execute(Command::Undo).expect("undo");
    let s = fetch_slides();
    assert!(s[0].is_group_leader && s[0].group_name == "Intro");
    runtime.execute(Command::Redo).expect("redo");
    let s = fetch_slides();
    assert!(s
        .iter()
        .all(|r| !r.is_group_leader && r.group_name.is_empty()));
}

#[test]
fn harness_show_multi_select_clipboard_delete_and_edit_shortcuts() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        7_000,
    )));
    let runtime = Arc::new(AppRuntime::new(clock));

    runtime
        .execute(Command::CreateShow {
            title: "Multi Select Show".to_string(),
            category: "Song".to_string(),
        })
        .expect("create show");
    let show_id = match runtime.query(Query::ListShows { search: None }).unwrap() {
        QueryResponse::Shows(s) => s[0].id,
        other => panic!("unexpected: {other:?}"),
    };
    let s0 = match runtime.query(Query::GetShow { show_id }).unwrap() {
        QueryResponse::Show(s) => s.resolve_layout(None),
        other => panic!("unexpected: {other:?}"),
    };
    for txt in ["Slide Two", "Slide Three"] {
        runtime
            .execute(Command::AddSlide {
                show_id,
                group_id: s0[0].group_id,
                text: txt.to_string(),
            })
            .expect("add slide");
    }
    runtime
        .execute(Command::ActivateShow {
            show_id,
            layout_override: None,
            project_item_id: None,
        })
        .expect("activate show");

    let mut app = OperatorApp::new(runtime.clone());
    app.active_tab = WorkspaceTab::Show;
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| app.render_ui(ctx));

    let slides = app
        .active_show
        .as_ref()
        .expect("active show")
        .resolve_layout(None);
    assert_eq!(slides.len(), 3);
    assert_eq!(
        app.live_state.as_ref().and_then(|l| l.current_slide_index),
        Some(0)
    );

    // 1. Separate active vs selected: select slides 1 & 2 while slide 0 stays live.
    app.show_ws.selected_slide_ids = vec![slides[1].slide_id, slides[2].slide_id];
    assert_eq!(
        app.live_state.as_ref().and_then(|l| l.current_slide_index),
        Some(0)
    );

    // 2. Ctrl+C and Ctrl+V multi-copy and multi-paste 2 slides atomically.
    let mut copy_in = egui::RawInput::default();
    copy_in.events.push(egui::Event::Key {
        key: egui::Key::C,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::CTRL,
    });
    let _ = ctx.run(copy_in, |ctx| app.render_ui(ctx));
    assert_eq!(app.slide_clipboard.len(), 2);

    let mut paste_in = egui::RawInput::default();
    paste_in.events.push(egui::Event::Key {
        key: egui::Key::V,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::CTRL,
    });
    let _ = ctx.run(paste_in, |ctx| app.render_ui(ctx));
    let after_paste = app
        .active_show
        .as_ref()
        .expect("active show")
        .resolve_layout(None);
    assert_eq!(after_paste.len(), 5);
    assert_eq!(app.show_ws.selected_slide_ids.len(), 2);
    assert_eq!(
        app.live_state.as_ref().and_then(|l| l.current_slide_index),
        Some(0)
    );

    // 3. Delete removes the 2 selected pasted slides in one atomic step.
    let mut del_in = egui::RawInput::default();
    del_in.events.push(egui::Event::Key {
        key: egui::Key::Delete,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    let _ = ctx.run(del_in, |ctx| app.render_ui(ctx));
    let after_del = app
        .active_show
        .as_ref()
        .expect("active show")
        .resolve_layout(None);
    assert_eq!(after_del.len(), 3);

    // 4. Edit mode: Delete removes selected text box item, and Ctrl+S switches to Show mode.
    app.active_tab = WorkspaceTab::Edit;
    let first_slide = &after_del[0];
    let item_id = first_slide.slide.items[0].id;
    app.edit_ws.selected_slide_id = Some(first_slide.slide_id);
    app.edit_ws.selected_item_id = Some(item_id);
    let _ = ctx.run(egui::RawInput::default(), |ctx| app.render_ui(ctx));

    let mut del_item_in = egui::RawInput::default();
    del_item_in.events.push(egui::Event::Key {
        key: egui::Key::Delete,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    let _ = ctx.run(del_item_in, |ctx| app.render_ui(ctx));
    let after_item_del = app
        .active_show
        .as_ref()
        .expect("active show")
        .resolve_layout(None);
    assert!(after_item_del[0].slide.items.is_empty());

    app.edit_ws.editing_item_id = Some(item_id);
    let mut ctrl_s_in = egui::RawInput::default();
    ctrl_s_in.events.push(egui::Event::Key {
        key: egui::Key::S,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::CTRL,
    });
    let _ = ctx.run(ctrl_s_in, |ctx| app.render_ui(ctx));
    assert_eq!(app.active_tab, WorkspaceTab::Show);
    assert_eq!(app.edit_ws.editing_item_id, None);
}

#[test]
fn harness_unlink_linked_group_occurrence_renames_incrementally() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        8_000,
    )));
    let runtime = Arc::new(AppRuntime::new(clock));

    runtime
        .execute(Command::ImportPlainTextLyrics {
            title: "Linked Song".to_string(),
            category: "Hymn".to_string(),
            text: "[Verse 1]\nLine one\n\n[Chorus]\nRepeat me\n\n[Verse 1]\nLine one\n\n[Chorus]\nRepeat me\n\n[Chorus]\nRepeat me".to_string(),
        })
        .expect("import lyrics");
    let show_id = match runtime.query(Query::ListShows { search: None }).unwrap() {
        QueryResponse::Shows(s) => s[0].id,
        other => panic!("unexpected: {other:?}"),
    };

    let fetch = || match runtime.query(Query::GetShow { show_id }).unwrap() {
        QueryResponse::Show(s) => s,
        other => panic!("unexpected: {other:?}"),
    };

    // Initially Verse 1 appears at occ 0 & 2 (linked), Chorus appears at occ 1, 3, 4 (linked).
    let s0 = fetch();
    let r0 = s0.resolve_layout(None);
    assert_eq!(r0.len(), 5);
    assert_eq!(r0[1].group_id, r0[3].group_id);
    assert_eq!(r0[3].group_id, r0[4].group_id);
    assert_eq!(r0[0].group_id, r0[2].group_id);
    assert_eq!(
        s0.preview_unlinked_group_name(r0[1].group_id).as_deref(),
        Some("Chorus 2")
    );
    assert_eq!(
        s0.preview_unlinked_group_name(r0[0].group_id).as_deref(),
        Some("Verse 2")
    );

    // Unlink 2nd Chorus (occurrence_index 3) -> becomes "Chorus 2" with fresh IDs.
    runtime
        .execute(Command::UnlinkGroupOccurrence {
            show_id,
            layout_id: None,
            occurrence_index: 3,
        })
        .expect("unlink 2nd chorus");
    let s1 = fetch();
    let r1 = s1.resolve_layout(None);
    assert_eq!(r1[3].group_name, "Chorus 2");
    assert_ne!(r1[3].group_id, r1[1].group_id);
    assert_ne!(r1[3].slide_id, r1[1].slide_id);
    assert_ne!(r1[3].slide.items[0].id, r1[1].slide.items[0].id);
    // 1st and 3rd Chorus remain linked to each other.
    assert_eq!(r1[1].group_id, r1[4].group_id);

    // Unlink 3rd Chorus (occurrence_index 4) -> becomes "Chorus 3".
    runtime
        .execute(Command::UnlinkGroupOccurrence {
            show_id,
            layout_id: None,
            occurrence_index: 4,
        })
        .expect("unlink 3rd chorus");
    let s2 = fetch();
    let r2 = s2.resolve_layout(None);
    assert_eq!(r2[4].group_name, "Chorus 3");
    assert_eq!(s2.preview_unlinked_group_name(r2[1].group_id), None);

    // Unlinking the now-unlinked 1st Chorus fails cleanly.
    assert!(runtime
        .execute(Command::UnlinkGroupOccurrence {
            show_id,
            layout_id: None,
            occurrence_index: 1,
        })
        .is_err());

    // Unlink 2nd Verse 1 (occurrence_index 2) -> becomes "Verse 2" (n+1).
    runtime
        .execute(Command::UnlinkGroupOccurrence {
            show_id,
            layout_id: None,
            occurrence_index: 2,
        })
        .expect("unlink 2nd verse 1");
    let s3 = fetch();
    let r3 = s3.resolve_layout(None);
    assert_eq!(r3[2].group_name, "Verse 2");

    // Undo / Redo restores and reapplies unlink cleanly.
    runtime.execute(Command::Undo).expect("undo");
    assert_eq!(fetch().resolve_layout(None)[2].group_name, "Verse 1");
    runtime.execute(Command::Redo).expect("redo");
    assert_eq!(fetch().resolve_layout(None)[2].group_name, "Verse 2");
}

#[test]
fn harness_show_slide_context_hotkey_change_and_jump() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        9_000,
    )));
    let runtime = Arc::new(AppRuntime::new(clock));

    runtime
        .execute(Command::CreateShow {
            title: "Hotkey Song".to_string(),
            category: "Song".to_string(),
        })
        .expect("create show");
    let show_id = match runtime.query(Query::ListShows { search: None }).unwrap() {
        QueryResponse::Shows(s) => s[0].id,
        other => panic!("unexpected: {other:?}"),
    };
    let s0 = match runtime.query(Query::GetShow { show_id }).unwrap() {
        QueryResponse::Show(s) => s.resolve_layout(None),
        other => panic!("unexpected: {other:?}"),
    };
    for txt in ["Slide Two", "Slide Three"] {
        runtime
            .execute(Command::AddSlide {
                show_id,
                group_id: s0[0].group_id,
                text: txt.to_string(),
            })
            .expect("add slide");
    }
    runtime
        .execute(Command::ActivateShow {
            show_id,
            layout_override: None,
            project_item_id: None,
        })
        .expect("activate show");

    let mut app = OperatorApp::new(runtime.clone());
    app.active_tab = WorkspaceTab::Show;
    let ctx = egui::Context::default();
    let _ = ctx.run(egui::RawInput::default(), |ctx| app.render_ui(ctx));

    let slides = app
        .active_show
        .as_ref()
        .expect("active show")
        .resolve_layout(None);
    assert_eq!(slides.len(), 3);

    // 1. Assign hotkey 'A' to slide 2 (a non-leader slide) and verify 'A' jumps to index 1.
    app.dispatch(Command::SetSlideHotkey {
        show_id,
        group_id: slides[1].group_id,
        slide_id: slides[1].slide_id,
        hotkey: Some('a'),
    });
    assert!(app.handle_shortcut_key_name("A", false, false));
    assert_eq!(
        app.live_state.as_ref().and_then(|l| l.current_slide_index),
        Some(1)
    );

    // 2. Capture hotkey '3' for slide 3 via Change Hotkey capture dialog.
    app.show_ws.hotkey_capture = Some(souffleur_ui::ws_show::HotkeyCaptureState {
        show_id,
        group_id: slides[2].group_id,
        slide_id: slides[2].slide_id,
        slide_number: 3,
        current_hotkey: None,
    });
    let mut key3_in = egui::RawInput::default();
    key3_in.events.push(egui::Event::Key {
        key: egui::Key::Num3,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    let _ = ctx.run(key3_in, |ctx| app.render_ui(ctx));
    assert!(app.show_ws.hotkey_capture.is_none());

    let updated = app
        .active_show
        .as_ref()
        .expect("active show")
        .resolve_layout(None);
    assert_eq!(updated[2].slide.hotkey, Some('3'));
    assert!(app.handle_shortcut_key_name("3", false, false));
    assert_eq!(
        app.live_state.as_ref().and_then(|l| l.current_slide_index),
        Some(2)
    );

    // 3. Clearing slide 3's hotkey stops '3' from jumping.
    app.dispatch(Command::SetSlideHotkey {
        show_id,
        group_id: slides[2].group_id,
        slide_id: slides[2].slide_id,
        hotkey: None,
    });
    assert!(!app.handle_shortcut_key_name("3", false, false));
}
