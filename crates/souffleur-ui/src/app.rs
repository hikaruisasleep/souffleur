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
use souffleur_domain::project::{Project, ProjectItemKind};
use souffleur_domain::show::{Show, ShowSummary, Slide};
use souffleur_domain::template::Template;
use souffleur_media::transport::PlaybackState;
use souffleur_render_vk::monitors::enumerate_windows_monitors;
use souffleur_storage::backup::BackupManifest;
use souffleur_storage::layout::{
    DisplayAssignment, KeyBindingsConfig, MachineLocalState, OutputMonitorRouting, UiSessionState,
    WindowBounds,
};
use souffleur_storage::store::StorageStore;

use crate::canvas::{render_composed_frame, render_stage_confidence_view, TextureCache};
use crate::drawer::{render_asset_drawer, DrawerState};
use crate::shortcuts::{
    format_egui_key, resolve_group_jump_key, InputGuardState, KeyboardRouter, ShortcutAction,
    ShortcutKey,
};
use crate::workspaces::{
    panel_frame, render_history_controls, render_import_show_modal, render_quick_search_modal,
    DrawerTab, ImportShowModalState, QuickSearchState, UiTheme, WorkspaceTab,
};
use crate::ws_edit::{
    clone_item_with_fresh_id, clone_slide_with_fresh_ids, render_edit_workspace, EditWorkspaceState,
};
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
    pub slide_clipboard: Vec<Slide>,
    pub theme: UiTheme,
    pub quick_search: QuickSearchState,
    pub import_modal: ImportShowModalState,
    pub pending_add_new_show_to_project: bool,
    pub keybindings: KeyBindingsConfig,
    pub output_routing: OutputMonitorRouting,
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
            slide_clipboard: Vec::new(),
            theme: UiTheme::Dark,
            quick_search: QuickSearchState::default(),
            import_modal: ImportShowModalState::default(),
            pending_add_new_show_to_project: false,
            keybindings: KeyBindingsConfig::default(),
            output_routing: OutputMonitorRouting::default(),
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
        self.keybindings = state.keybindings.clone();
        self.output_routing = state.output_routing.clone();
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

        self.local_state.keybindings = self.keybindings.clone();
        self.local_state.output_routing = self.output_routing.clone();
        self.local_state.display_assignments = [
            (
                self.audience_output.id,
                self.output_routing.audience_monitor.as_deref(),
            ),
            (
                self.broadcast_output.id,
                self.output_routing.broadcast_monitor.as_deref(),
            ),
        ]
        .into_iter()
        .filter_map(|(output_id, mon_name)| {
            let name = mon_name?;
            let mon = self.monitors.iter().find(|m| m.name == name)?;
            Some(DisplayAssignment {
                output_id,
                monitor_name: name.to_string(),
                bounds: WindowBounds {
                    x: mon.bounds.x,
                    y: mon.bounds.y,
                    width: mon.bounds.width,
                    height: mon.bounds.height,
                    maximized: false,
                },
            })
        })
        .collect();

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
        let is_new_show_cmd = matches!(
            command,
            Command::CreateShow { .. }
                | Command::ImportPlainTextLyrics { .. }
                | Command::ImportTextFile { .. }
                | Command::ImportPdfShow { .. }
        );
        let prev_show_ids: std::collections::HashSet<_> = self.shows.iter().map(|s| s.id).collect();
        let mut import_err = false;

        match self.surface.execute(command) {
            Ok(_) => {
                self.last_error = None;
                self.refresh_from_surface();
                if is_new_show_cmd {
                    if let Some(new_id) = self
                        .shows
                        .iter()
                        .find(|s| !prev_show_ids.contains(&s.id))
                        .map(|s| s.id)
                    {
                        let _ = self.surface.execute(Command::ActivateShow {
                            show_id: new_id,
                            layout_override: None,
                            project_item_id: None,
                        });
                        if self.pending_add_new_show_to_project {
                            self.pending_add_new_show_to_project = false;
                            if let Some(project_id) = self
                                .show_ws
                                .selected_project_id
                                .or_else(|| self.projects.first().map(|p| p.id))
                            {
                                let _ = self.surface.execute(Command::AddProjectItem {
                                    project_id,
                                    item: ProjectItemKind::Show {
                                        show_id: new_id,
                                        layout_override: None,
                                    },
                                });
                            }
                        }
                        self.refresh_from_surface();
                    }
                }
            }
            Err(err) => {
                import_err = is_new_show_cmd;
                self.last_error = Some(err.to_string());
                if is_new_show_cmd {
                    self.pending_add_new_show_to_project = false;
                }
            }
        }
        if import_err {
            self.import_modal.error = self.last_error.clone();
            self.import_modal.open = true;
        }
    }

    /// Switches immediately to Show mode (`Ctrl+S`), finishing any active inline text edit.
    pub fn switch_to_show_mode(&mut self) {
        self.edit_ws.editing_item_id = None;
        self.edit_ws.focus_inline_editor = false;
        self.active_tab = WorkspaceTab::Show;
    }

    /// Copies the current Show slide selection (or active Edit item/slide) into the clipboard.
    pub fn copy_selection(&mut self) -> bool {
        let Some(show) = &self.active_show else {
            return false;
        };
        let resolved =
            show.resolve_layout(self.live_state.as_ref().and_then(|l| l.active_layout_id));
        match self.active_tab {
            WorkspaceTab::Show => {
                let selected: std::collections::HashSet<_> =
                    self.show_ws.selected_slide_ids.iter().copied().collect();
                let mut copied: Vec<Slide> = resolved
                    .iter()
                    .filter(|r| selected.contains(&r.slide_id))
                    .map(|r| r.slide.clone())
                    .collect();
                if copied.is_empty() {
                    if let Some(live_idx) =
                        self.live_state.as_ref().and_then(|l| l.current_slide_index)
                    {
                        if let Some(rs) = resolved.get(live_idx) {
                            copied.push(rs.slide.clone());
                        }
                    }
                }
                if copied.is_empty() {
                    return false;
                }
                self.slide_clipboard = copied;
                true
            }
            WorkspaceTab::Edit => {
                let current_rs = resolved
                    .iter()
                    .find(|r| Some(r.slide_id) == self.edit_ws.selected_slide_id)
                    .or_else(|| resolved.first());
                let Some(rs) = current_rs else {
                    return false;
                };
                if let Some(item_id) = self.edit_ws.selected_item_id {
                    if let Some(item) = rs.slide.items.iter().find(|i| i.id == item_id) {
                        self.edit_ws.item_clipboard = Some(item.clone());
                        return true;
                    }
                }
                self.slide_clipboard = vec![rs.slide.clone()];
                true
            }
            _ => false,
        }
    }

    /// Pastes the clipboard into the active Show or Edit workspace (`Ctrl+V`).
    pub fn paste_clipboard(&mut self) -> bool {
        let Some(show) = self.active_show.clone() else {
            return false;
        };
        let resolved =
            show.resolve_layout(self.live_state.as_ref().and_then(|l| l.active_layout_id));
        match self.active_tab {
            WorkspaceTab::Show => {
                if self.slide_clipboard.is_empty() {
                    return false;
                }
                let selected: std::collections::HashSet<_> =
                    self.show_ws.selected_slide_ids.iter().copied().collect();
                let anchor_rs = resolved
                    .iter()
                    .rfind(|r| selected.contains(&r.slide_id))
                    .or_else(|| {
                        self.live_state
                            .as_ref()
                            .and_then(|l| l.current_slide_index)
                            .and_then(|idx| resolved.get(idx))
                    })
                    .or_else(|| resolved.last());
                let Some(rs) = anchor_rs else {
                    return false;
                };
                let pasted: Vec<Slide> = self
                    .slide_clipboard
                    .iter()
                    .map(clone_slide_with_fresh_ids)
                    .collect();
                self.show_ws.selected_slide_ids = pasted.iter().map(|s| s.id).collect();
                self.dispatch(Command::InsertSlides {
                    show_id: show.id,
                    group_id: rs.group_id,
                    after_slide_id: Some(rs.slide_id),
                    slides: pasted,
                });
                true
            }
            WorkspaceTab::Edit => {
                let current_rs = resolved
                    .iter()
                    .find(|r| Some(r.slide_id) == self.edit_ws.selected_slide_id)
                    .or_else(|| resolved.first());
                let Some(rs) = current_rs else {
                    return false;
                };
                if self.edit_ws.selected_item_id.is_some() {
                    if let Some(clip) = &self.edit_ws.item_clipboard {
                        let pasted = clone_item_with_fresh_id(clip, (32.0, 32.0));
                        self.edit_ws.selected_item_id = Some(pasted.id);
                        self.dispatch(Command::AddSlideItem {
                            show_id: show.id,
                            group_id: rs.group_id,
                            slide_id: rs.slide_id,
                            item: pasted,
                        });
                        return true;
                    }
                }
                if self.slide_clipboard.is_empty() {
                    return false;
                }
                let pasted: Vec<Slide> = self
                    .slide_clipboard
                    .iter()
                    .map(clone_slide_with_fresh_ids)
                    .collect();
                if let Some(first) = pasted.first() {
                    self.edit_ws.selected_slide_id = Some(first.id);
                }
                self.dispatch(Command::InsertSlides {
                    show_id: show.id,
                    group_id: rs.group_id,
                    after_slide_id: Some(rs.slide_id),
                    slides: pasted,
                });
                true
            }
            _ => false,
        }
    }

    /// Deletes the selected slides in Show mode or selected item/slide in Edit mode (`Delete`).
    pub fn delete_selection(&mut self) -> bool {
        let Some(show) = self.active_show.clone() else {
            return false;
        };
        let resolved =
            show.resolve_layout(self.live_state.as_ref().and_then(|l| l.active_layout_id));
        match self.active_tab {
            WorkspaceTab::Show => {
                if self.show_ws.selected_slide_ids.is_empty() {
                    return false;
                }
                let selected: std::collections::HashSet<_> =
                    self.show_ws.selected_slide_ids.iter().copied().collect();
                let targets: Vec<(GroupId, souffleur_core::ids::SlideId)> = resolved
                    .iter()
                    .filter(|r| selected.contains(&r.slide_id))
                    .map(|r| (r.group_id, r.slide_id))
                    .collect();
                if targets.is_empty() || targets.len() >= resolved.len() {
                    return false;
                }
                self.show_ws.selected_slide_ids.clear();
                self.dispatch(Command::RemoveSlides {
                    show_id: show.id,
                    targets,
                });
                true
            }
            WorkspaceTab::Edit => {
                if self.edit_ws.editing_item_id.is_some() {
                    return false;
                }
                let current_rs = resolved
                    .iter()
                    .find(|r| Some(r.slide_id) == self.edit_ws.selected_slide_id)
                    .or_else(|| resolved.first());
                let Some(rs) = current_rs else {
                    return false;
                };
                if let Some(item_id) = self.edit_ws.selected_item_id {
                    if rs.slide.items.iter().any(|i| i.id == item_id) {
                        self.edit_ws.selected_item_id = None;
                        self.dispatch(Command::RemoveSlideItem {
                            show_id: show.id,
                            group_id: rs.group_id,
                            slide_id: rs.slide_id,
                            item_id,
                        });
                        return true;
                    }
                }
                if resolved.len() > 1 {
                    self.dispatch(Command::RemoveSlide {
                        show_id: show.id,
                        group_id: rs.group_id,
                        slide_id: rs.slide_id,
                    });
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    /// Routes a keyboard shortcut with explicit text-input and IME guards.
    pub fn handle_shortcut(&mut self, key: ShortcutKey, text_input_focused: bool) -> bool {
        let guard = InputGuardState {
            text_input_focused,
            ime_composing: self.ime_composing,
            modal_open: self.quick_search.open || self.import_modal.open,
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

    /// Routes a named keypress through the active [`KeyBindingsConfig`], per-slide hotkeys,
    /// and group jump bindings.
    pub fn handle_shortcut_key_name(
        &mut self,
        key_name: &str,
        ctrl: bool,
        text_input_focused: bool,
    ) -> bool {
        let guard = InputGuardState {
            text_input_focused,
            ime_composing: self.ime_composing,
            modal_open: self.quick_search.open
                || self.import_modal.open
                || self.show_ws.hotkey_capture.is_some(),
        };
        let slide_hotkeys: Vec<(String, usize)> = self
            .active_show
            .as_ref()
            .map(|show| {
                let layout_id = self.live_state.as_ref().and_then(|l| l.active_layout_id);
                show.resolve_layout(layout_id)
                    .into_iter()
                    .enumerate()
                    .filter_map(|(idx, rs)| {
                        rs.slide
                            .hotkey
                            .map(|ch| (ch.to_ascii_uppercase().to_string(), idx))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let group_bindings: Vec<(String, GroupId)> = self
            .active_show
            .as_ref()
            .map(|show| {
                show.groups
                    .values()
                    .filter_map(|g| {
                        resolve_group_jump_key(&g.name, g.shortcut, &self.keybindings)
                            .map(|k| (k, g.id))
                    })
                    .collect()
            })
            .unwrap_or_default();

        match KeyboardRouter::route_with_slide_hotkeys(
            key_name,
            ctrl,
            guard,
            &self.keybindings,
            &slide_hotkeys,
            &group_bindings,
        ) {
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
            || (self.active_tab == WorkspaceTab::Edit && self.edit_ws.editing_item_id.is_some())
            || (self.active_tab == WorkspaceTab::Settings
                && self.settings_ws.capturing_binding.is_some())
            || self.show_ws.hotkey_capture.is_some();
        let mut detected_keys: Vec<(&'static str, bool)> = Vec::new();
        let mut req_copy = false;
        let mut req_paste = false;
        let mut req_delete = false;
        let mut req_show_mode = false;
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
                if let egui::Event::Copy = event {
                    req_copy = true;
                }
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                {
                    let ctrl = modifiers.ctrl || modifiers.command;
                    if ctrl && *key == egui::Key::C {
                        req_copy = true;
                        continue;
                    }
                    if ctrl && *key == egui::Key::V {
                        req_paste = true;
                        continue;
                    }
                    if ctrl && *key == egui::Key::S {
                        req_show_mode = true;
                        continue;
                    }
                    if !ctrl && !modifiers.alt && *key == egui::Key::Delete {
                        req_delete = true;
                        continue;
                    }
                    if let Some(name) = format_egui_key(*key) {
                        detected_keys.push((name, ctrl));
                    }
                }
            }
        });
        if req_show_mode
            && !self.quick_search.open
            && !self.import_modal.open
            && self.settings_ws.capturing_binding.is_none()
            && self.show_ws.hotkey_capture.is_none()
        {
            self.switch_to_show_mode();
        }
        let modal_or_ime = text_focused
            || self.ime_composing
            || self.quick_search.open
            || self.import_modal.open
            || self.show_ws.hotkey_capture.is_some();
        if !modal_or_ime {
            if req_copy {
                self.copy_selection();
            }
            if req_paste {
                self.paste_clipboard();
            }
            if req_delete {
                self.delete_selection();
            }
        }
        for (key_name, ctrl) in detected_keys {
            self.handle_shortcut_key_name(key_name, ctrl, text_focused);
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

        let palette = self.theme.palette();
        let mut pending_commands: Vec<Command> = Vec::new();

        egui::TopBottomPanel::top("top_bar")
            .frame(panel_frame(
                palette.toolbar_bg,
                palette.seam_border,
                egui::Margin::symmetric(10, 6),
            ))
            .show(ctx, |ui| {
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
                    if ui.button("+ New / Import").clicked() {
                        self.import_modal.open = true;
                        self.import_modal.error = None;
                    }
                    if ui.button("Quick Search (Ctrl+K)").clicked() {
                        self.quick_search.open = !self.quick_search.open;
                    }
                    ui.separator();
                    let aud_tip = match &self.output_routing.audience_monitor {
                        Some(m) => format!("Borderless fullscreen on {m}"),
                        None => "Separate window (configure monitor in Settings)".to_string(),
                    };
                    let aud_label = if self.audience_window_open {
                        "● Audience Output"
                    } else {
                        "○ Audience Output"
                    };
                    ui.toggle_value(&mut self.audience_window_open, aud_label)
                        .on_hover_text(aud_tip);
                    let bcast_tip = match &self.output_routing.broadcast_monitor {
                        Some(m) => format!("Borderless fullscreen on {m}"),
                        None => "Separate window (configure monitor in Settings)".to_string(),
                    };
                    let bcast_label = if self.broadcast_window_open {
                        "● Broadcast Output"
                    } else {
                        "○ Broadcast Output"
                    };
                    ui.toggle_value(&mut self.broadcast_window_open, bcast_label)
                        .on_hover_text(bcast_tip);
                    let stage_tip = match &self.output_routing.stage_monitor {
                        Some(m) => format!("Borderless fullscreen on {m}"),
                        None => "Separate window (configure monitor in Settings)".to_string(),
                    };
                    let stage_label = if self.stage_window_open {
                        "● Stage Output"
                    } else {
                        "○ Stage Output"
                    };
                    ui.toggle_value(&mut self.stage_window_open, stage_label)
                        .on_hover_text(stage_tip);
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
                .frame(panel_frame(
                    palette.drawer_bg,
                    palette.seam_border,
                    egui::Margin::symmetric(10, 8),
                ))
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
                        palette,
                        &mut self.import_modal.open,
                        &mut pending_commands,
                    );
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(palette.canvas_well_bg))
            .show(ctx, |ui| match self.active_tab {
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
                    &self.keybindings,
                    timer_remaining,
                    &wall_clock,
                    &mut self.textures,
                    palette,
                    &mut self.slide_clipboard,
                    &mut self.import_modal.open,
                    &mut pending_commands,
                ),
                WorkspaceTab::Edit => render_edit_workspace(
                    ui,
                    &mut self.edit_ws,
                    self.active_show.as_ref(),
                    &mut self.textures,
                    timer_remaining,
                    &wall_clock,
                    palette,
                    &mut self.slide_clipboard,
                    &mut pending_commands,
                ),
                WorkspaceTab::Reflow => render_reflow_workspace(
                    ui,
                    &mut self.reflow_title,
                    &mut self.reflow_category,
                    &mut self.reflow_text,
                    self.active_show.as_ref(),
                    palette,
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
                    palette,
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
                    &mut self.monitors,
                    &mut self.output_routing,
                    &mut self.keybindings,
                    &mut self.audience_output,
                    &mut self.broadcast_output,
                    &mut self.audience_window_open,
                    &mut self.broadcast_window_open,
                    &mut self.stage_window_open,
                    self.active_show.as_ref(),
                    palette,
                    &mut pending_commands,
                ),
            });

        render_quick_search_modal(
            ctx,
            &mut self.quick_search,
            &self.shows,
            &mut pending_commands,
        );
        if render_import_show_modal(ctx, &mut self.import_modal, &mut pending_commands) {
            self.pending_add_new_show_to_project = true;
        }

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
        let ppp = ctx.pixels_per_point();

        if self.audience_window_open {
            let mut open = true;
            let frame_opt = self.audience_frame.clone();
            let mon_name = self.output_routing.audience_monitor.as_deref();
            let assigned = mon_name.and_then(|n| self.monitors.iter().find(|m| m.name == n));
            let (builder, _) =
                resolve_output_viewport_spec("souffleur — Audience Output", false, assigned, ppp);
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of(("souffleur_audience_output", mon_name)),
                builder,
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
            let mon_name = self.output_routing.broadcast_monitor.as_deref();
            let assigned = mon_name.and_then(|n| self.monitors.iter().find(|m| m.name == n));
            let (builder, _) = resolve_output_viewport_spec(
                "souffleur — Broadcast Lower-Third (Alpha)",
                true,
                assigned,
                ppp,
            );
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of(("souffleur_broadcast_output", mon_name)),
                builder,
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
            let mon_name = self.output_routing.stage_monitor.as_deref();
            let assigned = mon_name.and_then(|n| self.monitors.iter().find(|m| m.name == n));
            let (builder, _) = resolve_output_viewport_spec(
                "souffleur — Stage Confidence Display",
                false,
                assigned,
                ppp,
            );
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of(("souffleur_stage_output", mon_name)),
                builder,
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

/// Builds a secondary output [`egui::ViewportBuilder`] for either borderless fullscreen
/// on an assigned physical monitor or a fallback separate window when unassigned.
pub fn resolve_output_viewport_spec(
    title: &str,
    transparent: bool,
    assigned_monitor: Option<&MonitorInfo>,
    pixels_per_point: f32,
) -> (egui::ViewportBuilder, bool) {
    let mut builder = egui::ViewportBuilder::default().with_title(title);
    if transparent {
        builder = builder.with_transparent(true);
    }
    if let Some(mon) = assigned_monitor {
        let ppp = pixels_per_point.max(0.5);
        builder = builder
            .with_decorations(false)
            .with_position([mon.bounds.x as f32 / ppp, mon.bounds.y as f32 / ppp])
            .with_inner_size([
                (mon.bounds.width as f32 / ppp).max(320.0),
                (mon.bounds.height as f32 / ppp).max(240.0),
            ])
            .with_always_on_top();
        (builder, true)
    } else {
        (builder.with_inner_size([960.0, 540.0]), false)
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
