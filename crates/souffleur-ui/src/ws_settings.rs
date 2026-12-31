//! Settings workspace: General (locale, portable/local storage, backups, PDF/bundle export),
//! Customizable Keyboard Shortcuts, Multi-Monitor Output Routing, Output Styles, and Themes.

use souffleur_compositor::output::{MonitorInfo, OutputConfig};
use souffleur_compositor::style::MetadataDisplayRule;
use souffleur_control::{Command, LocaleInfoSnapshot, StatusSnapshot, StorageInfoSnapshot};
use souffleur_core::ids::GroupId;
use souffleur_domain::show::Show;
use souffleur_render_vk::monitors::enumerate_windows_monitors;
use souffleur_storage::backup::BackupManifest;
use souffleur_storage::layout::{KeyBindingsConfig, OutputMonitorRouting};

use crate::shortcuts::format_egui_key;
use crate::workspaces::{section_card_frame, section_header_bar, UiPalette, UiTheme};

/// Which shortcut slot is currently waiting for a keypress in Settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindingTarget {
    NextSlide,
    NextSlideAlt,
    PreviousSlide,
    ClearAll,
    ClearBackground,
    ClearSlide,
    ClearOverlays,
    ClearAudio,
    Section(String),
    ActiveShowGroup(GroupId),
}

#[derive(Default)]
pub struct SettingsWorkspaceState {
    pub backup_label: String,
    pub export_path: String,
    pub capturing_binding: Option<BindingTarget>,
}

fn binding_button_row(
    ui: &mut egui::Ui,
    label: &str,
    current_key: &str,
    target: BindingTarget,
    capturing: &mut Option<BindingTarget>,
) {
    let is_capturing = capturing.as_ref() == Some(&target);
    ui.horizontal(|ui| {
        ui.label(format!("{label}:"));
        let btn_label = if is_capturing {
            "Press key...".to_string()
        } else if current_key.is_empty() {
            "(Unbound)".to_string()
        } else {
            current_key.to_string()
        };
        if ui.selectable_label(is_capturing, btn_label).clicked() {
            *capturing = if is_capturing { None } else { Some(target) };
        }
        if is_capturing && ui.small_button("Cancel").clicked() {
            *capturing = None;
        }
    });
}

fn render_monitor_selector(
    ui: &mut egui::Ui,
    label: &str,
    selected: &mut Option<String>,
    monitors: &[MonitorInfo],
) {
    ui.horizontal_wrapped(|ui| {
        ui.strong(format!("{label}:"));
        if ui
            .selectable_label(selected.is_none(), "Windowed (Unassigned)")
            .clicked()
        {
            *selected = None;
        }
        for m in monitors {
            let is_sel = selected.as_deref() == Some(m.name.as_str());
            let text = format!(
                "{} ({}x{} @ {},{})",
                m.name, m.bounds.width, m.bounds.height, m.bounds.x, m.bounds.y
            );
            if ui.selectable_label(is_sel, text).clicked() {
                *selected = Some(m.name.clone());
            }
        }
        let status = match selected
            .as_deref()
            .filter(|name| monitors.iter().any(|m| m.name == *name))
        {
            Some(name) => format!("Mode: Borderless Fullscreen on {name}"),
            None => "Mode: Separate Window (no monitor assigned)".to_string(),
        };
        ui.small(status);
    });
}

#[allow(clippy::too_many_arguments)]
pub fn render_settings_workspace(
    ui: &mut egui::Ui,
    state: &mut SettingsWorkspaceState,
    theme: &mut UiTheme,
    locale_info: Option<&LocaleInfoSnapshot>,
    status: Option<&StatusSnapshot>,
    storage_info: Option<&StorageInfoSnapshot>,
    backups: &[BackupManifest],
    monitors: &mut Vec<MonitorInfo>,
    output_routing: &mut OutputMonitorRouting,
    keybindings: &mut KeyBindingsConfig,
    audience_output: &mut OutputConfig,
    broadcast_output: &mut OutputConfig,
    audience_window_open: &mut bool,
    broadcast_window_open: &mut bool,
    stage_window_open: &mut bool,
    active_show: Option<&Show>,
    palette: UiPalette,
    commands: &mut Vec<Command>,
) {
    if state.export_path.is_empty() {
        state.export_path = "souffleur_export.pdf".to_string();
    }

    if let Some(target) = state.capturing_binding.clone() {
        let pressed_key = ui.input(|i| {
            i.events.iter().find_map(|ev| match ev {
                egui::Event::Key {
                    key, pressed: true, ..
                } => format_egui_key(*key),
                _ => None,
            })
        });
        if let Some(key_name) = pressed_key {
            match target {
                BindingTarget::NextSlide => keybindings.next_slide = key_name.to_string(),
                BindingTarget::NextSlideAlt => keybindings.next_slide_alt = key_name.to_string(),
                BindingTarget::PreviousSlide => keybindings.previous_slide = key_name.to_string(),
                BindingTarget::ClearAll => keybindings.clear_all = key_name.to_string(),
                BindingTarget::ClearBackground => {
                    keybindings.clear_background = key_name.to_string();
                }
                BindingTarget::ClearSlide => keybindings.clear_slide = key_name.to_string(),
                BindingTarget::ClearOverlays => keybindings.clear_overlays = key_name.to_string(),
                BindingTarget::ClearAudio => keybindings.clear_audio = key_name.to_string(),
                BindingTarget::Section(section) => {
                    keybindings
                        .section_jump_keys
                        .insert(section, key_name.to_string());
                }
                BindingTarget::ActiveShowGroup(group_id) => {
                    if let Some(show) = active_show {
                        let ch = (key_name.len() == 1)
                            .then(|| key_name.chars().next())
                            .flatten();
                        commands.push(Command::SetGroupShortcut {
                            show_id: show.id,
                            group_id,
                            shortcut: ch,
                        });
                    }
                }
            }
            state.capturing_binding = None;
        }
    }

    egui::Frame::NONE
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                section_card_frame(palette).show(ui, |ui| {
                    section_header_bar(ui, palette, "APPEARANCE & LOCALE", |_| {});
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.label("UI Theme:");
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
                        ui.horizontal_wrapped(|ui| {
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
                });

                ui.add_space(8.0);
                section_card_frame(palette).show(ui, |ui| {
                    section_header_bar(ui, palette, "MULTI-MONITOR OUTPUT CONFIGURATION", |ui| {
                        if ui.small_button("Refresh Monitors").clicked() {
                            *monitors = enumerate_windows_monitors();
                        }
                        if ui
                            .add_enabled(
                                monitors.len() > 1,
                                egui::Button::new("Auto-Assign Secondary").small(),
                            )
                            .clicked()
                        {
                            let non_primary: Vec<&MonitorInfo> =
                                monitors.iter().filter(|m| !m.primary).collect();
                            if let Some(m0) = non_primary.first() {
                                output_routing.audience_monitor = Some(m0.name.clone());
                            }
                            if let Some(m1) = non_primary.get(1) {
                                output_routing.stage_monitor = Some(m1.name.clone());
                            }
                        }
                    });
                    ui.add_space(4.0);
                    render_monitor_selector(
                        ui,
                        "Audience Output",
                        &mut output_routing.audience_monitor,
                        monitors,
                    );
                    render_monitor_selector(
                        ui,
                        "Broadcast Lower-Third",
                        &mut output_routing.broadcast_monitor,
                        monitors,
                    );
                    render_monitor_selector(
                        ui,
                        "Stage Confidence",
                        &mut output_routing.stage_monitor,
                        monitors,
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.toggle_value(audience_window_open, "Open Audience Output");
                        ui.toggle_value(broadcast_window_open, "Open Broadcast Output");
                        ui.toggle_value(stage_window_open, "Open Stage Output");
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Broadcast Max Lines:");
                        let mut max_lines = broadcast_output.style.max_visible_lines.unwrap_or(2);
                        if ui
                            .add(egui::DragValue::new(&mut max_lines).range(1..=8))
                            .changed()
                        {
                            broadcast_output.style.max_visible_lines = Some(max_lines);
                        }
                        ui.checkbox(
                            &mut broadcast_output.style.transparent_alpha,
                            "Broadcast Transparent Alpha",
                        );
                        ui.checkbox(
                            &mut audience_output.style.enable_background,
                            "Audience Background Enabled",
                        );
                        let show_meta = !matches!(
                            audience_output.style.metadata_rule,
                            MetadataDisplayRule::Never
                        );
                        let mut meta_toggle = show_meta;
                        if ui
                            .checkbox(&mut meta_toggle, "Show Metadata Footer")
                            .changed()
                        {
                            audience_output.style.metadata_rule = if meta_toggle {
                                MetadataDisplayRule::FirstSlideOnly
                            } else {
                                MetadataDisplayRule::Never
                            };
                        }
                    });
                });

                ui.add_space(8.0);
                section_card_frame(palette).show(ui, |ui| {
                    section_header_bar(ui, palette, "KEYBOARD SHORTCUTS", |ui| {
                        if ui.small_button("Reset Defaults").clicked() {
                            *keybindings = KeyBindingsConfig::default();
                            state.capturing_binding = None;
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.vertical(|ui| {
                            ui.strong("Navigation & Clears");
                            binding_button_row(
                                ui,
                                "Next Slide",
                                &keybindings.next_slide,
                                BindingTarget::NextSlide,
                                &mut state.capturing_binding,
                            );
                            binding_button_row(
                                ui,
                                "Next Slide (Alt)",
                                &keybindings.next_slide_alt,
                                BindingTarget::NextSlideAlt,
                                &mut state.capturing_binding,
                            );
                            binding_button_row(
                                ui,
                                "Previous Slide",
                                &keybindings.previous_slide,
                                BindingTarget::PreviousSlide,
                                &mut state.capturing_binding,
                            );
                            binding_button_row(
                                ui,
                                "Clear All",
                                &keybindings.clear_all,
                                BindingTarget::ClearAll,
                                &mut state.capturing_binding,
                            );
                            binding_button_row(
                                ui,
                                "Clear Background",
                                &keybindings.clear_background,
                                BindingTarget::ClearBackground,
                                &mut state.capturing_binding,
                            );
                            binding_button_row(
                                ui,
                                "Clear Slide",
                                &keybindings.clear_slide,
                                BindingTarget::ClearSlide,
                                &mut state.capturing_binding,
                            );
                            binding_button_row(
                                ui,
                                "Clear Overlays",
                                &keybindings.clear_overlays,
                                BindingTarget::ClearOverlays,
                                &mut state.capturing_binding,
                            );
                            binding_button_row(
                                ui,
                                "Clear Audio",
                                &keybindings.clear_audio,
                                BindingTarget::ClearAudio,
                                &mut state.capturing_binding,
                            );
                        });
                        ui.separator();
                        ui.vertical(|ui| {
                            ui.strong("Global Section Jumps");
                            let sections: Vec<(String, String)> = keybindings
                                .section_jump_keys
                                .iter()
                                .map(|(k, v)| (k.clone(), v.clone()))
                                .collect();
                            for (section, key) in sections {
                                binding_button_row(
                                    ui,
                                    &section,
                                    &key,
                                    BindingTarget::Section(section.clone()),
                                    &mut state.capturing_binding,
                                );
                            }
                        });
                        if let Some(show) = active_show {
                            ui.separator();
                            ui.vertical(|ui| {
                                ui.strong(format!("Active Show Groups ({})", show.metadata.title));
                                for g in show.groups.values() {
                                    let key_str =
                                        g.shortcut.map(|c| c.to_string()).unwrap_or_default();
                                    binding_button_row(
                                        ui,
                                        &g.name,
                                        &key_str,
                                        BindingTarget::ActiveShowGroup(g.id),
                                        &mut state.capturing_binding,
                                    );
                                }
                            });
                        }
                    });
                });

                ui.add_space(8.0);
                section_card_frame(palette).show(ui, |ui| {
                    section_header_bar(ui, palette, "PORTABLE STORAGE, BACKUPS & EXPORT", |_| {});
                    ui.add_space(4.0);
                    if let Some(si) = storage_info {
                        ui.label(format!(
                            "Portable Data: {}",
                            si.portable_root.as_deref().unwrap_or("(in-memory)")
                        ));
                        ui.label(format!(
                            "Machine-Local Cache: {}",
                            si.local_root.as_deref().unwrap_or("(in-memory)")
                        ));
                        if let Some(rep) = &si.recovery_report {
                            ui.label(format!("Startup Recovery: {:?}", rep.source));
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.text_edit_singleline(&mut state.backup_label);
                        if ui.button("Create Backup").clicked() {
                            let label = if state.backup_label.trim().is_empty() {
                                "Manual Snapshot".to_string()
                            } else {
                                state.backup_label.trim().to_string()
                            };
                            commands.push(Command::CreateBackup { label });
                            state.backup_label.clear();
                        }
                        if let Some(show) = active_show {
                            ui.text_edit_singleline(&mut state.export_path);
                            if ui.button("Export Active Show PDF").clicked() {
                                commands.push(Command::ExportShowPdf {
                                    show_id: show.id,
                                    path: state.export_path.clone(),
                                });
                            }
                        }
                    });
                    for b in backups.iter().take(5) {
                        ui.horizontal(|ui| {
                            ui.label(format!("{} ({} bytes)", b.filename, b.byte_len));
                            if ui.small_button("Restore").clicked() {
                                commands.push(Command::RestoreBackup {
                                    filename: b.filename.clone(),
                                });
                            }
                        });
                    }
                });
            });
        });
}
