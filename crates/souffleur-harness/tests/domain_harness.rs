//! Real-runtime userspace harnesses for Phase 1 (`core-domain`).

use std::collections::BTreeMap;
use std::sync::Arc;

use souffleur_app::AppRuntime;
use souffleur_control::{Command, ControlSurface, LayerKind, Query, QueryResponse};
use souffleur_core::clock::{ManualMonotonicClock, MonotonicInstant};
use souffleur_core::i18n::LogicalAlignment;
use souffleur_core::ids::{GroupId, ItemId, LayoutId, OverlayId, TemplateId, TimerId};
use souffleur_domain::color::{ColorRgba, CropInsets, Rect};
use souffleur_domain::item::{
    DigitalClockItem, MediaFitMode, MediaItem, RichTextItem, RichTextStyle, ShapeItem, ShapeKind,
    ShapeStroke, SlideItem, SlideItemKind, TimerItem, TimerMode,
};
use souffleur_domain::overlay::Overlay;
use souffleur_domain::project::ProjectItemKind;
use souffleur_domain::show::{
    Layout, LayoutEntry, LayoutSlideAttachment, Show, Slide, SlideGroup, TransitionKind,
    TransitionOverride,
};
use souffleur_domain::template::{apply_template_to_show, Template};
use souffleur_domain::DomainError;

#[test]
fn harness_projects_folders_and_played_state() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        1_000_000,
    )));
    let runtime = AppRuntime::new(clock);

    runtime
        .execute(Command::CreateFolder {
            name: "Sunday Services".to_string(),
            parent_id: None,
        })
        .expect("create root folder");

    let (root_id, child_id, show_id, project_id, show_item_id) = runtime
        .with_document_mut(|doc| {
            let root_id = *doc.folders.keys().next().expect("root folder");
            let child = doc
                .create_folder("2026", Some(root_id))
                .expect("create child folder");
            // Circular nesting must be rejected.
            let err = doc
                .move_folder(root_id, Some(child.id))
                .expect_err("circular hierarchy rejected");
            assert!(matches!(err, DomainError::InvalidHierarchy(_)));

            let show = doc
                .create_show("Opening Song", "Worship", 1)
                .expect("create show");
            let project = doc
                .create_project("Morning Service", Some(child.id))
                .expect("create project");

            let show_item = doc
                .add_project_item(
                    project.id,
                    ProjectItemKind::Show {
                        show_id: show.id,
                        layout_override: None,
                    },
                )
                .expect("add show item");
            doc.add_project_item(
                project.id,
                ProjectItemKind::Section {
                    label: "Worship".to_string(),
                    color: ColorRgba::from_hex("#3B82F6").expect("valid hex"),
                },
            )
            .expect("add section");
            doc.add_project_item(
                project.id,
                ProjectItemKind::Media {
                    path: "media/loop.mp4".to_string(),
                    name: "Loop".to_string(),
                    is_video: true,
                },
            )
            .expect("add media");
            doc.add_project_item(
                project.id,
                ProjectItemKind::Audio {
                    path: "audio/pad.wav".to_string(),
                    name: "Pad".to_string(),
                },
            )
            .expect("add audio");
            doc.add_project_item(
                project.id,
                ProjectItemKind::Pdf {
                    path: "docs/notes.pdf".to_string(),
                    name: "Notes".to_string(),
                },
            )
            .expect("add pdf");

            (root_id, child.id, show.id, project.id, show_item.id)
        })
        .expect("document access");

    assert_ne!(root_id, child_id);

    runtime
        .execute(Command::ActivateShow {
            show_id,
            layout_override: None,
            project_item_id: Some(show_item_id),
        })
        .expect("activate show");

    match runtime.query(Query::GetPlayedItems).expect("played items") {
        QueryResponse::PlayedItems(items) => {
            assert_eq!(items, vec![show_item_id]);
        }
        other => panic!("unexpected response: {other:?}"),
    }

    match runtime.query(Query::ListProjects).expect("list projects") {
        QueryResponse::Projects(projects) => {
            assert_eq!(projects.len(), 1);
            assert_eq!(projects[0].id, project_id);
            assert_eq!(projects[0].items.len(), 5);
        }
        other => panic!("unexpected response: {other:?}"),
    }
}

#[test]
fn harness_shows_groups_layouts_and_attachments() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        2_000_000,
    )));
    let runtime = AppRuntime::new(clock);

    let verse_group_id = GroupId::new();
    let chorus_group_id = GroupId::new();
    let custom_layout_id = LayoutId::new();

    let verse_parent = Slide::with_text("Verse line 1");
    let verse_child = Slide::with_text("Verse line 2 (skipped)");
    let chorus_parent = Slide::with_text("Chorus refrain");

    let verse_child_id = verse_child.id;
    let chorus_parent_id = chorus_parent.id;
    let chorus_item_id = chorus_parent.items[0].id;

    let mut groups = BTreeMap::new();
    groups.insert(
        verse_group_id,
        SlideGroup {
            id: verse_group_id,
            name: "Verse 1".to_string(),
            color: ColorRgba::new(59, 130, 246, 255),
            shortcut: Some('V'),
            global_group_id: None,
            parent_slide: verse_parent,
            child_slides: vec![verse_child],
        },
    );
    groups.insert(
        chorus_group_id,
        SlideGroup {
            id: chorus_group_id,
            name: "Chorus".to_string(),
            color: ColorRgba::new(239, 68, 68, 255),
            shortcut: Some('C'),
            global_group_id: None,
            parent_slide: chorus_parent,
            child_slides: Vec::new(),
        },
    );

    let mut verse_attachments = BTreeMap::new();
    verse_attachments.insert(
        verse_child_id,
        LayoutSlideAttachment {
            disabled: true,
            ..LayoutSlideAttachment::default()
        },
    );

    let mut chorus_attachments = BTreeMap::new();
    chorus_attachments.insert(
        chorus_parent_id,
        LayoutSlideAttachment {
            background_media: Some("bg/stars.mp4".to_string()),
            overlay_id: None,
            audio_track: Some("audio/click.wav".to_string()),
            transition_override: Some(TransitionOverride {
                kind: TransitionKind::Crossfade,
                duration_ms: 600,
            }),
            disabled: false,
        },
    );

    // Arrangement: Verse -> Chorus -> Verse -> Chorus (reuses groups without duplicating text).
    let layout = Layout {
        id: custom_layout_id,
        name: "Sunday Arrangement".to_string(),
        entries: vec![
            LayoutEntry {
                group_id: verse_group_id,
                slide_attachments: verse_attachments,
            },
            LayoutEntry {
                group_id: chorus_group_id,
                slide_attachments: chorus_attachments,
            },
            LayoutEntry {
                group_id: verse_group_id,
                slide_attachments: BTreeMap::new(),
            },
            LayoutEntry {
                group_id: chorus_group_id,
                slide_attachments: BTreeMap::new(),
            },
        ],
    };

    let mut layouts = BTreeMap::new();
    layouts.insert(custom_layout_id, layout);

    let mut show = Show::new("Amazing Grace", "Hymn", 2);
    show.groups = groups;
    show.layouts = layouts;
    show.active_layout_id = custom_layout_id;
    let show_id = show.id;

    runtime
        .with_document_mut(|doc| {
            doc.shows.insert(show_id, show);
        })
        .expect("insert show");

    // Edit Chorus once and verify both Chorus occurrences reflect the edit.
    runtime
        .execute(Command::UpdateSlideText {
            show_id,
            group_id: chorus_group_id,
            slide_id: chorus_parent_id,
            item_id: chorus_item_id,
            text: "Updated Chorus Refrain".to_string(),
        })
        .expect("update chorus text");

    let resolved = match runtime.query(Query::GetShow { show_id }).expect("get show") {
        QueryResponse::Show(s) => s.resolve_layout(None),
        other => panic!("unexpected response: {other:?}"),
    };
    // Occurrence 0 (Verse): 1 enabled slide; Occurrence 1 (Chorus): 1; Occurrence 2 (Verse): 2; Occurrence 3 (Chorus): 1 -> 5 total.
    assert_eq!(resolved.len(), 5);
    assert_eq!(
        resolved[1].attachment.background_media.as_deref(),
        Some("bg/stars.mp4")
    );
    match (
        &resolved[1].slide.items[0].kind,
        &resolved[4].slide.items[0].kind,
    ) {
        (SlideItemKind::RichText(a), SlideItemKind::RichText(b)) => {
            assert_eq!(a.text, "Updated Chorus Refrain");
            assert_eq!(b.text, "Updated Chorus Refrain");
        }
        _ => panic!("expected RichText items"),
    }

    runtime
        .execute(Command::ActivateShow {
            show_id,
            layout_override: None,
            project_item_id: None,
        })
        .expect("activate show");
    runtime
        .execute(Command::JumpToGroup {
            group_id: chorus_group_id,
        })
        .expect("jump to chorus");
    match runtime.query(Query::GetLiveState).expect("live state") {
        QueryResponse::LiveState(state) => assert_eq!(state.current_slide_index, Some(1)),
        other => panic!("unexpected response: {other:?}"),
    }
}

#[test]
fn harness_slide_items_shrink_to_fit_and_templates() {
    let long_text = RichTextItem {
        text: "Line one with many words\nLine two with many words\nLine three with many words\nLine four with many words".to_string(),
        style: RichTextStyle {
            font_size: 72.0,
            min_font_size: 16.0,
            shrink_to_fit: true,
            ..RichTextStyle::default()
        },
    };
    let effective = long_text.compute_effective_font_size(320.0, 140.0);
    assert!((16.0..72.0).contains(&effective));

    let mut show = Show::new("Template Test", "General", 10);
    let group_id = *show.groups.keys().next().expect("default group");
    {
        let slide = &mut show.groups.get_mut(&group_id).expect("group").parent_slide;
        slide.items.push(SlideItem {
            id: ItemId::new(),
            bounds: Rect::new(0.0, 0.0, 1920.0, 1080.0),
            z_index: -1,
            opacity: 1.0,
            template_decorative: false,
            kind: SlideItemKind::Media(MediaItem {
                source_path: "img/bg.png".to_string(),
                is_video: false,
                fit_mode: MediaFitMode::Cover,
                crop: CropInsets::default(),
                loop_playback: false,
                muted: true,
                volume: 1.0,
            }),
        });
        slide.items.push(SlideItem {
            id: ItemId::new(),
            bounds: Rect::new(20.0, 20.0, 200.0, 60.0),
            z_index: 2,
            opacity: 1.0,
            template_decorative: false,
            kind: SlideItemKind::Timer(TimerItem {
                timer_id: TimerId::new(),
                mode: TimerMode::Countdown { duration_secs: 300 },
                format: "MM:SS".to_string(),
                style: RichTextStyle::default(),
            }),
        });
        slide.items.push(SlideItem {
            id: ItemId::new(),
            bounds: Rect::new(1600.0, 20.0, 280.0, 60.0),
            z_index: 2,
            opacity: 1.0,
            template_decorative: false,
            kind: SlideItemKind::Clock(DigitalClockItem {
                format_24h: true,
                show_seconds: false,
                style: RichTextStyle::default(),
            }),
        });
    }

    let make_deco = || SlideItem {
        id: ItemId::new(),
        bounds: Rect::new(0.0, 880.0, 1920.0, 200.0),
        z_index: -1,
        opacity: 0.85,
        template_decorative: true,
        kind: SlideItemKind::Shape(ShapeItem {
            shape: ShapeKind::Rectangle { corner_radius: 8.0 },
            fill: ColorRgba::new(15, 23, 42, 220),
            stroke: Some(ShapeStroke {
                color: ColorRgba::WHITE,
                width: 2.0,
            }),
        }),
    };

    let template_a = Template {
        id: TemplateId::new(),
        name: "Lower Third A".to_string(),
        text_style: RichTextStyle {
            font_size: 48.0,
            alignment: LogicalAlignment::Start,
            ..RichTextStyle::default()
        },
        text_bounds: Some(Rect::new(80.0, 900.0, 1760.0, 160.0)),
        decorative_items: vec![make_deco(), make_deco()],
    };
    let template_b = Template {
        id: TemplateId::new(),
        name: "Full Screen B".to_string(),
        text_style: RichTextStyle {
            font_size: 64.0,
            alignment: LogicalAlignment::Center,
            ..RichTextStyle::default()
        },
        text_bounds: None,
        decorative_items: vec![make_deco()],
    };

    apply_template_to_show(&mut show, &template_a);
    let slide_after_a = &show.groups[&group_id].parent_slide;
    assert_eq!(
        slide_after_a
            .items
            .iter()
            .filter(|i| i.template_decorative)
            .count(),
        2
    );

    apply_template_to_show(&mut show, &template_b);
    let slide_after_b = &show.groups[&group_id].parent_slide;
    assert_eq!(
        slide_after_b
            .items
            .iter()
            .filter(|i| i.template_decorative)
            .count(),
        1
    );
    match &slide_after_b.items[0].kind {
        SlideItemKind::RichText(rt) => {
            assert_eq!(rt.text, "Template Test");
            assert_eq!(rt.style.font_size, 64.0);
        }
        other => panic!("expected RichText, got {other:?}"),
    }
}

#[test]
fn harness_locked_overlays_survive_clear_overlays() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(0)));
    let runtime = AppRuntime::new(clock);

    let unlocked_id = OverlayId::new();
    let locked_id = OverlayId::new();

    runtime
        .execute(Command::UpsertOverlay {
            overlay: Overlay {
                id: unlocked_id,
                name: "Announcement".to_string(),
                locked: false,
                items: Vec::new(),
            },
        })
        .expect("upsert unlocked overlay");
    runtime
        .execute(Command::UpsertOverlay {
            overlay: Overlay {
                id: locked_id,
                name: "Corner Logo".to_string(),
                locked: true,
                items: Vec::new(),
            },
        })
        .expect("upsert locked overlay");

    runtime
        .execute(Command::TriggerOverlay {
            overlay_id: unlocked_id,
        })
        .expect("trigger unlocked");
    runtime
        .execute(Command::TriggerOverlay {
            overlay_id: locked_id,
        })
        .expect("trigger locked");

    runtime
        .execute(Command::ClearLayer {
            layer: LayerKind::Overlays,
        })
        .expect("clear unlocked overlays");

    match runtime.query(Query::GetLiveState).expect("live state") {
        QueryResponse::LiveState(state) => {
            assert!(state.overlays.active);
            assert_eq!(state.active_overlay_ids, vec![locked_id]);
        }
        other => panic!("unexpected response: {other:?}"),
    }

    runtime.execute(Command::ClearAll).expect("clear all");
    match runtime.query(Query::GetLiveState).expect("live state") {
        QueryResponse::LiveState(state) => {
            assert!(!state.overlays.active);
            assert!(state.active_overlay_ids.is_empty());
        }
        other => panic!("unexpected response: {other:?}"),
    }
}

#[test]
fn harness_undo_redo_across_domain_edits() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(0)));
    let runtime = AppRuntime::new(clock);

    runtime
        .execute(Command::CreateShow {
            title: "Original Title".to_string(),
            category: "Worship".to_string(),
        })
        .expect("create show");

    let (show_id, group_id, slide_id, item_id) = match runtime
        .query(Query::ListShows { search: None })
        .expect("list shows")
    {
        QueryResponse::Shows(list) => {
            let sid = list[0].id;
            match runtime
                .query(Query::GetShow { show_id: sid })
                .expect("get show")
            {
                QueryResponse::Show(show) => {
                    let gid = *show.groups.keys().next().expect("group");
                    let slide = &show.groups[&gid].parent_slide;
                    (sid, gid, slide.id, slide.items[0].id)
                }
                _ => unreachable!(),
            }
        }
        _ => unreachable!(),
    };

    runtime
        .execute(Command::UpdateSlideText {
            show_id,
            group_id,
            slide_id,
            item_id,
            text: "Edited Lyrics".to_string(),
        })
        .expect("edit slide text");
    runtime
        .execute(Command::DeleteShow { show_id })
        .expect("delete show");

    // Undo delete -> show returns with "Edited Lyrics".
    runtime.execute(Command::Undo).expect("undo delete");
    match runtime.query(Query::GetShow { show_id }).expect("get show") {
        QueryResponse::Show(show) => match &show.groups[&group_id].parent_slide.items[0].kind {
            SlideItemKind::RichText(rt) => assert_eq!(rt.text, "Edited Lyrics"),
            _ => panic!("expected RichText"),
        },
        other => panic!("unexpected response: {other:?}"),
    }

    // Undo edit -> text reverts to "Original Title".
    runtime.execute(Command::Undo).expect("undo edit");
    match runtime.query(Query::GetShow { show_id }).expect("get show") {
        QueryResponse::Show(show) => match &show.groups[&group_id].parent_slide.items[0].kind {
            SlideItemKind::RichText(rt) => assert_eq!(rt.text, "Original Title"),
            _ => panic!("expected RichText"),
        },
        other => panic!("unexpected response: {other:?}"),
    }

    // Redo edit -> text becomes "Edited Lyrics" again.
    runtime.execute(Command::Redo).expect("redo edit");
    match runtime.query(Query::GetShow { show_id }).expect("get show") {
        QueryResponse::Show(show) => match &show.groups[&group_id].parent_slide.items[0].kind {
            SlideItemKind::RichText(rt) => assert_eq!(rt.text, "Edited Lyrics"),
            _ => panic!("expected RichText"),
        },
        other => panic!("unexpected response: {other:?}"),
    }
}
