//! `OperatorApp` binding `egui` workspaces and multi-window live outputs to
//! [`souffleur_control::ControlSurface`].

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use souffleur_compositor::compositor::ComposedFrame;
use souffleur_compositor::output::{MonitorBounds, MonitorInfo, OutputConfig, OutputTargetKind};
use souffleur_compositor::style::OutputStyle;
use souffleur_control::{
    Command, ControlSurface, HistorySnapshot, LiveStateSnapshot, LocaleInfoSnapshot,
    PlaybackSnapshot, Query, QueryResponse, StageLiveSnapshot, StatusSnapshot, StorageInfoSnapshot,
};
use souffleur_core::ids::{GroupId, ItemId, OutputId};
use souffleur_domain::overlay::Overlay;
use souffleur_domain::project::Project;
use souffleur_domain::show::{Show, ShowSummary};
use souffleur_domain::template::Template;
use souffleur_media::transport::PlaybackState;
use souffleur_render_vk::monitors::enumerate_windows_monitors;
use souffleur_storage::backup::BackupManifest;
use souffleur_storage::layout::{MachineLocalState, UiSessionState, WindowBounds};
use souffleur_storage::store::StorageStore;

use crate::canvas::{render_composed_frame, render_stage_confidence_view, TextureCache};
use crate::drawer::{render_asset_drawer, DrawerState};
use crate::shortcuts::{InputGuardState, KeyboardRouter, ShortcutAction, ShortcutKey};
use crate::workspaces::{
    render_history_controls, render_quick_search_modal, DrawerTab, QuickSearchState, UiTheme,
    WorkspaceTab,
};
use crate::ws_edit::{render_edit_workspace, EditWorkspaceState};
use crate::ws_reflow::render_reflow_workspace;
use crate::ws_settings::{render_settings_workspace, SettingsWorkspaceState};
use crate::ws_show::{render_show_workspace, ShowWorkspaceState};
use crate::ws_stage::render_stage_workspace;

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
    pub templates: Vec<Template>,
    pub overlays: Vec<Overlay>,
    pub history: Option<HistorySnapshot>,
    pub played_items: Vec<ItemId>,
    pub locale_info: Option<LocaleInfoSnapshot>,
    pub stage_snapshot: Option<StageLiveSnapshot>,
    pub storage_info: Option<StorageInfoSnapshot>,
    pub backups: Vec<BackupManifest>,
    pub monitors: Vec<MonitorInfo>,
    pub audience_output: OutputConfig,
    pub broadcast_output: OutputConfig,
    pub audience_frame: Option<ComposedFrame>,
    pub broadcast_frame: Option<ComposedFrame>,
    pub audience_window_open: bool,
    pub broadcast_window_open: bool,
    pub stage_window_open: bool,
    /// Disabled in headless harnesses where secondary OS viewports cannot spawn.
    pub enable_secondary_viewports: bool,
    pub active_tab: WorkspaceTab,
    pub drawer_open: bool,
    pub drawer_tab: DrawerTab,
    pub drawer_state: DrawerState,
    pub show_ws: ShowWorkspaceState,
    pub edit_ws: EditWorkspaceState,
    pub settings_ws: SettingsWorkspaceState,
    pub theme: UiTheme,
    pub quick_search: QuickSearchState,
    pub reflow_title: String,
    pub reflow_category: String,
    pub reflow_text: String,
    pub stage_message_input: String,
    pub stage_message_flash: bool,
    pub ime_composing: bool,
    pub last_error: Option<String>,
    textures: TextureCache,
    local_store: Option<StorageStore>,
    local_state: MachineLocalState,
    last_local_save: Instant,
    reload_token_path: Option<PathBuf>,
    reload_close_requested: bool,
}

impl OperatorApp {
    /// Creates an [`OperatorApp`] bound to `surface` and loads initial state.
    pub fn new(surface: Arc<dyn ControlSurface>) -> Self {
        let monitors = enumerate_windows_monitors();
        let target_monitor = monitors
            .iter()
            .find(|m| !m.primary)
            .or_else(|| monitors.first())
            .cloned()
            .unwrap_or(MonitorInfo {
                name: "DISPLAY1".to_string(),
                primary: true,
                bounds: MonitorBounds {
                    x: 0,
                    y: 0,
                    width: 1920,
                    height: 1080,
                    dpi_scale: 1.0,
                },
            });

        let audience_output = OutputConfig {
            id: OutputId::new(),
            name: "Main Projector".to_string(),
            enabled: true,
            style: OutputStyle::fullscreen_projector("Main Projector"),
            target: OutputTargetKind::PhysicalDisplay {
                monitor_name: target_monitor.name.clone(),
                bounds: target_monitor.bounds,
                always_on_top: false,
                identify_overlay: false,
            },
        };
        let broadcast_output = OutputConfig {
            id: OutputId::new(),
            name: "Broadcast Lower-Third".to_string(),
            enabled: true,
            style: OutputStyle::broadcast_lower_third("Broadcast Lower-Third"),
            target: OutputTargetKind::BroadcastAlpha {
                key_fill: true,
                premultiplied_alpha: false,
            },
        };

        let mut app = Self {
            surface,
            last_event_seq: 0,
            status: None,
            live_state: None,
            playback_state: None,
            projects: Vec::new(),
            shows: Vec::new(),
            active_show: None,
            templates: Vec::new(),
            overlays: Vec::new(),
            history: None,
            played_items: Vec::new(),
            locale_info: None,
            stage_snapshot: None,
            storage_info: None,
            backups: Vec::new(),
            monitors,
            audience_output,
            broadcast_output,
            audience_frame: None,
            broadcast_frame: None,
            audience_window_open: false,
            broadcast_window_open: false,
            stage_window_open: false,
            enable_secondary_viewports: false,
            active_tab: WorkspaceTab::Show,
            drawer_open: true,
            drawer_tab: DrawerTab::Shows,
            drawer_state: DrawerState::default(),
            show_ws: ShowWorkspaceState::default(),
            edit_ws: EditWorkspaceState::default(),
            settings_ws: SettingsWorkspaceState::default(),
            theme: UiTheme::Dark,
            quick_search: QuickSearchState::default(),
            reflow_title: "New Song".to_string(),
            reflow_category: "Worship".to_string(),
            reflow_text: "[Verse 1]\nLine one\n\n[Chorus]\nRefrain".to_string(),
            stage_message_input: String::new(),
            stage_message_flash: false,
            ime_composing: false,
            last_error: None,
            textures: TextureCache::default(),
            local_store: None,
            local_state: MachineLocalState::default(),
            last_local_save: Instant::now(),
            reload_token_path: None,
            reload_close_requested: false,
        };
        app.refresh_from_surface();
        app
    }

    /// Attaches machine-local storage for persisting window bounds and session state.
    pub fn attach_local_store(&mut self, store: StorageStore, state: MachineLocalState) {
        self.local_store = Some(store);
        self.local_state = state;
    }

    /// Configures an optional reload-sentinel file path watched for dev-time hot reload.
    pub fn set_reload_token_path(&mut self, path: Option<PathBuf>) {
        self.reload_token_path = path;
    }

    /// Captures current UI session state and viewport geometry into `local_state`.
    pub fn capture_local_state(&mut self, ctx: Option<&egui::Context>) {
        if let Some(ctx) = ctx {
            let (outer_rect, inner_rect, maximized) = ctx.input(|i| {
                let vp = i.viewport();
                (vp.outer_rect, vp.inner_rect, vp.maximized.unwrap_or(false))
            });
            let size = inner_rect.or(outer_rect).map(|r| r.size());
            let pos = outer_rect.or(inner_rect).map(|r| r.min);
            if let (Some(pos), Some(size)) = (pos, size) {
                if size.x >= 200.0 && size.y >= 200.0 {
                    self.local_state.window_bounds = Some(WindowBounds {
                        x: pos.x.round() as i32,
                        y: pos.y.round() as i32,
                        width: size.x.round() as u32,
                        height: size.y.round() as u32,
                        maximized,
                    });
                }
            }
        }

        self.local_state.ui_theme = self.theme.as_name().to_string();
        let active_show_id = self
            .live_state
            .as_ref()
            .and_then(|l| l.active_show_id)
            .or_else(|| self.active_show.as_ref().map(|s| s.id));
        let active_layout_id = self
            .live_state
            .as_ref()
            .and_then(|l| l.active_layout_id)
            .or_else(|| {
                self.active_show
                    .as_ref()
                    .and_then(|s| s.layouts.keys().next().copied())
            });
        let live_slide_index = self
            .live_state
            .as_ref()
            .and_then(|l| l.current_slide_index)
            .unwrap_or(0);
        let output_locked = self.live_state.as_ref().is_some_and(|l| l.output_locked);

        self.local_state.session = Some(UiSessionState {
            active_tab: self.active_tab.as_key().to_string(),
            drawer_open: self.drawer_open,
            drawer_tab: self.drawer_tab.as_key().to_string(),
            active_show_id,
            active_layout_id,
            live_slide_index,
            output_locked,
            audience_window_open: self.audience_window_open,
            broadcast_window_open: self.broadcast_window_open,
            stage_window_open: self.stage_window_open,
        });
    }

    /// Captures and persists machine-local UI session state if a store is attached.
    pub fn flush_local_state(&mut self, ctx: Option<&egui::Context>) {
        self.capture_local_state(ctx);
        if let Some(store) = &self.local_store {
            let _ = store.save_machine_local(&self.local_state);
        }
    }

    /// Restores UI workspace, drawer, active show/layout/slide, and secondary output toggles.
    pub fn restore_session(&mut self, session: &UiSessionState) {
        self.active_tab = WorkspaceTab::from_key(&session.active_tab);
        self.drawer_open = session.drawer_open;
        self.drawer_tab = DrawerTab::from_key(&session.drawer_tab);
        self.audience_window_open = session.audience_window_open;
        self.broadcast_window_open = session.broadcast_window_open;
        self.stage_window_open = session.stage_window_open;

        if let Some(show_id) = session.active_show_id {
            if self.shows.iter().any(|s| s.id == show_id) {
                let _ = self.surface.execute(Command::ActivateShow {
                    show_id,
                    layout_override: session.active_layout_id,
                    project_item_id: None,
                });
                if let Some(layout_id) = session.active_layout_id {
                    let _ = self
                        .surface
                        .execute(Command::SelectLayout { show_id, layout_id });
                }
                let _ = self.surface.execute(Command::JumpToSlide {
                    slide_index: session.live_slide_index,
                });
            }
        }
        let _ = self.surface.execute(Command::SetOutputLock {
            locked: session.output_locked,
        });
        self.refresh_from_surface();
    }

    /// Checks whether the dev hot-reload runner requested a graceful restart.
    pub fn poll_reload_token(&mut self, ctx: &egui::Context) {
        if self.reload_close_requested {
            return;
        }
        let Some(path) = &self.reload_token_path else {
            return;
        };
        if path.exists() {
            self.reload_close_requested = true;
            let _ = std::fs::remove_file(path);
            self.flush_local_state(Some(ctx));
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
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
        if let Ok(QueryResponse::Templates(t)) = self.surface.query(Query::ListTemplates) {
            self.templates = t;
        }
        if let Ok(QueryResponse::Overlays(o)) = self.surface.query(Query::ListOverlays) {
            self.overlays = o;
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
        if let Ok(QueryResponse::StageSnapshot(st)) = self.surface.query(Query::GetStageSnapshot) {
            self.stage_snapshot = Some(st);
        }
        if let Ok(QueryResponse::StorageInfo(si)) = self.surface.query(Query::GetStorageInfo) {
            self.storage_info = Some(si);
        }
        if let Ok(QueryResponse::Backups(b)) = self.surface.query(Query::ListBackups) {
            self.backups = b;
        }
        self.refresh_composed_frames();
    }

    fn refresh_composed_frames(&mut self) {
        if let Ok(QueryResponse::ComposedFrame(f)) = self.surface.query(Query::ComposeOutputFrame {
            output: Box::new(self.audience_output.clone()),
        }) {
            self.audience_frame = Some(f);
        }
        if let Ok(QueryResponse::ComposedFrame(f)) = self.surface.query(Query::ComposeOutputFrame {
            output: Box::new(self.broadcast_output.clone()),
        }) {
            self.broadcast_frame = Some(f);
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
                self.dispatch(*cmd);
                true
            }
            Some(ShortcutAction::ToggleQuickSearch) => {
                self.quick_search.open = !self.quick_search.open;
                true
            }
            None => false,
        }
    }

    fn thumb_cache_dir(&self) -> PathBuf {
        self.storage_info
            .as_ref()
            .and_then(|s| s.local_root.as_ref())
            .map(|p| PathBuf::from(p).join("thumbnails"))
            .unwrap_or_else(|| std::env::temp_dir().join("souffleur_thumbnails"))
    }

    /// Renders the complete operator UI (and optional secondary live output windows) for one frame.
    pub fn render_ui(&mut self, ctx: &egui::Context) {
        self.poll_reload_token(ctx);
        self.theme.apply_to_egui(ctx);
        let _ = self.surface.execute(Command::TickPlayback);
        self.refresh_composed_frames();
        if let Ok(QueryResponse::StageSnapshot(st)) = self.surface.query(Query::GetStageSnapshot) {
            self.stage_snapshot = Some(st);
        }

        let text_focused = ctx.wants_keyboard_input()
            || (self.active_tab == WorkspaceTab::Edit && self.edit_ws.editing_item_id.is_some());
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
            if !i.modifiers.ctrl && !i.modifiers.alt && !i.modifiers.command {
                for (key, ch) in [
                    (egui::Key::V, 'V'),
                    (egui::Key::C, 'C'),
                    (egui::Key::B, 'B'),
                    (egui::Key::P, 'P'),
                    (egui::Key::I, 'I'),
                    (egui::Key::O, 'O'),
                    (egui::Key::T, 'T'),
                ] {
                    if i.key_pressed(key) {
                        detected_keys.push(ShortcutKey::GroupChar(ch));
                    }
                }
            }
        });
        for key in detected_keys {
            self.handle_shortcut(key, text_focused);
        }

        let now_secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let wall_clock = format!(
            "{:02}:{:02}:{:02}",
            (now_secs / 3600) % 24,
            (now_secs / 60) % 60,
            now_secs % 60
        );
        let flash_on = (now_secs % 2) == 0;
        let timer_remaining = self
            .stage_snapshot
            .as_ref()
            .and_then(|s| s.timer_remaining_secs);

        let mut pending_commands: Vec<Command> = Vec::new();

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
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
                ui.separator();
                ui.toggle_value(&mut self.audience_window_open, "Audience Output");
                ui.toggle_value(&mut self.broadcast_window_open, "Broadcast Output");
                ui.toggle_value(&mut self.stage_window_open, "Stage Output");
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
            let cache_dir = self.thumb_cache_dir();
            egui::TopBottomPanel::bottom("asset_drawer")
                .resizable(true)
                .default_height(175.0)
                .show(ctx, |ui| {
                    render_asset_drawer(
                        ui,
                        &mut self.drawer_tab,
                        &mut self.drawer_state,
                        &self.shows,
                        self.active_show.as_ref(),
                        &self.overlays,
                        &self.templates,
                        self.live_state.as_ref(),
                        cache_dir,
                        &mut self.textures,
                        &mut pending_commands,
                    );
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| match self.active_tab {
            WorkspaceTab::Show => render_show_workspace(
                ui,
                &mut self.show_ws,
                &self.projects,
                &self.shows,
                self.active_show.as_ref(),
                self.live_state.as_ref(),
                self.playback_state.as_ref(),
                &self.played_items,
                self.audience_frame.as_ref(),
                self.broadcast_frame.as_ref(),
                timer_remaining,
                &wall_clock,
                &mut self.textures,
                &mut pending_commands,
            ),
            WorkspaceTab::Edit => render_edit_workspace(
                ui,
                &mut self.edit_ws,
                self.active_show.as_ref(),
                &mut pending_commands,
            ),
            WorkspaceTab::Reflow => render_reflow_workspace(
                ui,
                &mut self.reflow_title,
                &mut self.reflow_category,
                &mut self.reflow_text,
                self.active_show.as_ref(),
                &mut pending_commands,
            ),
            WorkspaceTab::Stage => render_stage_workspace(
                ui,
                self.stage_snapshot.as_ref(),
                &mut self.stage_message_input,
                &mut self.stage_message_flash,
                &mut self.stage_window_open,
                &wall_clock,
                flash_on,
                &mut pending_commands,
            ),
            WorkspaceTab::Settings => render_settings_workspace(
                ui,
                &mut self.settings_ws,
                &mut self.theme,
                self.locale_info.as_ref(),
                self.status.as_ref(),
                self.storage_info.as_ref(),
                &self.backups,
                &self.monitors,
                &mut self.audience_output,
                &mut self.broadcast_output,
                &mut self.audience_window_open,
                &mut self.broadcast_window_open,
                &mut self.stage_window_open,
                self.active_show.as_ref(),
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

        if self.enable_secondary_viewports {
            self.render_secondary_viewports(ctx, timer_remaining, &wall_clock, flash_on);
        }

        let animating = self
            .audience_frame
            .as_ref()
            .and_then(|f| f.slide.as_ref())
            .is_some_and(|s| s.transform.progress < 1.0)
            || timer_remaining.is_some()
            || self
                .playback_state
                .as_ref()
                .is_some_and(|p| p.audio.state == PlaybackState::Playing);
        if animating
            || self.audience_window_open
            || self.broadcast_window_open
            || self.stage_window_open
        {
            ctx.request_repaint_after(Duration::from_millis(33));
        } else if self.reload_token_path.is_some() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }

        if self.last_local_save.elapsed() >= Duration::from_millis(500) {
            self.flush_local_state(Some(ctx));
            self.last_local_save = Instant::now();
        }
    }

    fn render_secondary_viewports(
        &mut self,
        ctx: &egui::Context,
        timer_remaining: Option<u64>,
        wall_clock: &str,
        flash_on: bool,
    ) {
        if self.audience_window_open {
            let mut open = true;
            let frame_opt = self.audience_frame.clone();
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("souffleur_audience_output"),
                egui::ViewportBuilder::default()
                    .with_title("souffleur — Audience Output")
                    .with_inner_size([960.0, 540.0]),
                |ctx, _class| {
                    if ctx.input(|i| i.viewport().close_requested()) {
                        open = false;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            let rect = ui.max_rect();
                            if let Some(frame) = &frame_opt {
                                render_composed_frame(
                                    ui,
                                    rect,
                                    frame,
                                    &mut self.textures,
                                    false,
                                    timer_remaining,
                                    wall_clock,
                                );
                            }
                        });
                },
            );
            if !open {
                self.audience_window_open = false;
            }
        }

        if self.broadcast_window_open {
            let mut open = true;
            let frame_opt = self.broadcast_frame.clone();
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("souffleur_broadcast_output"),
                egui::ViewportBuilder::default()
                    .with_title("souffleur — Broadcast Lower-Third (Alpha)")
                    .with_inner_size([960.0, 540.0])
                    .with_transparent(true),
                |ctx, _class| {
                    if ctx.input(|i| i.viewport().close_requested()) {
                        open = false;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            let rect = ui.max_rect();
                            if let Some(frame) = &frame_opt {
                                render_composed_frame(
                                    ui,
                                    rect,
                                    frame,
                                    &mut self.textures,
                                    true,
                                    timer_remaining,
                                    wall_clock,
                                );
                            }
                        });
                },
            );
            if !open {
                self.broadcast_window_open = false;
            }
        }

        if self.stage_window_open {
            let mut open = true;
            let stage_opt = self.stage_snapshot.clone();
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("souffleur_stage_output"),
                egui::ViewportBuilder::default()
                    .with_title("souffleur — Stage Confidence Display")
                    .with_inner_size([960.0, 540.0]),
                |ctx, _class| {
                    if ctx.input(|i| i.viewport().close_requested()) {
                        open = false;
                    }
                    egui::CentralPanel::default()
                        .frame(egui::Frame::NONE)
                        .show(ctx, |ui| {
                            let rect = ui.max_rect();
                            if let Some(stage) = &stage_opt {
                                render_stage_confidence_view(ui, rect, stage, wall_clock, flash_on);
                            }
                        });
                },
            );
            if !open {
                self.stage_window_open = false;
            }
        }
    }
}

impl eframe::App for OperatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render_ui(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.flush_local_state(None);
    }
}
