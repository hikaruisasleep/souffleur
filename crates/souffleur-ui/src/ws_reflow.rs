//! Reflow / Plain-Text Lyrics Editor workspace.

use souffleur_control::Command;
use souffleur_domain::item::SlideItemKind;
use souffleur_domain::show::Show;

use crate::workspaces::{panel_frame, section_header_bar, UiPalette};

pub fn show_to_reflow_text(show: &Show) -> String {
    let mut parts = Vec::new();
    for entry in show
        .layouts
        .get(&show.active_layout_id)
        .map(|l| l.entries.as_slice())
        .unwrap_or(&[])
    {
        let Some(group) = show.groups.get(&entry.group_id) else {
            continue;
        };
        let mut block = if group.is_grouped() {
            vec![format!("[{}]", group.name)]
        } else {
            Vec::new()
        };
        for slide in group.all_slides() {
            let text: Vec<&str> = slide
                .items
                .iter()
                .filter_map(|i| match &i.kind {
                    SlideItemKind::RichText(rt) => Some(rt.text.as_str()),
                    _ => None,
                })
                .collect();
            if !text.is_empty() {
                block.push(text.join("\n"));
            }
        }
        parts.push(block.join("\n\n"));
    }
    parts.join("\n\n")
}

pub fn render_reflow_workspace(
    ui: &mut egui::Ui,
    title: &mut String,
    category: &mut String,
    text: &mut String,
    active_show: Option<&Show>,
    palette: UiPalette,
    commands: &mut Vec<Command>,
) {
    section_header_bar(ui, palette, "REFLOW / PLAIN-TEXT LYRICS EDITOR", |ui| {
        if let Some(show) = active_show {
            if ui.button("Load Active Show").clicked() {
                *title = show.metadata.title.clone();
                *category = show.category.clone();
                *text = show_to_reflow_text(show);
            }
        }
    });

    panel_frame(
        palette.sub_bar_bg,
        palette.seam_border,
        egui::Margin::symmetric(10, 6),
    )
    .show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label("Title:");
            ui.text_edit_singleline(title);
            ui.label("Category:");
            ui.text_edit_singleline(category);
            ui.separator();
            ui.label("Insert Header:");
            for hdr in [
                "[Verse 1]",
                "[Verse 2]",
                "[Chorus]",
                "[Pre-Chorus]",
                "[Bridge]",
                "[Tag]",
            ] {
                if ui.small_button(hdr).clicked() {
                    if !text.ends_with('\n') && !text.is_empty() {
                        text.push('\n');
                    }
                    text.push_str(&format!("\n{hdr}\n"));
                }
            }
        });
    });

    panel_frame(
        palette.canvas_well_bg,
        palette.seam_border,
        egui::Margin::same(10),
    )
    .show(ui, |ui| {
        ui.add(
            egui::TextEdit::multiline(text)
                .desired_rows(14)
                .desired_width(f32::INFINITY),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if let Some(show) = active_show {
                if ui.button("Update Active Show").clicked() {
                    commands.push(Command::ReplaceShowFromReflow {
                        show_id: show.id,
                        title: title.clone(),
                        category: category.clone(),
                        text: text.clone(),
                    });
                }
            }
            if ui.button("Import as New Show").clicked() {
                commands.push(Command::ImportPlainTextLyrics {
                    title: title.clone(),
                    category: category.clone(),
                    text: text.clone(),
                });
            }
        });
    });
}
