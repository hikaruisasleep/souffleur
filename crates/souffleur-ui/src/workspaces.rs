//! Shared operator UI enums, themes, snaplines, quick search, and history controls.

use egui::{Color32, Stroke};
use souffleur_control::{Command, HistorySnapshot};
use souffleur_core::ids::ShowId;
use souffleur_domain::color::{ColorRgba, Rect};
use souffleur_domain::show::{ResolvedSlide, Show, ShowSummary};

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

/// High-contrast stepped surface palette for studio workspace separation.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct UiPalette {
    pub toolbar_bg: Color32,
    pub sidebar_bg: Color32,
    pub inspector_bg: Color32,
    pub drawer_bg: Color32,
    pub canvas_well_bg: Color32,
    pub sub_bar_bg: Color32,
    pub preview_well_bg: Color32,
    pub card_bg: Color32,
    pub card_border: Color32,
    pub seam_border: Color32,
    pub subtle_border: Color32,
    pub accent: Color32,
    pub live_highlight: Color32,
    pub danger_bg: Color32,
    pub danger_border: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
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

    pub const fn palette(self) -> UiPalette {
        match self {
            Self::Dark => UiPalette {
                toolbar_bg: Color32::from_rgb(54, 55, 62),
                sidebar_bg: Color32::from_rgb(41, 42, 48),
                inspector_bg: Color32::from_rgb(43, 44, 50),
                drawer_bg: Color32::from_rgb(46, 47, 54),
                canvas_well_bg: Color32::from_rgb(20, 21, 25),
                sub_bar_bg: Color32::from_rgb(32, 33, 39),
                preview_well_bg: Color32::from_rgb(13, 14, 17),
                card_bg: Color32::from_rgb(52, 54, 62),
                card_border: Color32::from_rgb(76, 80, 92),
                seam_border: Color32::from_rgb(12, 13, 16),
                subtle_border: Color32::from_rgb(68, 72, 82),
                accent: Color32::from_rgb(59, 130, 246),
                live_highlight: Color32::from_rgb(245, 158, 11),
                danger_bg: Color32::from_rgb(127, 29, 29),
                danger_border: Color32::from_rgb(220, 38, 38),
                text_primary: Color32::from_rgb(241, 245, 249),
                text_muted: Color32::from_rgb(156, 163, 175),
            },
            Self::Light => UiPalette {
                toolbar_bg: Color32::from_rgb(226, 232, 240),
                sidebar_bg: Color32::from_rgb(236, 240, 245),
                inspector_bg: Color32::from_rgb(233, 238, 244),
                drawer_bg: Color32::from_rgb(229, 234, 241),
                canvas_well_bg: Color32::from_rgb(203, 213, 225),
                sub_bar_bg: Color32::from_rgb(216, 223, 233),
                preview_well_bg: Color32::from_rgb(15, 23, 42),
                card_bg: Color32::from_rgb(248, 250, 252),
                card_border: Color32::from_rgb(148, 163, 184),
                seam_border: Color32::from_rgb(100, 116, 139),
                subtle_border: Color32::from_rgb(176, 187, 201),
                accent: Color32::from_rgb(37, 99, 235),
                live_highlight: Color32::from_rgb(217, 119, 6),
                danger_bg: Color32::from_rgb(254, 226, 226),
                danger_border: Color32::from_rgb(220, 38, 38),
                text_primary: Color32::from_rgb(15, 23, 42),
                text_muted: Color32::from_rgb(71, 85, 105),
            },
            Self::HighContrast => UiPalette {
                toolbar_bg: Color32::from_rgb(28, 28, 32),
                sidebar_bg: Color32::from_rgb(18, 18, 22),
                inspector_bg: Color32::from_rgb(20, 20, 24),
                drawer_bg: Color32::from_rgb(24, 24, 28),
                canvas_well_bg: Color32::from_rgb(6, 6, 8),
                sub_bar_bg: Color32::from_rgb(12, 12, 16),
                preview_well_bg: Color32::BLACK,
                card_bg: Color32::from_rgb(30, 30, 36),
                card_border: Color32::from_rgb(180, 180, 195),
                seam_border: Color32::from_rgb(250, 204, 21),
                subtle_border: Color32::from_rgb(120, 120, 136),
                accent: Color32::from_rgb(56, 189, 248),
                live_highlight: Color32::from_rgb(250, 204, 21),
                danger_bg: Color32::from_rgb(153, 27, 27),
                danger_border: Color32::from_rgb(248, 113, 113),
                text_primary: Color32::WHITE,
                text_muted: Color32::from_rgb(212, 212, 216),
            },
        }
    }

    pub fn apply_to_egui(self, ctx: &egui::Context) {
        let p = self.palette();
        let mut visuals = match self {
            Self::Light => egui::Visuals::light(),
            Self::Dark | Self::HighContrast => egui::Visuals::dark(),
        };
        visuals.panel_fill = p.sidebar_bg;
        visuals.window_fill = p.card_bg;
        visuals.extreme_bg_color = p.preview_well_bg;
        visuals.faint_bg_color = p.sub_bar_bg;
        visuals.window_stroke = Stroke::new(1.5, p.seam_border);
        visuals.selection.bg_fill = p.accent;
        visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);

        visuals.widgets.noninteractive.bg_fill = p.sub_bar_bg;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.subtle_border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_primary);

        visuals.widgets.inactive.bg_fill = p.card_bg;
        visuals.widgets.inactive.weak_bg_fill = p.card_bg;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.card_border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);

        visuals.widgets.hovered.bg_fill = p.accent.gamma_multiply(0.45);
        visuals.widgets.hovered.weak_bg_fill = p.accent.gamma_multiply(0.35);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.2, p.accent);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.5, p.text_primary);

        visuals.widgets.active.bg_fill = p.accent;
        visuals.widgets.active.weak_bg_fill = p.accent;
        visuals.widgets.active.bg_stroke = Stroke::new(1.2, p.text_primary);
        visuals.widgets.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);

        if matches!(self, Self::HighContrast) {
            visuals.override_text_color = Some(Color32::WHITE);
            visuals.window_stroke = Stroke::new(2.0, Color32::YELLOW);
        }
        ctx.set_visuals(visuals);
    }
}

/// Builds a crisp structural panel frame with a distinct fill and seam border.
pub fn panel_frame(fill: Color32, seam: Color32, margin: egui::Margin) -> egui::Frame {
    egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(1.0, seam))
        .inner_margin(margin)
}

/// Builds an elevated section card frame with subtle border separation.
pub fn section_card_frame(palette: UiPalette) -> egui::Frame {
    egui::Frame::NONE
        .fill(palette.card_bg)
        .stroke(Stroke::new(1.0, palette.card_border))
        .corner_radius(4.0)
        .inner_margin(egui::Margin::same(8))
}

/// Renders a full-width recessed section header bar with high-contrast label and right controls.
pub fn section_header_bar(
    ui: &mut egui::Ui,
    palette: UiPalette,
    title: &str,
    right_content: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::NONE
        .fill(palette.sub_bar_bg)
        .stroke(Stroke::new(1.0, palette.seam_border))
        .inner_margin(egui::Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .strong()
                        .size(12.0)
                        .color(palette.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    right_content(ui);
                });
            });
        });
}

/// Standard section group presets for right-click slide grouping menus.
pub fn slide_group_presets() -> Vec<(&'static str, ColorRgba, Option<char>)> {
    vec![
        ("Verse", ColorRgba::new(59, 130, 246, 255), Some('V')),
        ("Verse 1", ColorRgba::new(37, 99, 235, 255), Some('V')),
        ("Verse 2", ColorRgba::new(29, 78, 216, 255), None),
        ("Verse 3", ColorRgba::new(30, 64, 175, 255), None),
        ("Pre-Chorus", ColorRgba::new(245, 158, 11, 255), Some('P')),
        ("Chorus", ColorRgba::new(220, 38, 38, 255), Some('C')),
        ("Bridge", ColorRgba::new(147, 51, 234, 255), Some('B')),
        ("Intro", ColorRgba::new(16, 185, 129, 255), Some('I')),
        ("Vamp", ColorRgba::new(20, 184, 166, 255), None),
        ("Turnaround", ColorRgba::new(34, 197, 94, 255), None),
        ("Outro", ColorRgba::new(107, 114, 128, 255), Some('O')),
        ("Tag", ColorRgba::new(236, 72, 153, 255), Some('T')),
    ]
}

/// Renders the shared `Group ▶` submenu and `Clear Group` action inside a slide's
/// right-click context menu (shared by both Edit and Show modes).
pub fn render_slide_group_menu_items(
    ui: &mut egui::Ui,
    show: &Show,
    rs: &ResolvedSlide,
    custom_name: &mut String,
    commands: &mut Vec<Command>,
) {
    let show_id = show.id;
    ui.menu_button("Group", |ui| {
        for (name, color, shortcut) in slide_group_presets() {
            let swatch = Color32::from_rgb(color.r, color.g, color.b);
            let label = match shortcut {
                Some(ch) => format!("{name}  [{ch}]"),
                None => name.to_string(),
            };
            let clicked = ui
                .horizontal(|ui| {
                    let (dot_rect, _) =
                        ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                    ui.painter().rect_filled(dot_rect, 2.0, swatch);
                    ui.button(label).clicked()
                })
                .inner;
            if clicked {
                commands.push(Command::SetSlideGroup {
                    show_id,
                    group_id: rs.group_id,
                    slide_id: rs.slide_id,
                    name: name.to_string(),
                    color,
                    shortcut,
                });
                ui.close_menu();
            }
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(custom_name)
                    .desired_width(100.0)
                    .hint_text("Custom group..."),
            );
            if ui.button("Set").clicked() && !custom_name.trim().is_empty() {
                commands.push(Command::SetSlideGroup {
                    show_id,
                    group_id: rs.group_id,
                    slide_id: rs.slide_id,
                    name: custom_name.trim().to_string(),
                    color: ColorRgba::new(59, 130, 246, 255),
                    shortcut: None,
                });
                custom_name.clear();
                ui.close_menu();
            }
        });
    });

    let clear_resp = ui.add_enabled(rs.is_group_leader, egui::Button::new("Clear Group"));
    if clear_resp.clicked() {
        commands.push(Command::ClearSlideGroup {
            show_id,
            group_id: rs.group_id,
            slide_id: rs.slide_id,
        });
        ui.close_menu();
    } else if !rs.is_group_leader {
        clear_resp.on_hover_text("Only a group leader can be cleared");
    }

    if let Some(next_name) = show.preview_unlinked_group_name(rs.group_id) {
        if ui.button(format!("Unlink Group → {next_name}")).clicked() {
            commands.push(Command::UnlinkGroupOccurrence {
                show_id,
                layout_id: None,
                occurrence_index: rs.occurrence_index,
            });
            ui.close_menu();
        }
    } else {
        ui.add_enabled(false, egui::Button::new("Unlink Group"))
            .on_hover_text("Only available on linked (repeated) groups");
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

/// Active tab inside the Create / Import Show modal.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum ImportShowTab {
    #[default]
    Blank,
    Lyrics,
    File,
}

/// State for the Create / Import Song or Show modal dialog.
#[derive(Clone, Debug)]
pub struct ImportShowModalState {
    pub open: bool,
    pub tab: ImportShowTab,
    pub title: String,
    pub category: String,
    pub lyrics_text: String,
    pub file_path: String,
    pub add_to_active_project: bool,
    pub error: Option<String>,
}

impl Default for ImportShowModalState {
    fn default() -> Self {
        Self {
            open: false,
            tab: ImportShowTab::Blank,
            title: String::new(),
            category: "Song".to_string(),
            lyrics_text: "[Verse 1]\nLine one\nLine two\n\n[Chorus]\nRefrain".to_string(),
            file_path: String::new(),
            add_to_active_project: true,
            error: None,
        }
    }
}

#[cfg(windows)]
fn browse_song_or_pdf_file() -> Option<String> {
    use std::ffi::c_void;
    use std::mem::{size_of, zeroed};

    #[repr(C)]
    #[allow(non_snake_case)]
    struct OpenFileNameW {
        lStructSize: u32,
        hwndOwner: *mut c_void,
        hInstance: *mut c_void,
        lpstrFilter: *const u16,
        lpstrCustomFilter: *mut u16,
        nMaxCustFilter: u32,
        nFilterIndex: u32,
        lpstrFile: *mut u16,
        nMaxFile: u32,
        lpstrFileTitle: *mut u16,
        nMaxFileTitle: u32,
        lpstrInitialDir: *const u16,
        lpstrTitle: *const u16,
        Flags: u32,
        nFileOffset: u16,
        nFileExtension: u16,
        lpstrDefExt: *const u16,
        lCustData: isize,
        lpfnHook: *mut c_void,
        lpTemplateName: *const u16,
        pvReserved: *mut c_void,
        dwReserved: u32,
        FlagsEx: u32,
    }

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
    }

    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

    let filter: Vec<u16> = "Lyrics / PDF (*.txt;*.pdf)\0*.txt;*.pdf\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title: Vec<u16> = "Import Lyrics (.txt) or PDF\0".encode_utf16().collect();
    let mut buf = vec![0u16; 1024];

    let mut ofn: OpenFileNameW = unsafe { zeroed() };
    ofn.lStructSize = size_of::<OpenFileNameW>() as u32;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = buf.as_mut_ptr();
    ofn.nMaxFile = buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

    // SAFETY: `ofn` and all pointed buffers remain valid for the synchronous dialog call.
    if unsafe { GetOpenFileNameW(&mut ofn) } != 0 {
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let chosen = String::from_utf16_lossy(&buf[..len]);
        if !chosen.is_empty() {
            return Some(chosen);
        }
    }
    None
}

#[cfg(not(windows))]
fn browse_song_or_pdf_file() -> Option<String> {
    None
}

/// Renders the Create / Import Song or Show modal dialog.
/// Returns `true` when a show-creation/import command was emitted with `add_to_active_project`.
pub fn render_import_show_modal(
    ctx: &egui::Context,
    state: &mut ImportShowModalState,
    commands: &mut Vec<Command>,
) -> bool {
    if !state.open {
        return false;
    }

    let mut queued_add_to_project = false;
    let mut close_now = false;

    egui::Window::new("Create / Import Song or Show")
        .collapsible(false)
        .resizable(true)
        .default_width(480.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(state.tab == ImportShowTab::Blank, "Blank Show / Song")
                    .clicked()
                {
                    state.tab = ImportShowTab::Blank;
                    state.error = None;
                }
                if ui
                    .selectable_label(state.tab == ImportShowTab::Lyrics, "Paste Lyrics")
                    .clicked()
                {
                    state.tab = ImportShowTab::Lyrics;
                    state.error = None;
                }
                if ui
                    .selectable_label(
                        state.tab == ImportShowTab::File,
                        "Import File (.txt / .pdf)",
                    )
                    .clicked()
                {
                    state.tab = ImportShowTab::File;
                    state.error = None;
                }
            });
            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Title:");
                ui.add(
                    egui::TextEdit::singleline(&mut state.title)
                        .desired_width(220.0)
                        .hint_text("Amazing Grace"),
                );
                ui.label("Category:");
                for cat in ["Song", "Worship", "Sermon", "Announcement", "General"] {
                    if ui.selectable_label(state.category == cat, cat).clicked() {
                        state.category = cat.to_string();
                    }
                }
            });

            ui.checkbox(
                &mut state.add_to_active_project,
                "Add to active project playlist",
            );
            ui.separator();

            match state.tab {
                ImportShowTab::Blank => {
                    ui.label("Creates a new show with a starter slide ready for inline Edit.");
                    if ui.button("Create Blank Show").clicked() {
                        let title = if state.title.trim().is_empty() {
                            "Untitled Show".to_string()
                        } else {
                            state.title.trim().to_string()
                        };
                        commands.push(Command::CreateShow {
                            title,
                            category: state.category.clone(),
                        });
                        queued_add_to_project = state.add_to_active_project;
                        state.title.clear();
                        close_now = true;
                    }
                }
                ImportShowTab::Lyrics => {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Insert Header:");
                        for hdr in ["[Verse 1]", "[Chorus]", "[Pre-Chorus]", "[Bridge]", "[Tag]"] {
                            if ui.small_button(hdr).clicked() {
                                if !state.lyrics_text.ends_with('\n')
                                    && !state.lyrics_text.is_empty()
                                {
                                    state.lyrics_text.push('\n');
                                }
                                state.lyrics_text.push_str(&format!("\n{hdr}\n"));
                            }
                        }
                    });
                    ui.add(
                        egui::TextEdit::multiline(&mut state.lyrics_text)
                            .desired_rows(8)
                            .desired_width(f32::INFINITY),
                    );
                    if ui.button("Create Show from Lyrics").clicked() {
                        let title = if state.title.trim().is_empty() {
                            "Imported Lyrics".to_string()
                        } else {
                            state.title.trim().to_string()
                        };
                        commands.push(Command::ImportPlainTextLyrics {
                            title,
                            category: state.category.clone(),
                            text: state.lyrics_text.clone(),
                        });
                        queued_add_to_project = state.add_to_active_project;
                        state.title.clear();
                        close_now = true;
                    }
                }
                ImportShowTab::File => {
                    ui.horizontal(|ui| {
                        ui.label("File:");
                        ui.add(
                            egui::TextEdit::singleline(&mut state.file_path)
                                .desired_width(280.0)
                                .hint_text("C:\\path\\to\\song.txt or slides.pdf"),
                        );
                        if ui.button("Browse...").clicked() {
                            if let Some(chosen) = browse_song_or_pdf_file() {
                                if state.title.trim().is_empty() {
                                    if let Some(stem) = std::path::Path::new(&chosen)
                                        .file_stem()
                                        .and_then(|s| s.to_str())
                                    {
                                        state.title = stem.to_string();
                                    }
                                }
                                state.file_path = chosen;
                                state.error = None;
                            }
                        }
                    });
                    if ui.button("Import File").clicked() {
                        let path_trimmed = state.file_path.trim().to_string();
                        if path_trimmed.is_empty() {
                            state.error =
                                Some("Choose or enter a .txt or .pdf file path.".to_string());
                        } else {
                            let is_pdf = std::path::Path::new(&path_trimmed)
                                .extension()
                                .and_then(|e| e.to_str())
                                .is_some_and(|e| e.eq_ignore_ascii_case("pdf"));
                            let title = state.title.trim().to_string();
                            if is_pdf {
                                commands.push(Command::ImportPdfShow {
                                    path: path_trimmed,
                                    title,
                                });
                            } else {
                                commands.push(Command::ImportTextFile {
                                    path: path_trimmed,
                                    title,
                                    category: state.category.clone(),
                                });
                            }
                            queued_add_to_project = state.add_to_active_project;
                            state.title.clear();
                            close_now = true;
                        }
                    }
                }
            }

            if let Some(err) = &state.error {
                ui.colored_label(Color32::LIGHT_RED, err);
            }

            ui.separator();
            if ui.button("Close").clicked() {
                close_now = true;
            }
        });

    if close_now {
        state.open = false;
    }
    queued_add_to_project
}
