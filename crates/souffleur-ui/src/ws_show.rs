//! Show (Live Control) workspace: resizable project playlist, layout builder,
//! 16:9 slide grid with box-selection and active-vs-selected separation,
//! dual live output previews, layer clear bar, and media/audio transport.

use std::collections::{BTreeMap, HashSet};

use egui::{Color32, Pos2, Rect as EguiRect, Sense, Stroke, Vec2};
use souffleur_compositor::compositor::ComposedFrame;
use souffleur_control::{Command, LayerKind, LiveStateSnapshot, PlaybackSnapshot};
use souffleur_core::ids::{GroupId, ItemId, ProjectId, ShowId, SlideId};
use souffleur_domain::color::ColorRgba;
use souffleur_domain::project::{Project, ProjectItemKind};
use souffleur_domain::show::{Show, ShowSummary, Slide};
use souffleur_media::transport::{MediaLayerTarget, PlaybackState};
use souffleur_storage::layout::KeyBindingsConfig;

use crate::canvas::{render_composed_frame, render_slide_card, TextureCache};
use crate::shortcuts::{format_egui_key, resolve_group_jump_key};
use crate::workspaces::{
    panel_frame, render_slide_group_menu_items, section_card_frame, section_header_bar, UiPalette,
};
use crate::ws_edit::clone_slide_with_fresh_ids;

/// Pending per-slide hotkey capture dialog state in Show mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HotkeyCaptureState {
    pub show_id: ShowId,
    pub group_id: GroupId,
    pub slide_id: SlideId,
    pub slide_number: usize,
    pub current_hotkey: Option<char>,
}

#[derive(Default)]
pub struct ShowWorkspaceState {
    pub selected_project_id: Option<ProjectId>,
    pub new_project_name: String,
    pub new_section_name: String,
    pub new_layout_name: String,
    pub draft_layout_groups: Vec<GroupId>,
    pub custom_group_name: String,
    pub selected_slide_ids: Vec<SlideId>,
    pub selection_anchor: Option<usize>,
    pub marquee_origin: Option<Pos2>,
    pub marquee_rect: Option<EguiRect>,
    pub adding_project: bool,
    pub adding_section: bool,
    pub hotkey_capture: Option<HotkeyCaptureState>,
}

#[allow(clippy::too_many_arguments)]
pub fn render_show_workspace(
    ui: &mut egui::Ui,
    state: &mut ShowWorkspaceState,
    projects: &[Project],
    shows: &[ShowSummary],
    active_show: Option<&Show>,
    live_state: Option<&LiveStateSnapshot>,
    playback_state: Option<&PlaybackSnapshot>,
    played_items: &[ItemId],
    audience_frame: Option<&ComposedFrame>,
    broadcast_frame: Option<&ComposedFrame>,
    keybindings: &KeyBindingsConfig,
    timer_remaining_secs: Option<u64>,
    wall_clock: &str,
    textures: &mut TextureCache,
    palette: UiPalette,
    slide_clipboard: &mut Vec<Slide>,
    open_import_modal: &mut bool,
    commands: &mut Vec<Command>,
) {
    let show_titles: BTreeMap<ShowId, String> =
        shows.iter().map(|s| (s.id, s.title.clone())).collect();

    if state.selected_project_id.is_none() {
        state.selected_project_id = projects.first().map(|p| p.id);
    }

    egui::SidePanel::left("show_projects_panel")
        .resizable(true)
        .default_width(240.0)
        .width_range(160.0..=460.0)
        .frame(panel_frame(
            palette.sidebar_bg,
            palette.seam_border,
            egui::Margin::same(8),
        ))
        .show_inside(ui, |ui| {
            section_header_bar(ui, palette, "PROJECTS", |ui| {
                let toggle_lbl = if state.adding_project {
                    "Cancel"
                } else {
                    "+ New"
                };
                if ui.small_button(toggle_lbl).clicked() {
                    state.adding_project = !state.adding_project;
                }
            });
            if state.adding_project {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut state.new_project_name)
                            .desired_width((ui.available_width() - 48.0).max(80.0))
                            .hint_text("Project name"),
                    );
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.small_button("Add").clicked() || enter {
                        let name = if state.new_project_name.trim().is_empty() {
                            "Sunday Service".to_string()
                        } else {
                            state.new_project_name.trim().to_string()
                        };
                        commands.push(Command::CreateProject {
                            name,
                            folder_id: None,
                        });
                        state.new_project_name.clear();
                        state.adding_project = false;
                    }
                });
            }
            ui.add_space(4.0);
            for p in projects {
                let selected = state.selected_project_id == Some(p.id);
                let row_text = format!("{}  ({})", p.name, p.items.len());
                if ui
                    .add_sized(
                        [ui.available_width(), 22.0],
                        egui::SelectableLabel::new(selected, row_text),
                    )
                    .clicked()
                {
                    state.selected_project_id = Some(p.id);
                }
            }

            ui.add_space(8.0);

            if let Some(proj) = projects
                .iter()
                .find(|p| Some(p.id) == state.selected_project_id)
                .or_else(|| projects.first())
            {
                let items_hdr = format!("{} ITEMS", proj.items.len());
                section_header_bar(ui, palette, &items_hdr, |ui| {
                    if ui
                        .small_button(if state.adding_section {
                            "Cancel"
                        } else {
                            "+ Sec"
                        })
                        .clicked()
                    {
                        state.adding_section = !state.adding_section;
                    }
                    if let Some(show) = active_show {
                        if ui.small_button("+ Show").clicked() {
                            commands.push(Command::AddProjectItem {
                                project_id: proj.id,
                                item: ProjectItemKind::Show {
                                    show_id: show.id,
                                    layout_override: None,
                                },
                            });
                        }
                    }
                });
                if state.adding_section {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut state.new_section_name)
                                .desired_width((ui.available_width() - 48.0).max(80.0))
                                .hint_text("Section header"),
                        );
                        let enter =
                            resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if ui.small_button("Add").clicked() || enter {
                            let label = if state.new_section_name.trim().is_empty() {
                                "Section".to_string()
                            } else {
                                state.new_section_name.trim().to_string()
                            };
                            commands.push(Command::AddProjectItem {
                                project_id: proj.id,
                                item: ProjectItemKind::Section {
                                    label,
                                    color: ColorRgba::new(59, 130, 246, 255),
                                },
                            });
                            state.new_section_name.clear();
                            state.adding_section = false;
                        }
                    });
                }
                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .id_salt("project_items_scroll")
                    .show(ui, |ui| {
                        if proj.items.is_empty() {
                            ui.small("No items in this project yet.");
                        }
                        for (idx, item) in proj.items.iter().enumerate() {
                            let played = played_items.contains(&item.id);
                            let resp = match &item.kind {
                                ProjectItemKind::Section { label, color } => {
                                    let c = Color32::from_rgb(color.r, color.g, color.b);
                                    egui::Frame::NONE
                                        .fill(c.gamma_multiply(0.22))
                                        .stroke(Stroke::new(1.0, c))
                                        .corner_radius(3.0)
                                        .inner_margin(egui::Margin::symmetric(6, 3))
                                        .show(ui, |ui| {
                                            ui.set_min_width(ui.available_width());
                                            ui.colored_label(
                                                c,
                                                egui::RichText::new(label).strong().size(11.5),
                                            )
                                        })
                                        .inner
                                }
                                ProjectItemKind::Show {
                                    show_id,
                                    layout_override,
                                } => {
                                    let title = show_titles
                                        .get(show_id)
                                        .cloned()
                                        .unwrap_or_else(|| "Show".to_string());
                                    let is_active =
                                        live_state.and_then(|l| l.active_show_id) == Some(*show_id);
                                    let label = if played {
                                        format!("✓  {title}")
                                    } else {
                                        format!("▶  {title}")
                                    };
                                    let r = ui.add_sized(
                                        [ui.available_width(), 24.0],
                                        egui::SelectableLabel::new(is_active, label),
                                    );
                                    if r.clicked() {
                                        commands.push(Command::ActivateShow {
                                            show_id: *show_id,
                                            layout_override: *layout_override,
                                            project_item_id: Some(item.id),
                                        });
                                    }
                                    r
                                }
                                ProjectItemKind::Media { name, is_video, .. } => {
                                    let tag = if *is_video { "Vid" } else { "Img" };
                                    let r = ui.add_sized(
                                        [ui.available_width(), 24.0],
                                        egui::SelectableLabel::new(
                                            false,
                                            format!("[{tag}]  {name}"),
                                        ),
                                    );
                                    if r.clicked() {
                                        if let ProjectItemKind::Media { path, is_video, .. } =
                                            &item.kind
                                        {
                                            commands.push(Command::LoadMedia {
                                                layer: MediaLayerTarget::Background,
                                                path: path.clone(),
                                                is_video: *is_video,
                                                duration_ms: 15_000,
                                                loop_playback: true,
                                            });
                                        }
                                    }
                                    r
                                }
                                ProjectItemKind::Audio { name, path } => {
                                    let r = ui.add_sized(
                                        [ui.available_width(), 24.0],
                                        egui::SelectableLabel::new(false, format!("[Aud]  {name}")),
                                    );
                                    if r.clicked() {
                                        commands.push(Command::PlayAudioTrack {
                                            path: path.clone(),
                                            title: name.clone(),
                                            duration_ms: 180_000,
                                        });
                                    }
                                    r
                                }
                                ProjectItemKind::Overlay { overlay_id } => {
                                    let r = ui.add_sized(
                                        [ui.available_width(), 24.0],
                                        egui::SelectableLabel::new(false, "[Overlay]"),
                                    );
                                    if r.clicked() {
                                        commands.push(Command::TriggerOverlay {
                                            overlay_id: *overlay_id,
                                        });
                                    }
                                    r
                                }
                                ProjectItemKind::Pdf { name, .. } => ui.add_sized(
                                    [ui.available_width(), 24.0],
                                    egui::SelectableLabel::new(false, format!("[PDF]  {name}")),
                                ),
                            };

                            resp.context_menu(|ui| {
                                if ui
                                    .add_enabled(idx > 0, egui::Button::new("Move Up"))
                                    .clicked()
                                {
                                    commands.push(Command::ReorderProjectItem {
                                        project_id: proj.id,
                                        from_index: idx,
                                        to_index: idx - 1,
                                    });
                                    ui.close_menu();
                                }
                                if ui
                                    .add_enabled(
                                        idx + 1 < proj.items.len(),
                                        egui::Button::new("Move Down"),
                                    )
                                    .clicked()
                                {
                                    commands.push(Command::ReorderProjectItem {
                                        project_id: proj.id,
                                        from_index: idx,
                                        to_index: idx + 1,
                                    });
                                    ui.close_menu();
                                }
                                ui.separator();
                                if ui.button("Remove from Playlist").clicked() {
                                    commands.push(Command::RemoveProjectItem {
                                        project_id: proj.id,
                                        item_id: item.id,
                                    });
                                    ui.close_menu();
                                }
                            });
                        }
                    });
            }
        });

    egui::SidePanel::right("show_outputs_panel")
        .resizable(true)
        .default_width(340.0)
        .width_range(220.0..=680.0)
        .frame(panel_frame(
            palette.inspector_bg,
            palette.seam_border,
            egui::Margin::same(8),
        ))
        .show_inside(ui, |ui| {
            section_header_bar(ui, palette, "LIVE OUTPUTS", |_| {});
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .id_salt("show_outputs_scroll")
                .show(ui, |ui| {
                    if let Some(live) = live_state {
                        ui.horizontal_wrapped(|ui| {
                            let lock_text = if live.output_locked {
                                "🔒 OUTPUT LOCKED (Live Prepare)"
                            } else {
                                "🔓 Lock Outputs"
                            };
                            let lock_btn =
                                egui::Button::new(lock_text).fill(if live.output_locked {
                                    Color32::from_rgb(180, 83, 9)
                                } else {
                                    Color32::from_rgb(30, 41, 59)
                                });
                            if ui.add(lock_btn).clicked() {
                                commands.push(Command::SetOutputLock {
                                    locked: !live.output_locked,
                                });
                            }
                            if ui.button("◀ Prev").clicked() {
                                commands.push(Command::PreviousSlide);
                            }
                            if ui.button("Next ▶").clicked() {
                                commands.push(Command::NextSlide);
                            }
                        });

                        ui.add_space(4.0);
                        let avail_w = (ui.available_width() - 8.0).max(160.0);

                        ui.label("Audience Output (16:9):");
                        panel_frame(
                            palette.preview_well_bg,
                            palette.subtle_border,
                            egui::Margin::same(3),
                        )
                        .show(ui, |ui| {
                            let well_w = (avail_w - 8.0).max(150.0);
                            let well_h = well_w * 9.0 / 16.0;
                            let (aud_rect, _) =
                                ui.allocate_exact_size(Vec2::new(well_w, well_h), Sense::hover());
                            if let Some(frame) = audience_frame {
                                render_composed_frame(
                                    ui,
                                    aud_rect,
                                    frame,
                                    textures,
                                    false,
                                    timer_remaining_secs,
                                    wall_clock,
                                );
                            } else {
                                ui.painter().rect_filled(aud_rect, 4.0, Color32::BLACK);
                            }
                        });

                        ui.add_space(6.0);
                        ui.label("Broadcast Lower-Third (Alpha):");
                        panel_frame(
                            palette.preview_well_bg,
                            palette.subtle_border,
                            egui::Margin::same(3),
                        )
                        .show(ui, |ui| {
                            let well_w = (avail_w - 8.0).max(150.0);
                            let well_h = well_w * 9.0 / 16.0 * 0.72;
                            let (bcast_rect, _) =
                                ui.allocate_exact_size(Vec2::new(well_w, well_h), Sense::hover());
                            if let Some(frame) = broadcast_frame {
                                render_composed_frame(
                                    ui,
                                    bcast_rect,
                                    frame,
                                    textures,
                                    true,
                                    timer_remaining_secs,
                                    wall_clock,
                                );
                            } else {
                                ui.painter().rect_filled(bcast_rect, 4.0, Color32::BLACK);
                            }
                        });

                        ui.add_space(6.0);
                        section_header_bar(ui, palette, "LAYER CLEARS", |_| {});
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            let clear_all_btn =
                                egui::Button::new(format!("Clear All ({})", keybindings.clear_all))
                                    .fill(palette.danger_bg)
                                    .stroke(Stroke::new(1.0, palette.danger_border));
                            if ui.add(clear_all_btn).clicked() {
                                commands.push(Command::ClearAll);
                            }
                            if ui
                                .selectable_label(
                                    live.background.active,
                                    format!("Clear BG ({})", keybindings.clear_background),
                                )
                                .clicked()
                            {
                                commands.push(Command::ClearLayer {
                                    layer: LayerKind::Background,
                                });
                            }
                            if ui
                                .selectable_label(
                                    live.slide.active,
                                    format!("Clear Slide ({})", keybindings.clear_slide),
                                )
                                .clicked()
                            {
                                commands.push(Command::ClearLayer {
                                    layer: LayerKind::Slide,
                                });
                            }
                            if ui
                                .selectable_label(
                                    live.overlays.active,
                                    format!("Clear Overlays ({})", keybindings.clear_overlays),
                                )
                                .clicked()
                            {
                                commands.push(Command::ClearLayer {
                                    layer: LayerKind::Overlays,
                                });
                            }
                            if ui
                                .selectable_label(
                                    live.audio.active,
                                    format!("Clear Audio ({})", keybindings.clear_audio),
                                )
                                .clicked()
                            {
                                commands.push(Command::ClearLayer {
                                    layer: LayerKind::Audio,
                                });
                            }
                        });

                        if let Some(pb) = playback_state {
                            ui.add_space(6.0);
                            section_card_frame(palette).show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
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
                                    let mut vol = pb.audio.volume;
                                    if ui
                                        .add(egui::Slider::new(&mut vol, 0.0..=1.0).text("Vol"))
                                        .changed()
                                    {
                                        commands.push(Command::SetAudioVolume { volume: vol });
                                    }
                                    if ui.button("Fade Stop").clicked() {
                                        commands.push(Command::StopAudio { fade_ms: 500 });
                                    }
                                });
                            });
                        }
                    }
                });
        });

    egui::CentralPanel::default()
        .frame(panel_frame(
            palette.canvas_well_bg,
            palette.seam_border,
            egui::Margin::same(0),
        ))
        .show_inside(ui, |ui| {
            panel_frame(
                palette.sub_bar_bg,
                palette.seam_border,
                egui::Margin::symmetric(10, 6),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong(
                        active_show
                            .map(|s| s.metadata.title.as_str())
                            .unwrap_or("Show Slides & Layouts"),
                    );
                    if let Some(show) = active_show {
                        ui.separator();
                        ui.label("Layout:");
                        for layout in show.layouts.values() {
                            let selected = show.active_layout_id == layout.id;
                            if ui.selectable_label(selected, &layout.name).clicked() {
                                commands.push(Command::SelectLayout {
                                    show_id: show.id,
                                    layout_id: layout.id,
                                });
                            }
                        }
                        if let Some(target_gid) = show
                            .resolve_layout(live_state.and_then(|s| s.active_layout_id))
                            .last()
                            .map(|r| r.group_id)
                            .or_else(|| show.groups.keys().next().copied())
                        {
                            if ui.small_button("+ Slide").clicked() {
                                commands.push(Command::AddSlide {
                                    show_id: show.id,
                                    group_id: target_gid,
                                    text: "New Slide".to_string(),
                                });
                            }
                        }
                        if state.selected_slide_ids.len() > 1 {
                            ui.separator();
                            ui.colored_label(
                                Color32::from_rgb(96, 165, 250),
                                format!("{} selected", state.selected_slide_ids.len()),
                            );
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("+ New / Import Show").clicked() {
                            *open_import_modal = true;
                        }
                    });
                });
            });

            if let Some(show) = active_show {
                panel_frame(
                    palette.sidebar_bg,
                    palette.seam_border,
                    egui::Margin::symmetric(10, 4),
                )
                .show(ui, |ui| {
                    ui.collapsing("Build Custom Arrangement", |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for g in show.groups.values().filter(|g| g.is_grouped()) {
                                if ui.small_button(format!("+ {}", g.name)).clicked() {
                                    state.draft_layout_groups.push(g.id);
                                }
                            }
                        });
                        let names: Vec<String> = state
                            .draft_layout_groups
                            .iter()
                            .filter_map(|gid| show.groups.get(gid).map(|g| g.name.clone()))
                            .collect();
                        ui.label(format!("Order: {}", names.join(" → ")));
                        ui.horizontal(|ui| {
                            ui.text_edit_singleline(&mut state.new_layout_name);
                            if ui.button("Save Arrangement").clicked()
                                && !state.draft_layout_groups.is_empty()
                            {
                                let name = if state.new_layout_name.trim().is_empty() {
                                    "Custom Arrangement".to_string()
                                } else {
                                    state.new_layout_name.trim().to_string()
                                };
                                commands.push(Command::CreateLayout {
                                    show_id: show.id,
                                    name,
                                    group_ids: state.draft_layout_groups.clone(),
                                });
                                state.draft_layout_groups.clear();
                                state.new_layout_name.clear();
                            }
                            if ui.small_button("Clear").clicked() {
                                state.draft_layout_groups.clear();
                            }
                        });
                    });
                });

                let resolved = show.resolve_layout(live_state.and_then(|s| s.active_layout_id));
                let valid_ids: HashSet<SlideId> = resolved.iter().map(|r| r.slide_id).collect();
                state
                    .selected_slide_ids
                    .retain(|sid| valid_ids.contains(sid));
                let total_slides = resolved.len();
                let grid_area_rect = ui.available_rect_before_wrap();
                let modifiers = ui.input(|i| i.modifiers);
                let mut card_rects: Vec<(SlideId, EguiRect)> = Vec::with_capacity(resolved.len());
                let mut any_card_interacted = false;

                egui::Frame::NONE
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("slides_grid_scroll")
                            .show(ui, |ui| {
                                ui.horizontal_wrapped(|ui| {
                                    for (idx, rs) in resolved.iter().enumerate() {
                                        let is_live = live_state
                                            .and_then(|s| s.current_slide_index)
                                            == Some(idx);
                                        let is_selected =
                                            state.selected_slide_ids.contains(&rs.slide_id);
                                        let aspect = audience_frame
                                            .filter(|f| f.width > 0 && f.height > 0)
                                            .map(|f| f.width as f32 / f.height as f32)
                                            .unwrap_or(16.0 / 9.0);
                                        let card_w = 192.0_f32;
                                        let card_h = (card_w / aspect).clamp(64.0, 180.0) + 20.0;
                                        let (rect, resp) = ui.allocate_exact_size(
                                            Vec2::new(card_w, card_h),
                                            Sense::click(),
                                        );
                                        card_rects.push((rs.slide_id, rect));

                                        let group_sc =
                                            show.groups.get(&rs.group_id).and_then(|g| g.shortcut);
                                        let shortcut_key = rs
                                            .slide
                                            .hotkey
                                            .map(|c| c.to_ascii_uppercase().to_string())
                                            .or_else(|| {
                                                rs.is_group_leader
                                                    .then(|| {
                                                        resolve_group_jump_key(
                                                            &rs.group_name,
                                                            group_sc,
                                                            keybindings,
                                                        )
                                                    })
                                                    .flatten()
                                            });
                                        render_slide_card(
                                            ui,
                                            rect,
                                            &rs.slide,
                                            idx + 1,
                                            rs.is_group_leader.then_some(rs.group_name.as_str()),
                                            shortcut_key.as_deref(),
                                            rs.group_color,
                                            is_live,
                                            is_selected,
                                            textures,
                                            timer_remaining_secs,
                                            wall_clock,
                                        );

                                        if resp.clicked() && state.marquee_rect.is_none() {
                                            any_card_interacted = true;
                                            if modifiers.ctrl || modifiers.command {
                                                if let Some(pos) = state
                                                    .selected_slide_ids
                                                    .iter()
                                                    .position(|id| *id == rs.slide_id)
                                                {
                                                    state.selected_slide_ids.remove(pos);
                                                } else {
                                                    state.selected_slide_ids.push(rs.slide_id);
                                                }
                                                state.selection_anchor = Some(idx);
                                            } else if modifiers.shift {
                                                let anchor = state.selection_anchor.unwrap_or(idx);
                                                let lo = anchor.min(idx);
                                                let hi = anchor.max(idx);
                                                state.selected_slide_ids = resolved[lo..=hi]
                                                    .iter()
                                                    .map(|r| r.slide_id)
                                                    .collect();
                                            } else {
                                                state.selected_slide_ids = vec![rs.slide_id];
                                                state.selection_anchor = Some(idx);
                                                commands.push(Command::JumpToSlide {
                                                    slide_index: idx,
                                                });
                                            }
                                        }
                                        if resp.secondary_clicked() {
                                            any_card_interacted = true;
                                            if !state.selected_slide_ids.contains(&rs.slide_id) {
                                                state.selected_slide_ids = vec![rs.slide_id];
                                                state.selection_anchor = Some(idx);
                                            }
                                        }

                                        resp.context_menu(|ui| {
                                            render_slide_group_menu_items(
                                                ui,
                                                show,
                                                rs,
                                                &mut state.custom_group_name,
                                                commands,
                                            );
                                            let hotkey_label = match rs.slide.hotkey {
                                                Some(ch) => format!("Change Hotkey  [{ch}]"),
                                                None => "Change Hotkey".to_string(),
                                            };
                                            if ui.button(hotkey_label).clicked() {
                                                state.hotkey_capture = Some(HotkeyCaptureState {
                                                    show_id: show.id,
                                                    group_id: rs.group_id,
                                                    slide_id: rs.slide_id,
                                                    slide_number: idx + 1,
                                                    current_hotkey: rs.slide.hotkey,
                                                });
                                                ui.close_menu();
                                            }
                                            ui.separator();
                                            let selected_set: HashSet<SlideId> =
                                                state.selected_slide_ids.iter().copied().collect();
                                            let selected_slides: Vec<Slide> = resolved
                                                .iter()
                                                .filter(|r| selected_set.contains(&r.slide_id))
                                                .map(|r| r.slide.clone())
                                                .collect();
                                            let copy_slides = if selected_slides.is_empty() {
                                                vec![rs.slide.clone()]
                                            } else {
                                                selected_slides
                                            };
                                            let copy_label = if copy_slides.len() > 1 {
                                                format!(
                                                    "Copy {} Slides (Ctrl+C)",
                                                    copy_slides.len()
                                                )
                                            } else {
                                                "Copy Slide (Ctrl+C)".to_string()
                                            };
                                            if ui.button(copy_label).clicked() {
                                                *slide_clipboard = copy_slides;
                                                ui.close_menu();
                                            }

                                            let paste_label = if slide_clipboard.len() > 1 {
                                                format!(
                                                    "Paste {} Slides After (Ctrl+V)",
                                                    slide_clipboard.len()
                                                )
                                            } else {
                                                "Paste Slide After (Ctrl+V)".to_string()
                                            };
                                            if ui
                                                .add_enabled(
                                                    !slide_clipboard.is_empty(),
                                                    egui::Button::new(paste_label),
                                                )
                                                .clicked()
                                            {
                                                let pasted: Vec<Slide> = slide_clipboard
                                                    .iter()
                                                    .map(clone_slide_with_fresh_ids)
                                                    .collect();
                                                state.selected_slide_ids =
                                                    pasted.iter().map(|s| s.id).collect();
                                                commands.push(Command::InsertSlides {
                                                    show_id: show.id,
                                                    group_id: rs.group_id,
                                                    after_slide_id: Some(rs.slide_id),
                                                    slides: pasted,
                                                });
                                                ui.close_menu();
                                            }

                                            if ui.button("Duplicate Slide").clicked() {
                                                let dup = clone_slide_with_fresh_ids(&rs.slide);
                                                state.selected_slide_ids = vec![dup.id];
                                                commands.push(Command::InsertSlide {
                                                    show_id: show.id,
                                                    group_id: rs.group_id,
                                                    after_slide_id: Some(rs.slide_id),
                                                    slide: dup,
                                                });
                                                ui.close_menu();
                                            }

                                            let del_targets: Vec<(GroupId, SlideId)> = resolved
                                                .iter()
                                                .filter(|r| selected_set.contains(&r.slide_id))
                                                .map(|r| (r.group_id, r.slide_id))
                                                .collect();
                                            let targets = if del_targets.is_empty() {
                                                vec![(rs.group_id, rs.slide_id)]
                                            } else {
                                                del_targets
                                            };
                                            let del_label = if targets.len() > 1 {
                                                format!("Delete {} Slides (Del)", targets.len())
                                            } else {
                                                "Delete Slide (Del)".to_string()
                                            };
                                            if ui
                                                .add_enabled(
                                                    total_slides > targets.len(),
                                                    egui::Button::new(del_label),
                                                )
                                                .clicked()
                                            {
                                                state.selected_slide_ids.clear();
                                                commands.push(Command::RemoveSlides {
                                                    show_id: show.id,
                                                    targets,
                                                });
                                                ui.close_menu();
                                            }
                                        });
                                    }
                                });
                            });
                    });

                // Box-selection marquee over the slides grid.
                let (press_pos, down_pos, primary_down, primary_released) = ui.input(|i| {
                    let pos = i.pointer.interact_pos();
                    let pressed = i.pointer.primary_pressed();
                    (
                        pressed.then_some(pos).flatten(),
                        pos,
                        i.pointer.primary_down(),
                        i.pointer.primary_released(),
                    )
                });
                if let Some(p) = press_pos {
                    if grid_area_rect.contains(p) {
                        state.marquee_origin = Some(p);
                        state.marquee_rect = None;
                    }
                }
                if primary_down {
                    if let (Some(origin), Some(curr)) = (state.marquee_origin, down_pos) {
                        if origin.distance(curr) >= 6.0 {
                            let mrect = EguiRect::from_two_pos(origin, curr);
                            state.marquee_rect = Some(mrect);
                            state.selected_slide_ids = card_rects
                                .iter()
                                .filter(|(_, r)| r.intersects(mrect))
                                .map(|(sid, _)| *sid)
                                .collect();
                            let fg = ui.ctx().layer_painter(egui::LayerId::new(
                                egui::Order::Foreground,
                                ui.id().with("marquee_box"),
                            ));
                            fg.rect_filled(
                                mrect,
                                2.0,
                                Color32::from_rgba_unmultiplied(59, 130, 246, 42),
                            );
                            fg.rect_stroke(
                                mrect,
                                2.0,
                                Stroke::new(1.5, Color32::from_rgb(96, 165, 250)),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                }
                if primary_released {
                    if state.marquee_rect.is_none()
                        && !any_card_interacted
                        && !modifiers.ctrl
                        && !modifiers.command
                        && !modifiers.shift
                        && down_pos.is_some_and(|p| grid_area_rect.contains(p))
                    {
                        state.selected_slide_ids.clear();
                    }
                    state.marquee_origin = None;
                    state.marquee_rect = None;
                }
            } else {
                egui::Frame::NONE
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.label("Select a show from Projects or click '+ New / Import Show'.");
                    });
            }
        });

    if let Some(cap) = state.hotkey_capture.clone() {
        let mut close_modal = false;
        let pressed_key = ui.input(|i| {
            i.events.iter().find_map(|ev| match ev {
                egui::Event::Key {
                    key, pressed: true, ..
                } => Some(*key),
                _ => None,
            })
        });
        if let Some(key) = pressed_key {
            if key == egui::Key::Escape {
                close_modal = true;
            } else if key == egui::Key::Backspace || key == egui::Key::Delete {
                commands.push(Command::SetSlideHotkey {
                    show_id: cap.show_id,
                    group_id: cap.group_id,
                    slide_id: cap.slide_id,
                    hotkey: None,
                });
                close_modal = true;
            } else if let Some(name) = format_egui_key(key) {
                if name.len() == 1 {
                    if let Some(ch) = name.chars().next() {
                        commands.push(Command::SetSlideHotkey {
                            show_id: cap.show_id,
                            group_id: cap.group_id,
                            slide_id: cap.slide_id,
                            hotkey: Some(ch),
                        });
                        close_modal = true;
                    }
                }
            }
        }

        egui::Window::new("Change Hotkey")
            .collapsible(false)
            .resizable(false)
            .show(ui.ctx(), |ui| {
                ui.label(format!(
                    "Slide {}: press any letter or number (A–Z, 0–9)",
                    cap.slide_number
                ));
                if let Some(ch) = cap.current_hotkey {
                    ui.small(format!("Current hotkey: [{ch}]"));
                } else {
                    ui.small("Current hotkey: (None)");
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("Clear Hotkey").clicked() {
                        commands.push(Command::SetSlideHotkey {
                            show_id: cap.show_id,
                            group_id: cap.group_id,
                            slide_id: cap.slide_id,
                            hotkey: None,
                        });
                        close_modal = true;
                    }
                    if ui.button("Cancel (Esc)").clicked() {
                        close_modal = true;
                    }
                });
            });

        if close_modal {
            state.hotkey_capture = None;
        }
    }
}
