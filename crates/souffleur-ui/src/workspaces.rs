//! Shared operator UI enums, themes, snaplines, quick search, and history controls.

use egui::{Color32, Stroke};
use souffleur_control::{Command, HistorySnapshot};
use souffleur_core::ids::ShowId;
use souffleur_domain::color::Rect;
use souffleur_domain::show::ShowSummary;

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

    pub const fn as_key(self) -> &'static str {
        match self {
            Self::Show => "show",
            Self::Edit => "edit",
            Self::Reflow => "reflow",
            Self::Stage => "stage",
            Self::Settings => "settings",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "edit" => Self::Edit,
            "reflow" => Self::Reflow,
            "stage" => Self::Stage,
            "settings" => Self::Settings,
            _ => Self::Show,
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

    pub const fn as_key(self) -> &'static str {
        match self {
            Self::Shows => "shows",
            Self::Media => "media",
            Self::Overlays => "overlays",
            Self::Audio => "audio",
            Self::Scripture => "scripture",
            Self::Timers => "timers",
            Self::Templates => "templates",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "media" => Self::Media,
            "overlays" => Self::Overlays,
            "audio" => Self::Audio,
            "scripture" => Self::Scripture,
            "timers" => Self::Timers,
            "templates" => Self::Templates,
            _ => Self::Shows,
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

    pub fn from_name(name: &str) -> Self {
        match name {
            "light" => Self::Light,
            "high_contrast" => Self::HighContrast,
            _ => Self::Dark,
        }
    }

    pub fn as_name(self) -> &'static str {
        match self {
            Self::Dark => "dark",
            Self::Light => "light",
            Self::HighContrast => "high_contrast",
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
                if (q.is_empty()
                    || s.title.to_lowercase().contains(&q)
                    || s.category.to_lowercase().contains(&q))
                    && ui.button(format!("{} [{}]", s.title, s.category)).clicked()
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
