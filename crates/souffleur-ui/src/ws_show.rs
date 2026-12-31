//! Show (Live Control) workspace: resizable project playlist, layout builder,
//! 16:9 slide grid, dual live output previews, layer clear bar, and media/audio transport.

use std::collections::BTreeMap;

use egui::{Color32, Sense, Vec2};
use souffleur_compositor::compositor::ComposedFrame;
use souffleur_control::{Command, LayerKind, LiveStateSnapshot, PlaybackSnapshot};
use souffleur_core::ids::{GroupId, ItemId, ProjectId, ShowId};
use souffleur_domain::color::ColorRgba;
use souffleur_domain::project::{Project, ProjectItemKind};
use souffleur_domain::show::{Show, ShowSummary};
use souffleur_media::transport::{MediaLayerTarget, PlaybackState};
use souffleur_storage::layout::KeyBindingsConfig;

use crate::canvas::{render_composed_frame, render_slide_card, TextureCache};
use crate::shortcuts::resolve_group_jump_key;
use crate::workspaces::{
    panel_frame, render_slide_group_menu_items, section_card_frame, section_header_bar, UiPalette,
};
use crate::ws_edit::clone_slide_with_fresh_ids;

#[derive(Default)]
pub struct ShowWorkspaceState {
    pub selected_project_id: Option<ProjectId>,
    pub new_project_name: String,
    pub new_section_name: String,
    pub new_layout_name: String,
    pub draft_layout_groups: Vec<GroupId>,
    pub custom_group_name: String,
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
        .width_range(150.0..=460.0)
        .frame(panel_frame(
            palette.sidebar_bg,
            palette.seam_border,
            egui::Margin::same(8),
        ))
        .show_inside(ui, |ui| {
            section_header_bar(ui, palette, "PROJECTS", |_| {});
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.new_project_name)
                        .desired_width(110.0)
                        .hint_text("Project name"),
                );
                if ui.button("+ Project").clicked() {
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
                }
            });
            ui.horizontal_wrapped(|ui| {
                for p in projects {
                    let selected = state.selected_project_id == Some(p.id);
                    if ui.selectable_label(selected, &p.name).clicked() {
                        state.selected_project_id = Some(p.id);
                    }
                }
            });
            ui.add_space(4.0);
            section_header_bar(ui, palette, "SERVICE ORDER", |_| {});
            ui.add_space(4.0);

            if let Some(proj) = projects
                .iter()
                .find(|p| Some(p.id) == state.selected_project_id)
                .or_else(|| projects.first())
            {
                ui.horizontal_wrapped(|ui| {
                    if let Some(show) = active_show {
                        if ui.button("+ Add Active Show").clicked() {
                            commands.push(Command::AddProjectItem {
                                project_id: proj.id,
                                item: ProjectItemKind::Show {
                                    show_id: show.id,
                                    layout_override: None,
                                },
                            });
                        }
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut state.new_section_name)
                            .desired_width(100.0)
                            .hint_text("Section"),
                    );
                    if ui.button("+ Section").clicked() {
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
                    }
                });
                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .id_salt("project_items_scroll")
                    .show(ui, |ui| {
                        for (idx, item) in proj.items.iter().enumerate() {
                            let played = played_items.contains(&item.id);
                            ui.horizontal(|ui| {
                                match &item.kind {
                                    ProjectItemKind::Section { label, color } => {
                                        let c = Color32::from_rgb(color.r, color.g, color.b);
                                        ui.colored_label(c, format!("━━ {label} ━━"));
                                    }
                                    ProjectItemKind::Show {
                                        show_id,
                                        layout_override,
                                    } => {
                                        let title = show_titles
                                            .get(show_id)
                                            .cloned()
                                            .unwrap_or_else(|| "Show".to_string());
                                        let is_active = live_state.and_then(|l| l.active_show_id)
                                            == Some(*show_id);
                                        let label = if played {
                                            format!("✓ {title}")
                                        } else {
                                            format!("▶ {title}")
                                        };
                                        if ui.selectable_label(is_active, label).clicked() {
                                            commands.push(Command::ActivateShow {
                                                show_id: *show_id,
                                                layout_override: *layout_override,
                                                project_item_id: Some(item.id),
                                            });
                                        }
                                    }
                                    ProjectItemKind::Media { name, is_video, .. } => {
                                        let tag = if *is_video { "Video" } else { "Image" };
                                        if ui.button(format!("[{tag}] {name}")).clicked() {
                                            if let ProjectItemKind::Media {
                                                path, is_video, ..
                                            } = &item.kind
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
                                    }
                                    ProjectItemKind::Audio { name, path } => {
                                        if ui.button(format!("[Audio] {name}")).clicked() {
                                            commands.push(Command::PlayAudioTrack {
                                                path: path.clone(),
                                                title: name.clone(),
                                                duration_ms: 180_000,
                                            });
                                        }
                                    }
                                    ProjectItemKind::Overlay { overlay_id } => {
                                        if ui.button("[Overlay]").clicked() {
                                            commands.push(Command::TriggerOverlay {
                                                overlay_id: *overlay_id,
                                            });
                                        }
                                    }
                                    ProjectItemKind::Pdf { name, .. } => {
                                        ui.label(format!("[PDF] {name}"));
                                    }
                                }
                                if idx > 0 && ui.small_button("↑").clicked() {
                                    commands.push(Command::ReorderProjectItem {
                                        project_id: proj.id,
                                        from_index: idx,
                                        to_index: idx - 1,
                                    });
                                }
                                if idx + 1 < proj.items.len() && ui.small_button("↓").clicked() {
                                    commands.push(Command::ReorderProjectItem {
                                        project_id: proj.id,
                                        from_index: idx,
                                        to_index: idx + 1,
                                    });
                                }
                                if ui.small_button("×").clicked() {
                                    commands.push(Command::RemoveProjectItem {
                                        project_id: proj.id,
                                        item_id: item.id,
                                    });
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
                                    .stroke(egui::Stroke::new(1.0, palette.danger_border));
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
                    // Quick arrangement builder (allows repeating Chorus without duplicating text).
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
                let total_slides = resolved.len();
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
                                        let group_sc =
                                            show.groups.get(&rs.group_id).and_then(|g| g.shortcut);
                                        let shortcut_key = if rs.is_group_leader {
                                            resolve_group_jump_key(
                                                &rs.group_name,
                                                group_sc,
                                                keybindings,
                                            )
                                        } else {
                                            None
                                        };
                                        render_slide_card(
                                            ui,
                                            rect,
                                            &rs.slide,
                                            idx + 1,
                                            rs.is_group_leader.then_some(rs.group_name.as_str()),
                                            shortcut_key.as_deref(),
                                            rs.group_color,
                                            is_live,
                                            textures,
                                            timer_remaining_secs,
                                            wall_clock,
                                        );
                                        if resp.clicked() {
                                            commands
                                                .push(Command::JumpToSlide { slide_index: idx });
                                        }
                                        resp.context_menu(|ui| {
                                            render_slide_group_menu_items(
                                                ui,
                                                show.id,
                                                rs,
                                                &mut state.custom_group_name,
                                                commands,
                                            );
                                            ui.separator();
                                            if ui.button("Duplicate Slide").clicked() {
                                                let dup = clone_slide_with_fresh_ids(&rs.slide);
                                                commands.push(Command::InsertSlide {
                                                    show_id: show.id,
                                                    group_id: rs.group_id,
                                                    after_slide_id: Some(rs.slide_id),
                                                    slide: dup,
                                                });
                                                ui.close_menu();
                                            }
                                            if ui
                                                .add_enabled(
                                                    total_slides > 1,
                                                    egui::Button::new("Delete Slide"),
                                                )
                                                .clicked()
                                            {
                                                commands.push(Command::RemoveSlide {
                                                    show_id: show.id,
                                                    group_id: rs.group_id,
                                                    slide_id: rs.slide_id,
                                                });
                                                ui.close_menu();
                                            }
                                        });
                                    }
                                });
                            });
                    });
            } else {
                egui::Frame::NONE
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.label("Select a show from Projects or click '+ New / Import Show'.");
                    });
            }
        });
}
