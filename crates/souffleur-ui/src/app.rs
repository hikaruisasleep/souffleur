//! `OperatorApp` binding `egui` workspaces to [`souffleur_control::ControlSurface`].

use std::sync::Arc;

use souffleur_control::{
    Command, ControlSurface, HistorySnapshot, LiveStateSnapshot, LocaleInfoSnapshot,
    PlaybackSnapshot, Query, QueryResponse, StatusSnapshot,
};
use souffleur_core::ids::{GroupId, ItemId};
use souffleur_domain::project::Project;
use souffleur_domain::show::{Show, ShowSummary};

use crate::shortcuts::{InputGuardState, KeyboardRouter, ShortcutAction, ShortcutKey};
use crate::workspaces::{
    render_asset_drawer, render_edit_workspace, render_history_controls, render_quick_search_modal,
    render_reflow_workspace, render_settings_workspace, render_show_workspace,
    render_stage_workspace, DrawerTab, QuickSearchState, UiTheme, WorkspaceTab,
};

/// Main `egui` operator application state synchronized with [`ControlSurface`].
pub struct OperatorApp {
    surface: Arc<dyn ControlSurface>,
    last_event_seq: u64,
    pub status: Option<StatusSnapshot>,
    pub live_state: Option<LiveStateSnapshot>,
    pub playback_state: Option<PlaybackSnapshot>,
    pub projects: Vec<Project>,
    pub shows: Vec<ShowSummary>,
    pub active_show: Option<Show>,
    pub history: Option<HistorySnapshot>,
    pub played_items: Vec<ItemId>,
    pub locale_info: Option<LocaleInfoSnapshot>,
    pub active_tab: WorkspaceTab,
    pub drawer_open: bool,
    pub drawer_tab: DrawerTab,
    pub theme: UiTheme,
    pub quick_search: QuickSearchState,
    pub selected_item_id: Option<ItemId>,
    pub reflow_title: String,
    pub reflow_category: String,
    pub reflow_text: String,
    pub stage_message_input: String,
    pub stage_message_flash: bool,
    pub ime_composing: bool,
    pub last_error: Option<String>,
}

impl OperatorApp {
    /// Creates an [`OperatorApp`] bound to `surface` and loads initial state.
    pub fn new(surface: Arc<dyn ControlSurface>) -> Self {
        let mut app = Self {
            surface,
            last_event_seq: 0,
            status: None,
            live_state: None,
            playback_state: None,
            projects: Vec::new(),
            shows: Vec::new(),
            active_show: None,
            history: None,
            played_items: Vec::new(),
            locale_info: None,
            active_tab: WorkspaceTab::Show,
            drawer_open: true,
            drawer_tab: DrawerTab::Shows,
            theme: UiTheme::Dark,
            quick_search: QuickSearchState::default(),
            selected_item_id: None,
            reflow_title: "New Song".to_string(),
            reflow_category: "Worship".to_string(),
            reflow_text: "[Verse 1]\nLine one\n\n[Chorus]\nRefrain".to_string(),
            stage_message_input: String::new(),
            stage_message_flash: false,
            ime_composing: false,
            last_error: None,
        };
        app.refresh_from_surface();
        app
    }

    /// Queries the control surface and drains pending events so UI stays in lockstep with MCP.
    pub fn refresh_from_surface(&mut self) {
        let events = self.surface.poll_events(self.last_event_seq);
        if let Some(last) = events.last() {
            self.last_event_seq = last.seq;
        }

        if let Ok(QueryResponse::Status(s)) = self.surface.query(Query::GetStatus) {
            self.status = Some(s);
        }
        if let Ok(QueryResponse::LiveState(live)) = self.surface.query(Query::GetLiveState) {
            let active_sid = live.active_show_id;
            self.live_state = Some(live);
            self.active_show = active_sid.and_then(|show_id| {
                match self.surface.query(Query::GetShow { show_id }) {
                    Ok(QueryResponse::Show(s)) => Some(s),
                    _ => None,
                }
            });
        }
        if let Ok(QueryResponse::Projects(p)) = self.surface.query(Query::ListProjects) {
            self.projects = p;
        }
        if let Ok(QueryResponse::Shows(s)) = self.surface.query(Query::ListShows { search: None }) {
            self.shows = s;
        }
        if let Ok(QueryResponse::HistoryState(h)) = self.surface.query(Query::GetHistoryState) {
            self.history = Some(h);
        }
        if let Ok(QueryResponse::PlayedItems(p)) = self.surface.query(Query::GetPlayedItems) {
            self.played_items = p;
        }
        if let Ok(QueryResponse::LocaleInfo(l)) = self.surface.query(Query::GetLocaleInfo) {
            self.locale_info = Some(l);
        }
        if let Ok(QueryResponse::PlaybackState(pb)) = self.surface.query(Query::GetPlaybackState) {
            self.playback_state = Some(pb);
        }
    }

    /// Executes a [`Command`] through [`ControlSurface`] and refreshes UI state.
    pub fn dispatch(&mut self, command: Command) {
        match self.surface.execute(command) {
            Ok(_) => {
                self.last_error = None;
                self.refresh_from_surface();
            }
            Err(err) => {
                self.last_error = Some(err.to_string());
            }
        }
    }

    /// Routes a keyboard shortcut with explicit text-input and IME guards.
    pub fn handle_shortcut(&mut self, key: ShortcutKey, text_input_focused: bool) -> bool {
        let guard = InputGuardState {
            text_input_focused,
            ime_composing: self.ime_composing,
            modal_open: self.quick_search.open,
        };
        let group_shortcuts: Vec<(char, GroupId)> = self
            .active_show
            .as_ref()
            .map(|show| {
                show.groups
                    .values()
                    .filter_map(|g| g.shortcut.map(|ch| (ch, g.id)))
                    .collect()
            })
            .unwrap_or_default();

        match KeyboardRouter::route(key, guard, &group_shortcuts) {
            Some(ShortcutAction::Execute(cmd)) => {
                self.dispatch(cmd);
                true
            }
            Some(ShortcutAction::ToggleQuickSearch) => {
                self.quick_search.open = !self.quick_search.open;
                true
            }
            None => false,
        }
    }

    /// Renders the complete operator UI for one `egui` frame.
    pub fn render_ui(&mut self, ctx: &egui::Context) {
        self.theme.apply_to_egui(ctx);
        let text_focused = ctx.wants_keyboard_input();

        let mut detected_keys: Vec<ShortcutKey> = Vec::new();
        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Ime(ime) = event {
                    match ime {
                        egui::ImeEvent::Enabled | egui::ImeEvent::Preedit(_) => {
                            self.ime_composing = true;
                        }
                        egui::ImeEvent::Commit(_) | egui::ImeEvent::Disabled => {
                            self.ime_composing = false;
                        }
                    }
                }
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                detected_keys.push(ShortcutKey::ArrowRight);
            }
            if i.key_pressed(egui::Key::ArrowLeft) {
                detected_keys.push(ShortcutKey::ArrowLeft);
            }
            if i.key_pressed(egui::Key::Space) {
                detected_keys.push(ShortcutKey::Space);
            }
            if i.key_pressed(egui::Key::Escape) {
                detected_keys.push(ShortcutKey::Escape);
            }
            if i.key_pressed(egui::Key::F1) {
                detected_keys.push(ShortcutKey::F1);
            }
            if i.key_pressed(egui::Key::F2) {
                detected_keys.push(ShortcutKey::F2);
            }
            if i.key_pressed(egui::Key::F3) {
                detected_keys.push(ShortcutKey::F3);
            }
            if i.key_pressed(egui::Key::F4) {
                detected_keys.push(ShortcutKey::F4);
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::K) {
                detected_keys.push(ShortcutKey::CtrlK);
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Z) {
                detected_keys.push(ShortcutKey::CtrlZ);
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Y) {
                detected_keys.push(ShortcutKey::CtrlY);
            }
        });
        for key in detected_keys {
            self.handle_shortcut(key, text_focused);
        }

        let mut pending_commands: Vec<Command> = Vec::new();

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("souffleur");
                ui.separator();
                for tab in WorkspaceTab::ALL {
                    if ui
                        .selectable_label(self.active_tab == tab, tab.label())
                        .clicked()
                    {
                        self.active_tab = tab;
                    }
                }
                ui.separator();
                render_history_controls(ui, self.history, &mut pending_commands);
                if ui.button("Quick Search (Ctrl+K)").clicked() {
                    self.quick_search.open = !self.quick_search.open;
                }
                let drawer_label = if self.drawer_open {
                    "Hide Drawer"
                } else {
                    "Show Drawer"
                };
                if ui.button(drawer_label).clicked() {
                    self.drawer_open = !self.drawer_open;
                }
            });
            if let Some(err) = &self.last_error {
                ui.colored_label(egui::Color32::LIGHT_RED, err);
            }
        });

        if self.drawer_open {
            egui::TopBottomPanel::bottom("asset_drawer")
                .resizable(true)
                .default_height(150.0)
                .show(ctx, |ui| {
                    render_asset_drawer(
                        ui,
                        &mut self.drawer_tab,
                        &self.shows,
                        &mut pending_commands,
                    );
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| match self.active_tab {
            WorkspaceTab::Show => render_show_workspace(
                ui,
                &self.projects,
                &self.shows,
                self.active_show.as_ref(),
                self.live_state.as_ref(),
                self.playback_state.as_ref(),
                &self.played_items,
                &mut pending_commands,
            ),
            WorkspaceTab::Edit => {
                render_edit_workspace(ui, self.active_show.as_ref(), &mut self.selected_item_id)
            }
            WorkspaceTab::Reflow => render_reflow_workspace(
                ui,
                &mut self.reflow_title,
                &mut self.reflow_category,
                &mut self.reflow_text,
                &mut pending_commands,
            ),
            WorkspaceTab::Stage => render_stage_workspace(
                ui,
                self.live_state.as_ref(),
                &mut self.stage_message_input,
                &mut self.stage_message_flash,
                &mut pending_commands,
            ),
            WorkspaceTab::Settings => render_settings_workspace(
                ui,
                &mut self.theme,
                self.locale_info.as_ref(),
                self.status.as_ref(),
                &mut pending_commands,
            ),
        });

        render_quick_search_modal(
            ctx,
            &mut self.quick_search,
            &self.shows,
            &mut pending_commands,
        );

        for cmd in pending_commands {
            self.dispatch(cmd);
        }
    }
}

impl eframe::App for OperatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render_ui(ctx);
    }
}
