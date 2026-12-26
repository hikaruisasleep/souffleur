//! Core operator workspaces, persistent asset drawer, quick search, and Edit canvas snaplines.

use egui::{Color32, Pos2, Rect as EguiRect, Sense, Stroke, Vec2};
use souffleur_control::{
    Command, HistorySnapshot, LayerKind, LiveStateSnapshot, LocaleInfoSnapshot, PlaybackSnapshot,
    StatusSnapshot,
};
use souffleur_core::ids::{ItemId, ShowId};
use souffleur_domain::color::Rect;
use souffleur_domain::item::SlideItemKind;
use souffleur_domain::project::Project;
use souffleur_domain::show::{Show, ShowSummary};
use souffleur_media::transport::PlaybackState;

/// Top-level operator workspaces.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum WorkspaceTab {
    #[default]
    Show,
    Edit,
    Reflow,
    Stage,
    Settings,
}

impl WorkspaceTab {
    pub const ALL: [Self; 5] = [
        Self::Show,
        Self::Edit,
        Self::Reflow,
        Self::Stage,
        Self::Settings,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Show => "Show",
            Self::Edit => "Edit",
            Self::Reflow => "Reflow",
            Self::Stage => "Stage",
            Self::Settings => "Settings",
        }
    }
}

/// Persistent asset drawer tabs.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum DrawerTab {
    #[default]
    Shows,
    Media,
    Overlays,
    Audio,
    Scripture,
    Timers,
    Templates,
}

impl DrawerTab {
    pub const ALL: [Self; 7] = [
        Self::Shows,
        Self::Media,
        Self::Overlays,
        Self::Audio,
        Self::Scripture,
        Self::Timers,
        Self::Templates,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Shows => "Shows",
            Self::Media => "Media",
            Self::Overlays => "Overlays",
            Self::Audio => "Audio",
            Self::Scripture => "Scripture",
            Self::Timers => "Timers",
            Self::Templates => "Templates",
        }
    }
}

/// Operator UI theme presets.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum UiTheme {
    #[default]
    Dark,
    Light,
    HighContrast,
}

impl UiTheme {
    pub const ALL: [Self; 3] = [Self::Dark, Self::Light, Self::HighContrast];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::HighContrast => "High Contrast",
        }
    }

    pub fn apply_to_egui(self, ctx: &egui::Context) {
        match self {
            Self::Dark => ctx.set_visuals(egui::Visuals::dark()),
            Self::Light => ctx.set_visuals(egui::Visuals::light()),
            Self::HighContrast => {
                let mut visuals = egui::Visuals::dark();
                visuals.override_text_color = Some(Color32::WHITE);
                visuals.window_stroke = Stroke::new(2.0, Color32::YELLOW);
                ctx.set_visuals(visuals);
            }
        }
    }
}

/// Center-axis snapline indicators for the Edit WYSIWYG canvas.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct SnapGuides {
    pub vertical_center: bool,
    pub horizontal_center: bool,
}

/// Snaps `rect` to canvas center axes when within `threshold` logical pixels.
pub fn compute_snap(rect: &mut Rect, canvas_w: f32, canvas_h: f32, threshold: f32) -> SnapGuides {
    let mut guides = SnapGuides::default();
    let item_cx = rect.x + rect.width * 0.5;
    let item_cy = rect.y + rect.height * 0.5;
    let canvas_cx = canvas_w * 0.5;
    let canvas_cy = canvas_h * 0.5;

    if (item_cx - canvas_cx).abs() <= threshold {
        rect.x = canvas_cx - rect.width * 0.5;
        guides.vertical_center = true;
    }
    if (item_cy - canvas_cy).abs() <= threshold {
        rect.y = canvas_cy - rect.height * 0.5;
        guides.horizontal_center = true;
    }
    guides
}

/// Global quick-search modal state.
#[derive(Clone, Debug, Default)]
pub struct QuickSearchState {
    pub open: bool,
    pub query: String,
}

/// Renders the Show (Live Control) workspace and returns any dispatched [`Command`]s.
#[allow(clippy::too_many_arguments)]
pub fn render_show_workspace(
    ui: &mut egui::Ui,
    projects: &[Project],
    shows: &[ShowSummary],
    active_show: Option<&Show>,
    live_state: Option<&LiveStateSnapshot>,
    playback_state: Option<&PlaybackSnapshot>,
    played_items: &[ItemId],
    commands: &mut Vec<Command>,
) {
    ui.columns(3, |cols| {
        cols[0].heading("Projects");
        cols[0].separator();
        if cols[0].button("+ New Project").clicked() {
            commands.push(Command::CreateProject {
                name: "Sunday Service".to_string(),
                folder_id: None,
            });
        }
        for project in projects {
            cols[0].strong(&project.name);
            for item in &project.items {
                let played = played_items.contains(&item.id);
                let marker = if played { "[Played] " } else { "" };
                cols[0].label(format!("{marker}{:?}", item.kind));
            }
        }

        cols[1].heading("Slides");
        cols[1].separator();
        if let Some(show) = active_show {
            let resolved = show.resolve_layout(live_state.and_then(|s| s.active_layout_id));
            cols[1].label(format!(
                "{} ({} slides)",
                show.metadata.title,
                resolved.len()
            ));
            for (idx, rs) in resolved.iter().enumerate() {
                let is_current = live_state.and_then(|s| s.current_slide_index) == Some(idx);
                let c = rs.group_color;
                let badge = Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a);
                cols[1].horizontal(|ui| {
                    ui.colored_label(badge, format!("[{}]", rs.group_name));
                    let preview = rs
                        .slide
                        .items
                        .iter()
                        .find_map(|i| match &i.kind {
                            SlideItemKind::RichText(rt) => Some(rt.text.as_str()),
                            _ => None,
                        })
                        .unwrap_or("(Slide)");
                    if ui.selectable_label(is_current, preview).clicked() {
                        commands.push(Command::JumpToSlide { slide_index: idx });
                    }
                });
            }
        } else {
            cols[1].label("Select a show from the drawer or create one:");
            for s in shows {
                if cols[1].button(&s.title).clicked() {
                    commands.push(Command::ActivateShow {
                        show_id: s.id,
                        layout_override: None,
                        project_item_id: None,
                    });
                }
            }
        }

        cols[2].heading("Live Preview & Layers");
        cols[2].separator();
        if let Some(live) = live_state {
            let lock_label = if live.output_locked {
                "Unlock Outputs (Live Prepare)"
            } else {
                "Lock Outputs (Live Prepare)"
            };
            if cols[2].button(lock_label).clicked() {
                commands.push(Command::SetOutputLock {
                    locked: !live.output_locked,
                });
            }
            cols[2].label(format!(
                "Active Slide: {:?}",
                live.current_slide_index.map(|i| i + 1)
            ));
            cols[2].horizontal(|ui| {
                if ui.button("Prev").clicked() {
                    commands.push(Command::PreviousSlide);
                }
                if ui.button("Next").clicked() {
                    commands.push(Command::NextSlide);
                }
            });
            cols[2].separator();
            cols[2].horizontal_wrapped(|ui| {
                if ui.button("Clear All").clicked() {
                    commands.push(Command::ClearAll);
                }
                if ui.button("Clear BG").clicked() {
                    commands.push(Command::ClearLayer {
                        layer: LayerKind::Background,
                    });
                }
                if ui.button("Clear Slide").clicked() {
                    commands.push(Command::ClearLayer {
                        layer: LayerKind::Slide,
                    });
                }
                if ui.button("Clear Overlays").clicked() {
                    commands.push(Command::ClearLayer {
                        layer: LayerKind::Overlays,
                    });
                }
                if ui.button("Clear Audio").clicked() {
                    commands.push(Command::ClearLayer {
                        layer: LayerKind::Audio,
                    });
                }
            });
            if let Some(pb) = playback_state {
                cols[2].separator();
                cols[2].label(format!(
                    "Audio: {:?} (vol {:.0}%)",
                    pb.audio.state,
                    pb.effective_audio_volume * 100.0
                ));
                cols[2].horizontal(|ui| {
                    let is_playing = pb.audio.state == PlaybackState::Playing;
                    let toggle_label = if is_playing {
                        "Pause Audio"
                    } else {
                        "Play Audio"
                    };
                    if ui.button(toggle_label).clicked() {
                        commands.push(Command::SetAudioPlayback {
                            playing: !is_playing,
                        });
                    }
                    if ui.button("Fade Stop").clicked() {
                        commands.push(Command::StopAudio { fade_ms: 500 });
                    }
                });
            }
        }
    });
}

/// Renders the Edit (Visual Canvas) workspace.
pub fn render_edit_workspace(
    ui: &mut egui::Ui,
    active_show: Option<&Show>,
    selected_item_id: &mut Option<ItemId>,
) {
    ui.heading("Edit Workspace (WYSIWYG Canvas)");
    ui.separator();
    let Some(show) = active_show else {
        ui.label("Activate or create a show to edit slide items.");
        return;
    };
    let resolved = show.resolve_layout(None);
    let Some(first) = resolved.first() else {
        ui.label("No slides in active layout.");
        return;
    };

    let desired = Vec2::new(480.0, 270.0);
    let (rect, _response) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, Color32::from_rgb(18, 24, 38));

    let scale_x = rect.width() / 1920.0;
    let scale_y = rect.height() / 1080.0;
    for item in &first.slide.items {
        let mut b = item.bounds;
        let guides = compute_snap(&mut b, 1920.0, 1080.0, 20.0);
        let item_rect = EguiRect::from_min_size(
            Pos2::new(rect.left() + b.x * scale_x, rect.top() + b.y * scale_y),
            Vec2::new(b.width * scale_x, b.height * scale_y),
        );
        let is_selected = *selected_item_id == Some(item.id);
        let stroke_color = if is_selected {
            Color32::YELLOW
        } else {
            Color32::LIGHT_BLUE
        };
        painter.rect_stroke(
            item_rect,
            2.0,
            Stroke::new(1.5, stroke_color),
            egui::StrokeKind::Inside,
        );
        if guides.vertical_center {
            painter.line_segment(
                [rect.center_top(), rect.center_bottom()],
                Stroke::new(1.0, Color32::from_rgb(250, 204, 21)),
            );
        }
        if guides.horizontal_center {
            painter.line_segment(
                [rect.left_center(), rect.right_center()],
                Stroke::new(1.0, Color32::from_rgb(250, 204, 21)),
            );
        }
        if let SlideItemKind::RichText(rt) = &item.kind {
            painter.text(
                item_rect.center(),
                egui::Align2::CENTER_CENTER,
                &rt.text,
                egui::FontId::proportional(14.0),
                Color32::WHITE,
            );
        }
        if ui
            .selectable_label(is_selected, format!("Item {}", item.id))
            .clicked()
        {
            *selected_item_id = Some(item.id);
        }
    }
}

/// Renders the Reflow (Plain-Text Lyrics) workspace.
pub fn render_reflow_workspace(
    ui: &mut egui::Ui,
    title: &mut String,
    category: &mut String,
    text: &mut String,
    commands: &mut Vec<Command>,
) {
    ui.heading("Reflow / Plain-Text Lyrics Editor");
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Title:");
        ui.text_edit_singleline(title);
        ui.label("Category:");
        ui.text_edit_singleline(category);
    });
    ui.add_space(6.0);
    ui.add(
        egui::TextEdit::multiline(text)
            .desired_rows(10)
            .desired_width(f32::INFINITY),
    );
    if ui.button("Import as Show").clicked() {
        commands.push(Command::ImportPlainTextLyrics {
            title: title.clone(),
            category: category.clone(),
            text: text.clone(),
        });
    }
}

/// Renders the Stage Confidence workspace.
pub fn render_stage_workspace(
    ui: &mut egui::Ui,
    live_state: Option<&LiveStateSnapshot>,
    message_input: &mut String,
    flash: &mut bool,
    commands: &mut Vec<Command>,
) {
    ui.heading("Stage Confidence & Live Operator Cue");
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Stage Message:");
        ui.text_edit_singleline(message_input);
        ui.checkbox(flash, "Flash");
        if ui.button("Send").clicked() {
            commands.push(Command::SendStageMessage {
                text: message_input.clone(),
                flash: *flash,
            });
        }
        if ui.button("Clear").clicked() {
            commands.push(Command::ClearStageMessage);
        }
    });
    if let Some(msg) = live_state.and_then(|s| s.stage_message.as_ref()) {
        ui.colored_label(
            Color32::YELLOW,
            format!("Active Stage Cue: {} (flash={})", msg.text, msg.flash),
        );
    }
}

/// Renders the Settings workspace.
pub fn render_settings_workspace(
    ui: &mut egui::Ui,
    theme: &mut UiTheme,
    locale_info: Option<&LocaleInfoSnapshot>,
    status: Option<&StatusSnapshot>,
    commands: &mut Vec<Command>,
) {
    ui.heading("Settings");
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Theme:");
        for candidate in UiTheme::ALL {
            if ui
                .selectable_label(*theme == candidate, candidate.label())
                .clicked()
            {
                *theme = candidate;
            }
        }
    });
    if let Some(info) = locale_info {
        ui.horizontal(|ui| {
            ui.label(format!("Locale ({:?}):", info.direction));
            for loc in &info.available_locales {
                if ui
                    .selectable_label(info.active_code == loc.code, &loc.name)
                    .clicked()
                {
                    commands.push(Command::SetLocale {
                        locale_code: loc.code.clone(),
                    });
                }
            }
        });
    }
    if let Some(s) = status {
        ui.label(format!(
            "Control-Surface Protocol v{} | Events: {}",
            s.protocol_version, s.event_count
        ));
    }
}

/// Renders the persistent collapsible Asset Drawer.
pub fn render_asset_drawer(
    ui: &mut egui::Ui,
    drawer_tab: &mut DrawerTab,
    shows: &[ShowSummary],
    commands: &mut Vec<Command>,
) {
    ui.horizontal(|ui| {
        for tab in DrawerTab::ALL {
            if ui
                .selectable_label(*drawer_tab == tab, tab.label())
                .clicked()
            {
                *drawer_tab = tab;
            }
        }
    });
    ui.separator();
    match drawer_tab {
        DrawerTab::Shows => {
            if ui.button("+ Create Show").clicked() {
                commands.push(Command::CreateShow {
                    title: "New Show".to_string(),
                    category: "General".to_string(),
                });
            }
            for s in shows {
                if ui.button(format!("{} [{}]", s.title, s.category)).clicked() {
                    commands.push(Command::ActivateShow {
                        show_id: s.id,
                        layout_override: None,
                        project_item_id: None,
                    });
                }
            }
        }
        other => {
            ui.label(format!("{} browser ready.", other.label()));
        }
    }
}

/// Renders the Global Quick Search modal.
pub fn render_quick_search_modal(
    ctx: &egui::Context,
    state: &mut QuickSearchState,
    shows: &[ShowSummary],
    commands: &mut Vec<Command>,
) {
    if !state.open {
        return;
    }
    let mut selected_show: Option<ShowId> = None;
    egui::Window::new("Quick Search")
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.text_edit_singleline(&mut state.query);
            let q = state.query.trim().to_lowercase();
            for s in shows {
                if (q.is_empty() || s.title.to_lowercase().contains(&q))
                    && ui.button(&s.title).clicked()
                {
                    selected_show = Some(s.id);
                }
            }
            if ui.button("Close").clicked() {
                state.open = false;
            }
        });
    if let Some(show_id) = selected_show {
        commands.push(Command::ActivateShow {
            show_id,
            layout_override: None,
            project_item_id: None,
        });
        state.open = false;
    }
}

/// Renders undo/redo status bar controls.
pub fn render_history_controls(
    ui: &mut egui::Ui,
    history: Option<HistorySnapshot>,
    commands: &mut Vec<Command>,
) {
    let can_undo = history.is_some_and(|h| h.can_undo);
    let can_redo = history.is_some_and(|h| h.can_redo);
    if ui
        .add_enabled(can_undo, egui::Button::new("Undo"))
        .clicked()
    {
        commands.push(Command::Undo);
    }
    if ui
        .add_enabled(can_redo, egui::Button::new("Redo"))
        .clicked()
    {
        commands.push(Command::Redo);
    }
}
