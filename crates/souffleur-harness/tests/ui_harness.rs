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
