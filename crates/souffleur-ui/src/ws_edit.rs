//! Edit (Visual WYSIWYG Canvas) workspace: slide picker, pointer drag/resize with snaplines,
//! inline canvas text editing, item creation/deletion, and RichText/Shape style inspector.

use egui::text::LayoutJob;
use egui::{Align, Color32, FontId, Pos2, Rect as EguiRect, Sense, Stroke, Vec2};
use souffleur_control::Command;
use souffleur_core::i18n::{LogicalAlignment, TextDirection};
use souffleur_core::ids::{ItemId, SlideId, TimerId};
use souffleur_domain::color::{ColorRgba, Rect};
use souffleur_domain::item::{
    DigitalClockItem, RichTextItem, RichTextStyle, ShapeItem, ShapeKind, SlideItem, SlideItemKind,
    TimerItem, TimerMode,
};
use souffleur_domain::show::Show;

use crate::canvas::paint_wrapped_rich_text;
use crate::workspaces::compute_snap;

#[derive(Default)]
pub struct EditWorkspaceState {
    pub selected_slide_id: Option<SlideId>,
    pub selected_item_id: Option<ItemId>,
    pub editing_item_id: Option<ItemId>,
    pub focus_inline_editor: bool,
}

pub fn render_edit_workspace(
    ui: &mut egui::Ui,
    state: &mut EditWorkspaceState,
    active_show: Option<&Show>,
    commands: &mut Vec<Command>,
) {
    ui.heading("Edit Workspace (WYSIWYG Canvas)");
    ui.separator();
    let Some(show) = active_show else {
        ui.label("Activate or create a show to edit slide items.");
        return;
    };

    let resolved = show.resolve_layout(None);
    if resolved.is_empty() {
        ui.label("No enabled slides in active show.");
        return;
    }

    if state
        .selected_slide_id
        .is_none_or(|sid| !resolved.iter().any(|r| r.slide_id == sid))
    {
        state.selected_slide_id = Some(resolved[0].slide_id);
        state.editing_item_id = None;
        state.focus_inline_editor = false;
    }

    let current_rs = resolved
        .iter()
        .find(|r| Some(r.slide_id) == state.selected_slide_id)
        .unwrap_or(&resolved[0]);
    let group_id = current_rs.group_id;
    let slide = &current_rs.slide;

    if !state.focus_inline_editor
        && state
            .editing_item_id
            .is_some_and(|eid| !slide.items.iter().any(|i| i.id == eid))
    {
        state.editing_item_id = None;
    }

    let base_id = ui.id();

    egui::SidePanel::left("edit_slides_panel")
        .resizable(true)
        .default_width(210.0)
        .width_range(130.0..=320.0)
        .show_inside(ui, |ui| {
            ui.strong("Slides");
            ui.separator();
            egui::ScrollArea::vertical()
                .id_salt("edit_slide_picker")
                .show(ui, |ui| {
                    for (idx, rs) in resolved.iter().enumerate() {
                        let preview = rs
                            .slide
                            .items
                            .iter()
                            .find_map(|i| match &i.kind {
                                SlideItemKind::RichText(rt) => {
                                    Some(rt.text.lines().next().unwrap_or(""))
                                }
                                _ => None,
                            })
                            .unwrap_or("(Slide)");
                        let selected = state.selected_slide_id == Some(rs.slide_id);
                        if ui
                            .selectable_label(
                                selected,
                                format!("{}. [{}] {}", idx + 1, rs.group_name, preview),
                            )
                            .clicked()
                        {
                            state.selected_slide_id = Some(rs.slide_id);
                            state.selected_item_id = rs.slide.items.first().map(|i| i.id);
                            state.editing_item_id = None;
                            state.focus_inline_editor = false;
                        }
                    }
                });
        });

    egui::SidePanel::right("edit_inspector_panel")
        .resizable(true)
        .default_width(240.0)
        .width_range(160.0..=360.0)
        .show_inside(ui, |ui| {
            ui.strong("Inspector");
            ui.separator();
            if let Some(item) = slide
                .items
                .iter()
                .find(|i| Some(i.id) == state.selected_item_id)
                .or_else(|| slide.items.first())
            {
                let mut edited = item.clone();
                let mut changed = false;
                if let SlideItemKind::RichText(rt) = &mut edited.kind {
                    let editing_this = state.editing_item_id == Some(item.id);
                    let toggle_label = if editing_this {
                        "Finish Text Edit"
                    } else {
                        "Edit Text on Canvas"
                    };
                    if ui.button(toggle_label).clicked() {
                        if editing_this {
                            state.editing_item_id = None;
                            state.focus_inline_editor = false;
                        } else {
                            state.selected_item_id = Some(item.id);
                            state.editing_item_id = Some(item.id);
                            state.focus_inline_editor = true;
                        }
                    }
                    if ui
                        .add(
                            egui::Slider::new(&mut rt.style.font_size, 14.0..=160.0)
                                .text("Font Size"),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .checkbox(&mut rt.style.shrink_to_fit, "Shrink to Fit")
                        .changed()
                    {
                        changed = true;
                    }
                    ui.horizontal(|ui| {
                        ui.label("Align:");
                        for (label, al) in [
                            ("Start", LogicalAlignment::Start),
                            ("Center", LogicalAlignment::Center),
                            ("End", LogicalAlignment::End),
                        ] {
                            if ui
                                .selectable_label(rt.style.alignment == al, label)
                                .clicked()
                            {
                                rt.style.alignment = al;
                                changed = true;
                            }
                        }
                    });
                }
                if ui
                    .add(egui::Slider::new(&mut edited.opacity, 0.0..=1.0).text("Opacity"))
                    .changed()
                {
                    changed = true;
                }
                if changed {
                    commands.push(Command::UpdateSlideItem {
                        show_id: show.id,
                        group_id,
                        slide_id: slide.id,
                        item: edited,
                    });
                }
                if ui.button("Delete Selected Item").clicked() {
                    if state.editing_item_id == Some(item.id) {
                        state.editing_item_id = None;
                        state.focus_inline_editor = false;
                    }
                    commands.push(Command::RemoveSlideItem {
                        show_id: show.id,
                        group_id,
                        slide_id: slide.id,
                        item_id: item.id,
                    });
                }
            }
            ui.separator();
            let mut notes = slide.notes.clone();
            ui.label("Stage Notes:");
            if ui.text_edit_multiline(&mut notes).changed() {
                commands.push(Command::UpdateSlideNotes {
                    show_id: show.id,
                    group_id,
                    slide_id: slide.id,
                    notes,
                });
            }
        });

    egui::CentralPanel::default().show_inside(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui.button("+ Text").clicked() {
                let new_id = ItemId::new();
                commands.push(Command::AddSlideItem {
                    show_id: show.id,
                    group_id,
                    slide_id: slide.id,
                    item: SlideItem {
                        id: new_id,
                        bounds: Rect::new(360.0, 400.0, 1200.0, 280.0),
                        z_index: 1,
                        opacity: 1.0,
                        template_decorative: false,
                        kind: SlideItemKind::RichText(RichTextItem {
                            text: "New Text".to_string(),
                            style: RichTextStyle::default(),
                        }),
                    },
                });
                state.selected_item_id = Some(new_id);
                state.editing_item_id = Some(new_id);
                state.focus_inline_editor = true;
                ui.ctx().request_repaint();
            }
            if ui.button("+ Rect").clicked() {
                commands.push(Command::AddSlideItem {
                    show_id: show.id,
                    group_id,
                    slide_id: slide.id,
                    item: SlideItem {
                        id: ItemId::new(),
                        bounds: Rect::new(160.0, 840.0, 1600.0, 160.0),
                        z_index: 0,
                        opacity: 0.85,
                        template_decorative: false,
                        kind: SlideItemKind::Shape(ShapeItem {
                            shape: ShapeKind::Rectangle {
                                corner_radius: 12.0,
                            },
                            fill: ColorRgba::new(30, 58, 138, 220),
                            stroke: None,
                        }),
                    },
                });
            }
            if ui.button("+ Timer").clicked() {
                commands.push(Command::AddSlideItem {
                    show_id: show.id,
                    group_id,
                    slide_id: slide.id,
                    item: SlideItem {
                        id: ItemId::new(),
                        bounds: Rect::new(760.0, 60.0, 400.0, 100.0),
                        z_index: 2,
                        opacity: 1.0,
                        template_decorative: false,
                        kind: SlideItemKind::Timer(TimerItem {
                            timer_id: TimerId::new(),
                            mode: TimerMode::Countdown { duration_secs: 300 },
                            format: "MM:SS".to_string(),
                            style: RichTextStyle::default(),
                        }),
                    },
                });
            }
            if ui.button("+ Clock").clicked() {
                commands.push(Command::AddSlideItem {
                    show_id: show.id,
                    group_id,
                    slide_id: slide.id,
                    item: SlideItem {
                        id: ItemId::new(),
                        bounds: Rect::new(1520.0, 40.0, 340.0, 80.0),
                        z_index: 2,
                        opacity: 1.0,
                        template_decorative: false,
                        kind: SlideItemKind::Clock(DigitalClockItem {
                            format_24h: true,
                            show_seconds: true,
                            style: RichTextStyle::default(),
                        }),
                    },
                });
            }
        });

        if state.editing_item_id.is_none()
            && !ui.ctx().wants_keyboard_input()
            && ui.input(|i| i.key_pressed(egui::Key::Enter))
        {
            if let Some(item_id) = state.selected_item_id {
                if slide
                    .items
                    .iter()
                    .any(|i| i.id == item_id && matches!(i.kind, SlideItemKind::RichText(_)))
                {
                    state.editing_item_id = Some(item_id);
                    state.focus_inline_editor = true;
                }
            }
        }

        let avail_w = ui.available_width().max(240.0);
        let avail_h = (ui.available_height() - 28.0).max(135.0);
        let canvas_w = avail_w.min(avail_h * 16.0 / 9.0).max(240.0);
        let canvas_h = canvas_w * 9.0 / 16.0;
        let (canvas_rect, canvas_resp) =
            ui.allocate_exact_size(Vec2::new(canvas_w, canvas_h), Sense::click());
        if canvas_resp.clicked() {
            state.editing_item_id = None;
            state.focus_inline_editor = false;
        }

        let painter = ui.painter_at(canvas_rect);
        painter.rect_filled(canvas_rect, 4.0, Color32::from_rgb(15, 23, 42));

        let sx = canvas_rect.width() / 1920.0;
        let sy = canvas_rect.height() / 1080.0;

        for item in &slide.items {
            let mut b = item.bounds;
            let guides = compute_snap(&mut b, 1920.0, 1080.0, 16.0);
            let item_rect = EguiRect::from_min_size(
                Pos2::new(canvas_rect.left() + b.x * sx, canvas_rect.top() + b.y * sy),
                Vec2::new((b.width * sx).max(16.0), (b.height * sy).max(16.0)),
            );
            let is_selected = state.selected_item_id == Some(item.id);
            let is_editing = state.editing_item_id == Some(item.id)
                && matches!(item.kind, SlideItemKind::RichText(_));

            if is_editing {
                if let SlideItemKind::RichText(rt) = &item.kind {
                    painter.rect_filled(
                        item_rect,
                        2.0,
                        Color32::from_rgba_unmultiplied(56, 189, 248, 24),
                    );
                    let eff = rt.compute_effective_font_size(item.bounds.width, item.bounds.height);
                    let font_px = (eff * sy).max(6.0);
                    let text_color =
                        Color32::from_rgb(rt.style.color.r, rt.style.color.g, rt.style.color.b);
                    let phys_align = rt.style.alignment.resolve(TextDirection::Ltr);
                    let halign = match phys_align {
                        souffleur_core::i18n::PhysicalAlignment::Left => Align::LEFT,
                        souffleur_core::i18n::PhysicalAlignment::Center => Align::Center,
                        souffleur_core::i18n::PhysicalAlignment::Right => Align::RIGHT,
                    };
                    let max_w = (item_rect.width() - 4.0).max(8.0);
                    let mut job = LayoutJob::simple(
                        rt.text.clone(),
                        FontId::proportional(font_px),
                        text_color,
                        max_w,
                    );
                    job.halign = halign;
                    let galley_h = ui.ctx().fonts(|f| f.layout_job(job).size().y);
                    let top_pad = ((item_rect.height() - galley_h) * 0.5).max(2.0);
                    let edit_rect = EguiRect::from_min_max(
                        Pos2::new(item_rect.left() + 2.0, item_rect.top() + top_pad),
                        Pos2::new(item_rect.right() - 2.0, item_rect.bottom() - 2.0),
                    );

                    let mut edited_text = rt.text.clone();
                    let was_opening = state.focus_inline_editor;
                    let edit_resp = ui
                        .allocate_new_ui(egui::UiBuilder::new().max_rect(edit_rect), |ui| {
                            ui.set_clip_rect(item_rect);
                            ui.add(
                                egui::TextEdit::multiline(&mut edited_text)
                                    .id(base_id.with(("inline_text_edit", item.id)))
                                    .frame(false)
                                    .font(FontId::proportional(font_px))
                                    .text_color(text_color)
                                    .horizontal_align(halign)
                                    .desired_width((item_rect.width() - 4.0).max(16.0))
                                    .desired_rows(1),
                            )
                        })
                        .inner;

                    if state.focus_inline_editor {
                        edit_resp.request_focus();
                        state.focus_inline_editor = false;
                    }
                    if edit_resp.changed() {
                        let mut updated = item.clone();
                        if let SlideItemKind::RichText(updated_rt) = &mut updated.kind {
                            updated_rt.text = edited_text;
                        }
                        commands.push(Command::UpdateSlideItem {
                            show_id: show.id,
                            group_id,
                            slide_id: slide.id,
                            item: updated,
                        });
                    } else if !was_opening
                        && (ui.input(|i| i.key_pressed(egui::Key::Escape))
                            || edit_resp.clicked_elsewhere())
                    {
                        state.editing_item_id = None;
                        edit_resp.surrender_focus();
                    }
                }
            } else {
                let resp = ui.interact(item_rect, base_id.with(item.id), Sense::click_and_drag());
                let is_rich_text = matches!(item.kind, SlideItemKind::RichText(_));
                if resp.double_clicked() && is_rich_text {
                    state.selected_item_id = Some(item.id);
                    state.editing_item_id = Some(item.id);
                    state.focus_inline_editor = true;
                } else if resp.clicked() && is_selected && is_rich_text && !resp.dragged() {
                    state.editing_item_id = Some(item.id);
                    state.focus_inline_editor = true;
                } else if resp.clicked() || resp.drag_started() {
                    state.selected_item_id = Some(item.id);
                    state.editing_item_id = None;
                    state.focus_inline_editor = false;
                }
                if resp.dragged() {
                    let delta = resp.drag_delta();
                    let mut moved = item.clone();
                    moved.bounds.x =
                        (moved.bounds.x + delta.x / sx).clamp(0.0, 1920.0 - moved.bounds.width);
                    moved.bounds.y =
                        (moved.bounds.y + delta.y / sy).clamp(0.0, 1080.0 - moved.bounds.height);
                    compute_snap(&mut moved.bounds, 1920.0, 1080.0, 16.0);
                    commands.push(Command::UpdateSlideItem {
                        show_id: show.id,
                        group_id,
                        slide_id: slide.id,
                        item: moved,
                    });
                }

                match &item.kind {
                    SlideItemKind::Shape(s) => {
                        painter.rect_filled(
                            item_rect,
                            2.0,
                            Color32::from_rgba_unmultiplied(s.fill.r, s.fill.g, s.fill.b, s.fill.a),
                        );
                    }
                    SlideItemKind::RichText(rt) => {
                        let eff =
                            rt.compute_effective_font_size(item.bounds.width, item.bounds.height);
                        let font_px = (eff * sy).max(3.0);
                        let phys_align = rt.style.alignment.resolve(TextDirection::Ltr);
                        paint_wrapped_rich_text(
                            &painter,
                            ui.ctx(),
                            item_rect,
                            &rt.text,
                            font_px,
                            Color32::from_rgb(rt.style.color.r, rt.style.color.g, rt.style.color.b),
                            phys_align,
                            None,
                        );
                    }
                    SlideItemKind::Timer(timer) => {
                        let secs = match timer.mode {
                            TimerMode::Countdown { duration_secs } => duration_secs,
                            TimerMode::CountUp => 0,
                        };
                        let label = format!("{:02}:{:02}", secs / 60, secs % 60);
                        let font_px = (timer.style.font_size * sy).max(8.0);
                        painter.text(
                            item_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            label,
                            FontId::monospace(font_px),
                            Color32::from_rgb(
                                timer.style.color.r,
                                timer.style.color.g,
                                timer.style.color.b,
                            ),
                        );
                    }
                    SlideItemKind::Clock(_) => {
                        let font_px = (32.0 * sy).max(8.0);
                        painter.text(
                            item_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "12:00:00",
                            FontId::monospace(font_px),
                            Color32::from_rgb(248, 250, 252),
                        );
                    }
                    SlideItemKind::Media(_) => {}
                }
            }

            let stroke_color = if is_editing {
                Color32::from_rgb(56, 189, 248)
            } else if is_selected {
                Color32::YELLOW
            } else {
                Color32::LIGHT_BLUE
            };
            painter.rect_stroke(
                item_rect,
                2.0,
                Stroke::new(
                    if is_selected || is_editing { 2.0 } else { 1.0 },
                    stroke_color,
                ),
                egui::StrokeKind::Inside,
            );
            if is_selected {
                if guides.vertical_center {
                    painter.line_segment(
                        [canvas_rect.center_top(), canvas_rect.center_bottom()],
                        Stroke::new(1.0, Color32::from_rgb(250, 204, 21)),
                    );
                }
                if guides.horizontal_center {
                    painter.line_segment(
                        [canvas_rect.left_center(), canvas_rect.right_center()],
                        Stroke::new(1.0, Color32::from_rgb(250, 204, 21)),
                    );
                }
                let handle = EguiRect::from_center_size(item_rect.max, Vec2::splat(10.0));
                painter.rect_filled(handle, 2.0, Color32::YELLOW);
                let h_resp = ui.interact(handle, base_id.with(("resize", item.id)), Sense::drag());
                if h_resp.dragged() {
                    let delta = h_resp.drag_delta();
                    let mut resized = item.clone();
                    resized.bounds.width =
                        (resized.bounds.width + delta.x / sx).clamp(40.0, 1920.0);
                    resized.bounds.height =
                        (resized.bounds.height + delta.y / sy).clamp(30.0, 1080.0);
                    commands.push(Command::UpdateSlideItem {
                        show_id: show.id,
                        group_id,
                        slide_id: slide.id,
                        item: resized,
                    });
                }
            }
        }

        ui.add_space(4.0);
        ui.small(
            "Double-click text (or press Enter) to edit inline • Esc or click outside to finish",
        );
    });
}
