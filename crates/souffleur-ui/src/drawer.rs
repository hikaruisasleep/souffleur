//! Persistent collapsible Asset Drawer with functional Shows, Media, Overlays, Audio,
//! Templates, Timers, and Scripture tabs.

use std::path::PathBuf;

use egui::Color32;
use souffleur_control::{Command, LiveStateSnapshot};
use souffleur_core::ids::ItemId;
use souffleur_domain::color::{ColorRgba, Rect};
use souffleur_domain::item::{
    RichTextItem, RichTextStyle, ShapeItem, ShapeKind, SlideItem, SlideItemKind,
};
use souffleur_domain::overlay::Overlay;
use souffleur_domain::show::{Show, ShowSummary};
use souffleur_domain::template::Template;
use souffleur_media::audio::{AudioPlaylist, AudioTrack};
use souffleur_media::library::{scan_audio_folder, scan_media_folder, MediaEntry, MediaKind};
use souffleur_media::thumbnail::{ThumbnailService, ThumbnailSpec};
use souffleur_media::transport::MediaLayerTarget;

use crate::canvas::TextureCache;
use crate::workspaces::{section_card_frame, DrawerTab, UiPalette};

/// Holds local folder scan results and off-thread thumbnail service for the Asset Drawer.
pub struct DrawerState {
    pub show_search: String,
    pub new_show_title: String,
    pub new_show_category: String,
    pub media_folder_input: String,
    pub media_entries: Vec<MediaEntry>,
    pub media_scan_error: Option<String>,
    pub audio_folder_input: String,
    pub audio_entries: Vec<MediaEntry>,
    pub audio_scan_error: Option<String>,
    pub new_overlay_name: String,
    pub new_overlay_text: String,
    pub new_overlay_locked: bool,
    pub new_template_name: String,
    pub new_template_font_size: f32,
    pub new_template_color: [u8; 4],
    pub thumb_service: Option<ThumbnailService>,
}

impl Default for DrawerState {
    fn default() -> Self {
        Self {
            show_search: String::new(),
            new_show_title: String::new(),
            new_show_category: "Song".to_string(),
            media_folder_input: ".".to_string(),
            media_entries: Vec::new(),
            media_scan_error: None,
            audio_folder_input: ".".to_string(),
            audio_entries: Vec::new(),
            audio_scan_error: None,
            new_overlay_name: "Announcement".to_string(),
            new_overlay_text: "Welcome to our service!".to_string(),
            new_overlay_locked: false,
            new_template_name: "Bold White".to_string(),
            new_template_font_size: 76.0,
            new_template_color: [255, 255, 255, 255],
            thumb_service: None,
        }
    }
}

impl DrawerState {
    fn ensure_thumb_service(&mut self, cache_dir: PathBuf) -> &ThumbnailService {
        self.thumb_service
            .get_or_insert_with(|| ThumbnailService::new(cache_dir))
    }
}

/// Renders the persistent collapsible Asset Drawer.
#[allow(clippy::too_many_arguments)]
pub fn render_asset_drawer(
    ui: &mut egui::Ui,
    drawer_tab: &mut DrawerTab,
    state: &mut DrawerState,
    shows: &[ShowSummary],
    active_show: Option<&Show>,
    overlays: &[Overlay],
    templates: &[Template],
    live_state: Option<&LiveStateSnapshot>,
    thumb_cache_dir: PathBuf,
    textures: &mut TextureCache,
    palette: UiPalette,
    open_import_modal: &mut bool,
    commands: &mut Vec<Command>,
) {
    egui::Frame::NONE
        .fill(palette.sub_bar_bg)
        .stroke(egui::Stroke::new(1.0, palette.seam_border))
        .inner_margin(egui::Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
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
        });
    ui.add_space(4.0);

    egui::ScrollArea::vertical().show(ui, |ui| match drawer_tab {
        DrawerTab::Shows => {
            ui.horizontal_wrapped(|ui| {
                ui.label("Filter:");
                ui.add(
                    egui::TextEdit::singleline(&mut state.show_search)
                        .desired_width(130.0)
                        .hint_text("Search shows..."),
                );
                ui.separator();
                ui.add(
                    egui::TextEdit::singleline(&mut state.new_show_title)
                        .desired_width(140.0)
                        .hint_text("New song/show title"),
                );
                for cat in ["Song", "Worship", "Sermon", "General"] {
                    if ui
                        .selectable_label(state.new_show_category == cat, cat)
                        .clicked()
                    {
                        state.new_show_category = cat.to_string();
                    }
                }
                if ui.button("+ Create").clicked() {
                    let title = if state.new_show_title.trim().is_empty() {
                        "New Show".to_string()
                    } else {
                        state.new_show_title.trim().to_string()
                    };
                    commands.push(Command::CreateShow {
                        title,
                        category: state.new_show_category.clone(),
                    });
                    state.new_show_title.clear();
                }
                if ui.button("+ Import / Lyrics...").clicked() {
                    *open_import_modal = true;
                }
            });
            ui.add_space(4.0);
            let q = state.show_search.trim().to_lowercase();
            ui.horizontal_wrapped(|ui| {
                for s in shows {
                    if !q.is_empty()
                        && !s.title.to_lowercase().contains(&q)
                        && !s.category.to_lowercase().contains(&q)
                    {
                        continue;
                    }
                    section_card_frame(palette).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .button(format!("▶ {} [{}]", s.title, s.category))
                                .clicked()
                            {
                                commands.push(Command::ActivateShow {
                                    show_id: s.id,
                                    layout_override: None,
                                    project_item_id: None,
                                });
                            }
                            if ui.small_button("Dup").clicked() {
                                commands.push(Command::DuplicateShow { show_id: s.id });
                            }
                            if ui.small_button("Del").clicked() {
                                commands.push(Command::DeleteShow { show_id: s.id });
                            }
                        });
                    });
                }
            });
        }
        DrawerTab::Media => {
            ui.horizontal(|ui| {
                ui.label("Folder:");
                ui.text_edit_singleline(&mut state.media_folder_input);
                if ui.button("Scan Folder").clicked() {
                    match scan_media_folder(PathBuf::from(&state.media_folder_input).as_path()) {
                        Ok(entries) => {
                            let svc = state.ensure_thumb_service(thumb_cache_dir.clone());
                            for entry in &entries {
                                svc.request(
                                    &entry.path,
                                    ThumbnailSpec {
                                        width: 128,
                                        height: 72,
                                    },
                                );
                            }
                            state.media_entries = entries;
                            state.media_scan_error = None;
                        }
                        Err(e) => {
                            state.media_scan_error = Some(e.to_string());
                        }
                    }
                }
            });
            if let Some(err) = &state.media_scan_error {
                ui.colored_label(Color32::LIGHT_RED, err);
            }
            ui.horizontal_wrapped(|ui| {
                ui.label("Studio Backdrops:");
                for (name, color) in [
                    ("Deep Navy", ColorRgba::new(15, 23, 42, 255)),
                    ("Midnight Purple", ColorRgba::new(46, 16, 101, 255)),
                    ("Warm Amber", ColorRgba::new(120, 53, 15, 255)),
                    ("Forest Teal", ColorRgba::new(17, 94, 89, 255)),
                ] {
                    if ui.button(name).clicked() {
                        commands.push(Command::SetBackgroundColor {
                            color,
                            label: name.to_string(),
                        });
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                let ctx = ui.ctx().clone();
                for entry in &state.media_entries {
                    section_card_frame(palette).show(ui, |ui| {
                        ui.vertical(|ui| {
                            if let Some(svc) = &state.thumb_service {
                                if let Some(rec) = svc.get(&entry.path) {
                                    if rec.ready {
                                        let thumb_str =
                                            rec.cache_path.to_string_lossy().to_string();
                                        if let Some(tex) = textures.get_or_load(&ctx, &thumb_str) {
                                            ui.image(egui::load::SizedTexture::new(
                                                tex.id(),
                                                egui::vec2(96.0, 54.0),
                                            ));
                                        }
                                    }
                                }
                            }
                            if ui.button(&entry.name).clicked() {
                                commands.push(Command::LoadMedia {
                                    layer: MediaLayerTarget::Background,
                                    path: entry.path.to_string_lossy().to_string(),
                                    is_video: entry.kind == MediaKind::Video,
                                    duration_ms: 15_000,
                                    loop_playback: true,
                                });
                            }
                        });
                    });
                }
            });
        }
        DrawerTab::Overlays => {
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut state.new_overlay_name);
                ui.label("Banner Text:");
                ui.text_edit_singleline(&mut state.new_overlay_text);
                ui.checkbox(&mut state.new_overlay_locked, "Locked");
                if ui.button("+ Create Overlay").clicked() {
                    let overlay = Overlay {
                        id: souffleur_core::ids::OverlayId::new(),
                        name: state.new_overlay_name.trim().to_string(),
                        locked: state.new_overlay_locked,
                        items: vec![
                            SlideItem {
                                id: ItemId::new(),
                                bounds: Rect::new(80.0, 880.0, 1760.0, 120.0),
                                z_index: 10,
                                opacity: 0.92,
                                template_decorative: false,
                                kind: SlideItemKind::Shape(ShapeItem {
                                    shape: ShapeKind::Rectangle {
                                        corner_radius: 12.0,
                                    },
                                    fill: ColorRgba::new(30, 64, 175, 235),
                                    stroke: None,
                                }),
                            },
                            SlideItem {
                                id: ItemId::new(),
                                bounds: Rect::new(110.0, 895.0, 1700.0, 90.0),
                                z_index: 11,
                                opacity: 1.0,
                                template_decorative: false,
                                kind: SlideItemKind::RichText(RichTextItem {
                                    text: state.new_overlay_text.clone(),
                                    style: RichTextStyle {
                                        font_size: 42.0,
                                        ..RichTextStyle::default()
                                    },
                                }),
                            },
                        ],
                    };
                    commands.push(Command::UpsertOverlay { overlay });
                }
            });
            ui.horizontal_wrapped(|ui| {
                let active_ids = live_state
                    .map(|l| l.active_overlay_ids.as_slice())
                    .unwrap_or(&[]);
                for ov in overlays {
                    let is_active = active_ids.contains(&ov.id);
                    section_card_frame(palette).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let label = if is_active {
                                format!("● {} (Live)", ov.name)
                            } else {
                                ov.name.clone()
                            };
                            if ui.selectable_label(is_active, label).clicked() {
                                if is_active {
                                    commands.push(Command::DeactivateOverlay { overlay_id: ov.id });
                                } else {
                                    commands.push(Command::TriggerOverlay { overlay_id: ov.id });
                                }
                            }
                            let lock_text = if ov.locked { "🔒 Locked" } else { "Unlock" };
                            if ui.small_button(lock_text).clicked() {
                                commands.push(Command::SetOverlayLocked {
                                    overlay_id: ov.id,
                                    locked: !ov.locked,
                                });
                            }
                        });
                    });
                }
            });
        }
        DrawerTab::Audio => {
            ui.horizontal(|ui| {
                ui.label("Audio Folder:");
                ui.text_edit_singleline(&mut state.audio_folder_input);
                if ui.button("Scan Audio").clicked() {
                    match scan_audio_folder(PathBuf::from(&state.audio_folder_input).as_path()) {
                        Ok(entries) => {
                            state.audio_entries = entries;
                            state.audio_scan_error = None;
                        }
                        Err(e) => {
                            state.audio_scan_error = Some(e.to_string());
                        }
                    }
                }
                if !state.audio_entries.is_empty() && ui.button("Play All (Loop)").clicked() {
                    let tracks = state
                        .audio_entries
                        .iter()
                        .map(|e| AudioTrack {
                            path: e.path.to_string_lossy().to_string(),
                            title: e.name.clone(),
                            duration_ms: 180_000,
                        })
                        .collect();
                    commands.push(Command::PlayAudioPlaylist {
                        playlist: AudioPlaylist {
                            id: ItemId::new(),
                            name: "Folder Playlist".to_string(),
                            tracks,
                            loop_playlist: true,
                        },
                        start_index: 0,
                    });
                }
            });
            if let Some(err) = &state.audio_scan_error {
                ui.colored_label(Color32::LIGHT_RED, err);
            }
            ui.horizontal_wrapped(|ui| {
                for entry in &state.audio_entries {
                    if ui.button(&entry.name).clicked() {
                        commands.push(Command::PlayAudioTrack {
                            path: entry.path.to_string_lossy().to_string(),
                            title: entry.name.clone(),
                            duration_ms: 180_000,
                        });
                    }
                }
            });
        }
        DrawerTab::Templates => {
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut state.new_template_name);
                ui.label("Size:");
                ui.add(egui::DragValue::new(&mut state.new_template_font_size).range(18.0..=140.0));
                if ui.button("+ Save Template").clicked() {
                    let tpl = Template {
                        id: souffleur_core::ids::TemplateId::new(),
                        name: state.new_template_name.trim().to_string(),
                        text_style: RichTextStyle {
                            font_size: state.new_template_font_size,
                            color: ColorRgba::new(
                                state.new_template_color[0],
                                state.new_template_color[1],
                                state.new_template_color[2],
                                state.new_template_color[3],
                            ),
                            ..RichTextStyle::default()
                        },
                        text_bounds: None,
                        decorative_items: Vec::new(),
                    };
                    commands.push(Command::UpsertTemplate { template: tpl });
                }
            });
            ui.horizontal_wrapped(|ui| {
                for tpl in templates {
                    section_card_frame(palette).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(&tpl.name);
                            if let Some(show) = active_show {
                                if ui.button("Apply to Active Show").clicked() {
                                    commands.push(Command::ApplyTemplateToShow {
                                        show_id: show.id,
                                        template_id: tpl.id,
                                    });
                                }
                            }
                        });
                    });
                }
            });
        }
        DrawerTab::Timers => {
            ui.horizontal(|ui| {
                ui.label("Quick Stage Countdown:");
                for (label, secs) in [
                    ("3 min", 180),
                    ("5 min", 300),
                    ("10 min", 600),
                    ("15 min", 900),
                ] {
                    if ui.button(label).clicked() {
                        commands.push(Command::StartCountdownTimer {
                            duration_secs: secs,
                        });
                    }
                }
                if ui.button("Stop Timer").clicked() {
                    commands.push(Command::StopCountdownTimer);
                }
            });
        }
        DrawerTab::Scripture => {
            ui.label("Offline Bible Engine (Phase 3) is next on the backlog.");
        }
    });
}
