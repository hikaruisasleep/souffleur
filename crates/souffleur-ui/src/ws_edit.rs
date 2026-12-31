//! Edit (Visual WYSIWYG Canvas) workspace: slide picker with right-click Copy/Cut/Paste/Delete,
//! add slides/groups, pointer drag/resize with snaplines, inline canvas text editing,
//! item creation/deletion, opacity-aware rendering, and RichText/Shape style inspector.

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
use souffleur_domain::show::{Show, Slide};

use crate::canvas::{paint_wrapped_rich_text, render_slide_card, to_color32, TextureCache};
use crate::workspaces::{
    compute_snap, panel_frame, render_slide_group_menu_items, section_header_bar, UiPalette,
};

#[derive(Default)]
pub struct EditWorkspaceState {
    pub selected_slide_id: Option<SlideId>,
    pub selected_item_id: Option<ItemId>,
    pub editing_item_id: Option<ItemId>,
    pub focus_inline_editor: bool,
    pub custom_group_name: String,
    pub item_clipboard: Option<SlideItem>,
}

/// Deep-clones a [`Slide`] with fresh [`SlideId`] and [`ItemId`]s for Paste / Duplicate.
pub fn clone_slide_with_fresh_ids(slide: &Slide) -> Slide {
    let mut cloned = slide.clone();
    cloned.id = SlideId::new();
    cloned.hotkey = None;
    for item in &mut cloned.items {
        item.id = ItemId::new();
    }
    cloned
}

/// Deep-clones a [`SlideItem`] with a fresh [`ItemId`] and slight position offset.
pub fn clone_item_with_fresh_id(item: &SlideItem, offset: (f32, f32)) -> SlideItem {
    let mut cloned = item.clone();
    cloned.id = ItemId::new();
    cloned.bounds.x = (cloned.bounds.x + offset.0).clamp(0.0, 1920.0 - cloned.bounds.width);
    cloned.bounds.y = (cloned.bounds.y + offset.1).clamp(0.0, 1080.0 - cloned.bounds.height);
    cloned
}

#[allow(clippy::too_many_arguments)]
pub fn render_edit_workspace(
    ui: &mut egui::Ui,
    state: &mut EditWorkspaceState,
    active_show: Option<&Show>,
    textures: &mut TextureCache,
    timer_remaining_secs: Option<u64>,
    wall_clock: &str,
    palette: UiPalette,
    slide_clipboard: &mut Vec<Slide>,
    commands: &mut Vec<Command>,
) {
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
    let total_slides = resolved.len();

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
        .default_width(230.0)
        .width_range(150.0..=360.0)
        .frame(panel_frame(
            palette.sidebar_bg,
            palette.seam_border,
            egui::Margin::same(8),
        ))
        .show_inside(ui, |ui| {
            section_header_bar(ui, palette, "SLIDES", |ui| {
                if ui.small_button("+ Slide").clicked() {
                    commands.push(Command::AddSlide {
                        show_id: show.id,
                        group_id,
                        text: "New Slide".to_string(),
                    });
                }
            });
            ui.add_space(4.0);

            egui::ScrollArea::vertical()
                .id_salt("edit_slide_picker")
                .show(ui, |ui| {
                    let thumb_w = (ui.available_width() - 8.0).clamp(120.0, 220.0);
                    let thumb_h = thumb_w * 9.0 / 16.0 + 20.0;
                    for (idx, rs) in resolved.iter().enumerate() {
                        let selected = state.selected_slide_id == Some(rs.slide_id);
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(thumb_w, thumb_h), Sense::click());
                        render_slide_card(
                            ui,
                            rect,
                            &rs.slide,
                            idx + 1,
                            rs.is_group_leader.then_some(rs.group_name.as_str()),
                            None,
                            rs.group_color,
                            false,
                            selected,
                            textures,
                            timer_remaining_secs,
                            wall_clock,
                        );
                        ui.add_space(4.0);
                        if resp.clicked() {
                            state.selected_slide_id = Some(rs.slide_id);
                            state.selected_item_id = None;
                            state.editing_item_id = None;
                            state.focus_inline_editor = false;
                        }
                        resp.context_menu(|ui| {
                            render_slide_group_menu_items(
                                ui,
                                show,
                                rs,
                                &mut state.custom_group_name,
                                commands,
                            );
                            ui.separator();
                            if ui.button("Copy Slide (Ctrl+C)").clicked() {
                                *slide_clipboard = vec![rs.slide.clone()];
                                ui.close_menu();
                            }
                            if ui
                                .add_enabled(total_slides > 1, egui::Button::new("Cut Slide"))
                                .clicked()
                            {
                                *slide_clipboard = vec![rs.slide.clone()];
                                commands.push(Command::RemoveSlide {
                                    show_id: show.id,
                                    group_id: rs.group_id,
                                    slide_id: rs.slide_id,
                                });
                                ui.close_menu();
                            }
                            if ui
                                .add_enabled(
                                    !slide_clipboard.is_empty(),
                                    egui::Button::new("Paste Slide(s) After (Ctrl+V)"),
                                )
                                .clicked()
                            {
                                let pasted: Vec<Slide> = slide_clipboard
                                    .iter()
                                    .map(clone_slide_with_fresh_ids)
                                    .collect();
                                if let Some(first) = pasted.first() {
                                    state.selected_slide_id = Some(first.id);
                                }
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
                                state.selected_slide_id = Some(dup.id);
                                commands.push(Command::InsertSlide {
                                    show_id: show.id,
                                    group_id: rs.group_id,
                                    after_slide_id: Some(rs.slide_id),
                                    slide: dup,
                                });
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui
                                .add_enabled(total_slides > 1, egui::Button::new("Delete Slide"))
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

    egui::SidePanel::right("edit_inspector_panel")
        .resizable(true)
        .default_width(240.0)
        .width_range(160.0..=360.0)
        .frame(panel_frame(
            palette.inspector_bg,
            palette.seam_border,
            egui::Margin::same(8),
        ))
        .show_inside(ui, |ui| {
            section_header_bar(ui, palette, "INSPECTOR", |_| {});
            ui.add_space(4.0);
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
                ui.horizontal(|ui| {
                    ui.label("Pos:");
                    if ui
                        .add(
                            egui::DragValue::new(&mut edited.bounds.x)
                                .range(0.0..=1920.0)
                                .speed(2.0)
                                .prefix("X: "),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .add(
                            egui::DragValue::new(&mut edited.bounds.y)
                                .range(0.0..=1080.0)
                                .speed(2.0)
                                .prefix("Y: "),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Size:");
                    if ui
                        .add(
                            egui::DragValue::new(&mut edited.bounds.width)
                                .range(40.0..=1920.0)
                                .speed(2.0)
                                .prefix("W: "),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                    if ui
                        .add(
                            egui::DragValue::new(&mut edited.bounds.height)
                                .range(30.0..=1080.0)
                                .speed(2.0)
                                .prefix("H: "),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                });
                if ui
                    .add(
                        egui::Slider::new(&mut edited.opacity, 0.0..=1.0)
                            .custom_formatter(|v, _| format!("{}%", (v * 100.0).round() as u32))
                            .text("Opacity"),
                    )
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
            ui.add_space(6.0);
            section_header_bar(ui, palette, "STAGE NOTES", |_| {});
            ui.add_space(4.0);
            let mut notes = slide.notes.clone();
            if ui.text_edit_multiline(&mut notes).changed() {
                commands.push(Command::UpdateSlideNotes {
                    show_id: show.id,
                    group_id,
                    slide_id: slide.id,
                    notes,
                });
            }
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
                    if ui.button("+ Slide").clicked() {
                commands.push(Command::AddSlide {
                    show_id: show.id,
                    group_id,
                    text: "New Slide".to_string(),
                });
            }
            ui.separator();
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
            });
            ui.add_space(8.0);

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
        canvas_resp.context_menu(|ui| {
            if ui
                .add_enabled(state.item_clipboard.is_some(), egui::Button::new("Paste Item"))
                .clicked()
            {
                if let Some(clip) = &state.item_clipboard {
                    let pasted = clone_item_with_fresh_id(clip, (32.0, 32.0));
                    state.selected_item_id = Some(pasted.id);
                    commands.push(Command::AddSlideItem {
                        show_id: show.id,
                        group_id,
                        slide_id: slide.id,
                        item: pasted,
                    });
                }
                ui.close_menu();
            }
            if ui
                .add_enabled(
                    !slide_clipboard.is_empty(),
                    egui::Button::new("Paste Slide(s) After Current (Ctrl+V)"),
                )
                .clicked()
            {
                let pasted: Vec<Slide> = slide_clipboard
                    .iter()
                    .map(clone_slide_with_fresh_ids)
                    .collect();
                if let Some(first) = pasted.first() {
                    state.selected_slide_id = Some(first.id);
                }
                commands.push(Command::InsertSlides {
                    show_id: show.id,
                    group_id,
                    after_slide_id: Some(slide.id),
                    slides: pasted,
                });
                ui.close_menu();
            }
        });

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
            let opacity = item.opacity.clamp(0.0, 1.0);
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
                    let text_color = to_color32(rt.style.color, opacity.max(0.15));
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
                } else if resp.clicked() || resp.drag_started() || resp.secondary_clicked() {
                    state.selected_item_id = Some(item.id);
                    state.editing_item_id = None;
                    state.focus_inline_editor = false;
                }
                resp.context_menu(|ui| {
                    if ui.button("Copy Item").clicked() {
                        state.item_clipboard = Some(item.clone());
                        ui.close_menu();
                    }
                    if ui.button("Cut Item").clicked() {
                        state.item_clipboard = Some(item.clone());
                        commands.push(Command::RemoveSlideItem {
                            show_id: show.id,
                            group_id,
                            slide_id: slide.id,
                            item_id: item.id,
                        });
                        ui.close_menu();
                    }
                    if ui
                        .add_enabled(state.item_clipboard.is_some(), egui::Button::new("Paste Item"))
                        .clicked()
                    {
                        if let Some(clip) = &state.item_clipboard {
                            let pasted = clone_item_with_fresh_id(clip, (32.0, 32.0));
                            state.selected_item_id = Some(pasted.id);
                            commands.push(Command::AddSlideItem {
                                show_id: show.id,
                                group_id,
                                slide_id: slide.id,
                                item: pasted,
                            });
                        }
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Delete Item").clicked() {
                        commands.push(Command::RemoveSlideItem {
                            show_id: show.id,
                            group_id,
                            slide_id: slide.id,
                            item_id: item.id,
                        });
                        ui.close_menu();
                    }
                });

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
                        let fill = to_color32(s.fill, opacity);
                        match s.shape {
                            ShapeKind::Rectangle { corner_radius } => {
                                painter.rect_filled(item_rect, corner_radius * sx, fill);
                                if let Some(stroke) = s.stroke {
                                    painter.rect_stroke(
                                        item_rect,
                                        corner_radius * sx,
                                        Stroke::new(
                                            (stroke.width * sx).max(1.0),
                                            to_color32(stroke.color, opacity),
                                        ),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                            }
                            ShapeKind::Ellipse => {
                                painter.circle_filled(
                                    item_rect.center(),
                                    item_rect.width().min(item_rect.height()) * 0.5,
                                    fill,
                                );
                            }
                            ShapeKind::Line => {
                                painter.line_segment(
                                    [item_rect.left_center(), item_rect.right_center()],
                                    Stroke::new((item.bounds.height * sy).max(1.5), fill),
                                );
                            }
                        }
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
                            to_color32(rt.style.color, opacity),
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
                            to_color32(timer.style.color, opacity),
                        );
                    }
                    SlideItemKind::Clock(_) => {
                        let font_px = (32.0 * sy).max(8.0);
                        painter.text(
                            item_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "12:00:00",
                            FontId::monospace(font_px),
                            to_color32(ColorRgba::new(248, 250, 252, 255), opacity),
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
                Stroke::new(if is_selected || is_editing { 2.0 } else { 1.0 }, stroke_color),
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
        ui.small("Right-click slides/items for Copy, Cut, Paste, Delete • Double-click text (or Enter) to edit inline");
    });
}
