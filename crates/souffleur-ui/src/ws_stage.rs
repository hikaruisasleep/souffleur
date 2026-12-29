//! Stage Confidence workspace: live performer confidence preview, countdown timers,
//! and flashing operator stage cues.

use egui::{Sense, Vec2};
use souffleur_control::{Command, StageLiveSnapshot};

use crate::canvas::render_stage_confidence_view;

#[allow(clippy::too_many_arguments)]
pub fn render_stage_workspace(
    ui: &mut egui::Ui,
    stage_snapshot: Option<&StageLiveSnapshot>,
    message_input: &mut String,
    flash: &mut bool,
    stage_window_open: &mut bool,
    wall_clock: &str,
    flash_on: bool,
    commands: &mut Vec<Command>,
) {
    ui.heading("Stage Confidence & Live Operator Cue");
    ui.separator();

    ui.horizontal_wrapped(|ui| {
        ui.label("Stage Message:");
        ui.text_edit_singleline(message_input);
        ui.checkbox(flash, "Flash Alert");
        if ui.button("Send Cue").clicked() {
            commands.push(Command::SendStageMessage {
                text: message_input.clone(),
                flash: *flash,
            });
        }
        if ui.button("Clear Cue").clicked() {
            commands.push(Command::ClearStageMessage);
        }
        ui.separator();
        ui.toggle_value(stage_window_open, "Open Live Stage Window");
    });

    ui.horizontal_wrapped(|ui| {
        ui.label("Stage Countdown:");
        for (label, secs) in [("3:00", 180), ("5:00", 300), ("10:00", 600)] {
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

    ui.add_space(6.0);
    if let Some(stage) = stage_snapshot {
        let avail_w = ui.available_width().max(320.0);
        let avail_h = ui.available_height().max(220.0);
        let w = avail_w.min(avail_h * 16.0 / 9.0).max(320.0);
        let h = w * 9.0 / 16.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
        render_stage_confidence_view(ui, rect, stage, wall_clock, flash_on);
    }
}
