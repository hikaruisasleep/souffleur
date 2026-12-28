//! Show (Live Control) workspace: project playlist, layout builder, 16:9 slide grid,
//! dual live output previews, layer clear bar, and media/audio transport.

use std::collections::BTreeMap;

use egui::{Color32, Sense, Vec2};
use souffleur_compositor::compositor::ComposedFrame;
use souffleur_control::{Command, LayerKind, LiveStateSnapshot, PlaybackSnapshot};
use souffleur_core::ids::{GroupId, ItemId, ProjectId, ShowId};
use souffleur_domain::color::ColorRgba;
use souffleur_domain::project::{Project, ProjectItemKind};
use souffleur_domain::show::{Show, ShowSummary};
use souffleur_media::transport::{MediaLayerTarget, PlaybackState};

use crate::canvas::{render_composed_frame, render_slide_thumbnail, TextureCache};

#[derive(Default)]
pub struct ShowWorkspaceState {
    pub selected_project_id: Option<ProjectId>,
    pub new_project_name: String,
    pub new_section_name: String,
    pub new_layout_name: String,
    pub draft_layout_groups: Vec<GroupId>,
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
    timer_remaining_secs: Option<u64>,
    wall_clock: &str,
    textures: &mut TextureCache,
    commands: &mut Vec<Command>,
) {
    let show_titles: BTreeMap<ShowId, String> =
        shows.iter().map(|s| (s.id, s.title.clone())).collect();

    if state.selected_project_id.is_none() {
        state.selected_project_id = projects.first().map(|p| p.id);
    }

    ui.columns(3, |cols| {
        // Column 1: Projects & Service Order
        cols[0].heading("Projects & Service Order");
        cols[0].separator();
        cols[0].horizontal(|ui| {
            ui.text_edit_singleline(&mut state.new_project_name);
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
        cols[0].horizontal_wrapped(|ui| {
            for p in projects {
                let selected = state.selected_project_id == Some(p.id);
                if ui.selectable_label(selected, &p.name).clicked() {
                    state.selected_project_id = Some(p.id);
                }
            }
        });
        cols[0].separator();

        if let Some(proj) = projects
            .iter()
            .find(|p| Some(p.id) == state.selected_project_id)
            .or_else(|| projects.first())
        {
            cols[0].horizontal_wrapped(|ui| {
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
                ui.text_edit_singleline(&mut state.new_section_name);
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
            cols[0].add_space(4.0);

            egui::ScrollArea::vertical()
                .id_salt("project_items_scroll")
                .show(&mut cols[0], |ui| {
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
                                    let is_active =
                                        live_state.and_then(|l| l.active_show_id) == Some(*show_id);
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

        // Column 2: Active Show Slides & Layout Arrangement
        cols[1].heading("Show Slides & Layouts");
        cols[1].separator();
        if let Some(show) = active_show {
            cols[1].horizontal_wrapped(|ui| {
                ui.strong(&show.metadata.title);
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
            });

            // Quick arrangement builder (allows repeating Chorus without duplicating text).
            cols[1].collapsing("Build Custom Arrangement", |ui| {
                ui.horizontal_wrapped(|ui| {
                    for g in show.groups.values() {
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
            cols[1].separator();

            let resolved = show.resolve_layout(live_state.and_then(|s| s.active_layout_id));
            egui::ScrollArea::vertical()
                .id_salt("slides_grid_scroll")
                .show(&mut cols[1], |ui| {
                    let mut last_occ: Option<usize> = None;
                    ui.horizontal_wrapped(|ui| {
                        for (idx, rs) in resolved.iter().enumerate() {
                            if last_occ != Some(rs.occurrence_index) {
                                last_occ = Some(rs.occurrence_index);
                                ui.end_row();
                                let c = rs.group_color;
                                let badge = Color32::from_rgb(c.r, c.g, c.b);
                                let shortcut = show
                                    .groups
                                    .get(&rs.group_id)
                                    .and_then(|g| g.shortcut)
                                    .map(|ch| format!(" [{ch}]"))
                                    .unwrap_or_default();
                                ui.colored_label(badge, format!("▸ {}{shortcut}", rs.group_name));
                                ui.end_row();
                            }

                            let is_live =
                                live_state.and_then(|s| s.current_slide_index) == Some(idx);
                            let aspect = audience_frame
                                .filter(|f| f.width > 0 && f.height > 0)
                                .map(|f| f.width as f32 / f.height as f32)
                                .unwrap_or(16.0 / 9.0);
                            let card_w = 192.0_f32;
                            let card_h = (card_w / aspect).clamp(64.0, 180.0);
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());
                            render_slide_thumbnail(
                                ui,
                                rect,
                                &rs.slide,
                                rs.group_color,
                                is_live,
                                textures,
                                timer_remaining_secs,
                                wall_clock,
                            );
                            if resp.clicked() {
                                commands.push(Command::JumpToSlide { slide_index: idx });
                            }
                        }
                    });
                });
        } else {
            cols[1].label("Select a show from Projects or the Shows drawer.");
        }

        // Column 3: Live Multi-Output Previews, Output Lock & Layer Clear Bar
        cols[2].heading("Live Outputs & Layers");
        cols[2].separator();
        if let Some(live) = live_state {
            cols[2].horizontal(|ui| {
                let lock_text = if live.output_locked {
                    "🔒 OUTPUT LOCKED (Live Prepare)"
                } else {
                    "🔓 Lock Outputs"
                };
                let lock_btn = egui::Button::new(lock_text).fill(if live.output_locked {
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

            cols[2].add_space(4.0);
            let avail_w = (cols[2].available_width() - 8.0).clamp(180.0, 340.0);
            let preview_h = avail_w * 9.0 / 16.0;

            cols[2].label("Audience Output (16:9):");
            let (aud_rect, _) =
                cols[2].allocate_exact_size(Vec2::new(avail_w, preview_h), Sense::hover());
            if let Some(frame) = audience_frame {
                render_composed_frame(
                    &mut cols[2],
                    aud_rect,
                    frame,
                    textures,
                    false,
                    timer_remaining_secs,
                    wall_clock,
                );
            } else {
                cols[2].painter().rect_filled(aud_rect, 4.0, Color32::BLACK);
            }

            cols[2].add_space(4.0);
            cols[2].label("Broadcast Lower-Third (Alpha):");
            let (bcast_rect, _) =
                cols[2].allocate_exact_size(Vec2::new(avail_w, preview_h * 0.72), Sense::hover());
            if let Some(frame) = broadcast_frame {
                render_composed_frame(
                    &mut cols[2],
                    bcast_rect,
                    frame,
                    textures,
                    true,
                    timer_remaining_secs,
                    wall_clock,
                );
            } else {
                cols[2]
                    .painter()
                    .rect_filled(bcast_rect, 4.0, Color32::BLACK);
            }

            cols[2].separator();
            cols[2].horizontal_wrapped(|ui| {
                if ui.button("Clear All (Esc)").clicked() {
                    commands.push(Command::ClearAll);
                }
                if ui
                    .selectable_label(live.background.active, "Clear BG (F1)")
                    .clicked()
                {
                    commands.push(Command::ClearLayer {
                        layer: LayerKind::Background,
                    });
                }
                if ui
                    .selectable_label(live.slide.active, "Clear Slide (F2)")
                    .clicked()
                {
                    commands.push(Command::ClearLayer {
                        layer: LayerKind::Slide,
                    });
                }
                if ui
                    .selectable_label(live.overlays.active, "Clear Overlays (F3)")
                    .clicked()
                {
                    commands.push(Command::ClearLayer {
                        layer: LayerKind::Overlays,
                    });
                }
                if ui
                    .selectable_label(live.audio.active, "Clear Audio (F4)")
                    .clicked()
                {
                    commands.push(Command::ClearLayer {
                        layer: LayerKind::Audio,
                    });
                }
            });

            if let Some(pb) = playback_state {
                cols[2].separator();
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
            }
        }
    });
}
