//! Settings workspace: General (locale, portable/local storage, backups, PDF/bundle export),
//! Outputs & Monitors (physical windows, broadcast alpha, output styles), and Themes.

use souffleur_compositor::output::{MonitorInfo, OutputConfig};
use souffleur_compositor::style::MetadataDisplayRule;
use souffleur_control::{Command, LocaleInfoSnapshot, StatusSnapshot, StorageInfoSnapshot};
use souffleur_domain::show::Show;
use souffleur_storage::backup::BackupManifest;

use crate::workspaces::UiTheme;

#[derive(Default)]
pub struct SettingsWorkspaceState {
    pub backup_label: String,
    pub export_path: String,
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
    monitors: &[MonitorInfo],
    audience_output: &mut OutputConfig,
    broadcast_output: &mut OutputConfig,
    audience_window_open: &mut bool,
    broadcast_window_open: &mut bool,
    stage_window_open: &mut bool,
    active_show: Option<&Show>,
    commands: &mut Vec<Command>,
) {
    if state.export_path.is_empty() {
        state.export_path = "souffleur_export.pdf".to_string();
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.heading("Settings");
        ui.separator();

        // 1. Themes & Locale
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

        ui.separator();
        ui.heading("Live Output Windows & Physical Monitors");
        for m in monitors {
            ui.label(format!(
                "Monitor: {} — {}x{} @ ({}, {})",
                m.name, m.bounds.width, m.bounds.height, m.bounds.x, m.bounds.y
            ));
        }
        ui.horizontal_wrapped(|ui| {
            ui.toggle_value(audience_window_open, "Open Audience Window");
            ui.toggle_value(broadcast_window_open, "Open Broadcast Lower-Third Window");
            ui.toggle_value(stage_window_open, "Open Stage Confidence Window");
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

        ui.separator();
        ui.heading("Portable Storage, Backups & Export");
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
}
