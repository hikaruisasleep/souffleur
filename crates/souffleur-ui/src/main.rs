//! Native Windows desktop entry point for the souffleur operator UI.

use std::sync::Arc;

use souffleur_app::AppRuntime;
use souffleur_control::{Command, ControlSurface, Query, QueryResponse};
use souffleur_core::clock::SystemMonotonicClock;
use souffleur_core::ids::{ItemId, OverlayId, TemplateId};
use souffleur_domain::color::{ColorRgba, Rect};
use souffleur_domain::item::{
    RichTextItem, RichTextStyle, ShapeItem, ShapeKind, SlideItem, SlideItemKind,
};
use souffleur_domain::overlay::Overlay;
use souffleur_domain::project::ProjectItemKind;
use souffleur_domain::template::Template;
use souffleur_storage::layout::StoragePaths;
use souffleur_storage::store::StorageStore;
use souffleur_ui::workspaces::UiTheme;
use souffleur_ui::OperatorApp;

fn seed_starter_workspace(runtime: &AppRuntime) {
    let _ = runtime.execute(Command::CreateFolder {
        name: "Services".to_string(),
        parent_id: None,
    });
    let _ = runtime.execute(Command::ImportPlainTextLyrics {
        title: "Amazing Grace".to_string(),
        category: "Hymn".to_string(),
        text: "[Verse 1]\nAmazing grace, how sweet the sound\nThat saved a wretch like me\n\n[Chorus]\nMy chains are gone, I've been set free\nMy God, my Savior has ransomed me\n\n[Verse 2]\n'Twas grace that taught my heart to fear\nAnd grace my fears relieved\n\n[Chorus]\nMy chains are gone, I've been set free\nMy God, my Savior has ransomed me"
            .to_string(),
    });
    let _ = runtime.execute(Command::ImportPlainTextLyrics {
        title: "Welcome & Announcements".to_string(),
        category: "Service".to_string(),
        text: "[Intro]\nWelcome to Sunday Morning Service\n\n[Tag]\nPlease silence your phones"
            .to_string(),
    });

    let _ = runtime.execute(Command::UpsertTemplate {
        template: Template {
            id: TemplateId::new(),
            name: "Full Screen Bold".to_string(),
            text_style: RichTextStyle {
                font_size: 76.0,
                color: ColorRgba::WHITE,
                ..RichTextStyle::default()
            },
            text_bounds: None,
            decorative_items: Vec::new(),
        },
    });

    let _ = runtime.execute(Command::UpsertOverlay {
        overlay: Overlay {
            id: OverlayId::new(),
            name: "Announcement Banner".to_string(),
            locked: false,
            items: vec![
                SlideItem {
                    id: ItemId::new(),
                    bounds: Rect::new(80.0, 900.0, 1760.0, 110.0),
                    z_index: 10,
                    opacity: 0.92,
                    template_decorative: false,
                    kind: SlideItemKind::Shape(ShapeItem {
                        shape: ShapeKind::Rectangle {
                            corner_radius: 10.0,
                        },
                        fill: ColorRgba::new(30, 64, 175, 235),
                        stroke: None,
                    }),
                },
                SlideItem {
                    id: ItemId::new(),
                    bounds: Rect::new(110.0, 912.0, 1700.0, 86.0),
                    z_index: 11,
                    opacity: 1.0,
                    template_decorative: false,
                    kind: SlideItemKind::RichText(RichTextItem {
                        text: "Community Lunch after the service in the Fellowship Hall"
                            .to_string(),
                        style: RichTextStyle {
                            font_size: 38.0,
                            ..RichTextStyle::default()
                        },
                    }),
                },
            ],
        },
    });
    let _ = runtime.execute(Command::UpsertOverlay {
        overlay: Overlay {
            id: OverlayId::new(),
            name: "Corner Watermark".to_string(),
            locked: true,
            items: vec![SlideItem {
                id: ItemId::new(),
                bounds: Rect::new(1640.0, 36.0, 240.0, 56.0),
                z_index: 20,
                opacity: 0.8,
                template_decorative: false,
                kind: SlideItemKind::Shape(ShapeItem {
                    shape: ShapeKind::Rectangle { corner_radius: 8.0 },
                    fill: ColorRgba::new(245, 158, 11, 200),
                    stroke: None,
                }),
            }],
        },
    });

    if let Ok(QueryResponse::Shows(shows)) = runtime.query(Query::ListShows { search: None }) {
        let _ = runtime.execute(Command::CreateProject {
            name: "Sunday Morning".to_string(),
            folder_id: None,
        });
        if let Ok(QueryResponse::Projects(projects)) = runtime.query(Query::ListProjects) {
            if let Some(proj) = projects.first() {
                let _ = runtime.execute(Command::AddProjectItem {
                    project_id: proj.id,
                    item: ProjectItemKind::Section {
                        label: "Pre-Service & Welcome".to_string(),
                        color: ColorRgba::new(16, 185, 129, 255),
                    },
                });
                for s in &shows {
                    let _ = runtime.execute(Command::AddProjectItem {
                        project_id: proj.id,
                        item: ProjectItemKind::Show {
                            show_id: s.id,
                            layout_override: None,
                        },
                    });
                }
            }
        }
        if let Some(first_show) = shows.first() {
            let _ = runtime.execute(Command::ActivateShow {
                show_id: first_show.id,
                layout_override: None,
                project_item_id: None,
            });
        }
    }
    let _ = runtime.execute(Command::SetBackgroundColor {
        color: ColorRgba::new(15, 23, 42, 255),
        label: "Deep Navy".to_string(),
    });
}

fn main() -> eframe::Result<()> {
    let clock = Arc::new(SystemMonotonicClock::new());
    let paths = StoragePaths::default_app_paths();
    let store = StorageStore::new(paths).ok();
    let mut local_state = store
        .as_ref()
        .and_then(|s| s.load_machine_local().ok())
        .unwrap_or_default();

    let runtime = match store.clone() {
        Some(s) => Arc::new(
            AppRuntime::with_storage(clock.clone(), s).unwrap_or_else(|_| AppRuntime::new(clock)),
        ),
        None => Arc::new(AppRuntime::new(clock)),
    };

    if let Ok(QueryResponse::Shows(shows)) = runtime.query(Query::ListShows { search: None }) {
        if shows.is_empty() {
            seed_starter_workspace(&runtime);
        } else if let Some(first) = shows.first() {
            let _ = runtime.execute(Command::ActivateShow {
                show_id: first.id,
                layout_override: None,
                project_item_id: None,
            });
        }
    }

    let initial_theme = UiTheme::from_name(&local_state.ui_theme);
    let reload_token_path =
        std::env::var_os("SOUFFLEUR_RELOAD_TOKEN_FILE").map(std::path::PathBuf::from);
    let mut viewport = egui::ViewportBuilder::default().with_inner_size([1360.0, 840.0]);
    if let Some(bounds) = local_state.window_bounds {
        viewport = viewport
            .with_position([bounds.x as f32, bounds.y as f32])
            .with_inner_size([bounds.width.max(640) as f32, bounds.height.max(480) as f32])
            .with_maximized(bounds.maximized);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "souffleur",
        options,
        Box::new(move |_cc| {
            let mut app = OperatorApp::new(runtime);
            app.enable_secondary_viewports = true;
            app.theme = initial_theme;
            app.set_reload_token_path(reload_token_path);
            if let Some(session) = local_state.session.clone() {
                app.restore_session(&session);
            }
            local_state.ui_theme = app.theme.as_name().to_string();
            if let Some(s) = store {
                let _ = s.save_machine_local(&local_state);
                app.attach_local_store(s, local_state);
            }
            Ok(Box::new(app))
        }),
    )
}
