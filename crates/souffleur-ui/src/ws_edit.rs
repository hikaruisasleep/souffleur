//! Edit (Visual WYSIWYG Canvas) workspace: slide picker, pointer drag/resize with snaplines,
//! item creation/deletion, and RichText/Shape style inspector.

use egui::{Color32, Pos2, Rect as EguiRect, Sense, Stroke, Vec2};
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
    }

    let current_rs = resolved
        .iter()
        .find(|r| Some(r.slide_id) == state.selected_slide_id)
        .unwrap_or(&resolved[0]);
    let group_id = current_rs.group_id;
    let slide = &current_rs.slide;

    let base_id = ui.id();
    ui.columns(3, |cols| {
        // Left: Slide picker
        cols[0].strong("Slides");
        cols[0].separator();
        egui::ScrollArea::vertical()
            .id_salt("edit_slide_picker")
            .show(&mut cols[0], |ui| {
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
                    }
                }
            });

        // Center: Interactive 16:9 Canvas
        cols[1].horizontal_wrapped(|ui| {
            if ui.button("+ Text").clicked() {
                commands.push(Command::AddSlideItem {
                    show_id: show.id,
                    group_id,
                    slide_id: slide.id,
                    item: SlideItem {
                        id: ItemId::new(),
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

        let canvas_w = cols[1].available_width().clamp(260.0, 560.0);
        let canvas_h = canvas_w * 9.0 / 16.0;
        let (canvas_rect, _) =
            cols[1].allocate_exact_size(Vec2::new(canvas_w, canvas_h), Sense::hover());
        let painter = cols[1].painter_at(canvas_rect);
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
            let resp = cols[1].interact(item_rect, base_id.with(item.id), Sense::click_and_drag());
            if resp.clicked() || resp.drag_started() {
                state.selected_item_id = Some(item.id);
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

            if let SlideItemKind::Shape(s) = &item.kind {
                painter.rect_filled(
                    item_rect,
                    2.0,
                    Color32::from_rgba_unmultiplied(s.fill.r, s.fill.g, s.fill.b, s.fill.a),
                );
            }
            if let SlideItemKind::RichText(rt) = &item.kind {
                let eff = rt.compute_effective_font_size(item.bounds.width, item.bounds.height);
                let font_px = (eff * sy).max(3.0);
                let phys_align = rt.style.alignment.resolve(TextDirection::Ltr);
                paint_wrapped_rich_text(
                    &painter,
                    cols[1].ctx(),
                    item_rect,
                    &rt.text,
                    font_px,
                    Color32::from_rgb(rt.style.color.r, rt.style.color.g, rt.style.color.b),
                    phys_align,
                    None,
                );
            }
            painter.rect_stroke(
                item_rect,
                2.0,
                Stroke::new(
                    if is_selected { 2.0 } else { 1.0 },
                    if is_selected {
                        Color32::YELLOW
                    } else {
                        Color32::LIGHT_BLUE
                    },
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
                let h_resp =
                    cols[1].interact(handle, base_id.with(("resize", item.id)), Sense::drag());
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

        // Right: Style Inspector & Slide Notes
        cols[2].strong("Inspector");
        cols[2].separator();
        if let Some(item) = slide
            .items
            .iter()
            .find(|i| Some(i.id) == state.selected_item_id)
            .or_else(|| slide.items.first())
        {
            let mut edited = item.clone();
            let mut changed = false;
            if let SlideItemKind::RichText(rt) = &mut edited.kind {
                cols[2].label("Text:");
                if cols[2].text_edit_multiline(&mut rt.text).changed() {
                    changed = true;
                }
                if cols[2]
                    .add(egui::Slider::new(&mut rt.style.font_size, 14.0..=160.0).text("Font Size"))
                    .changed()
                {
                    changed = true;
                }
                if cols[2]
                    .checkbox(&mut rt.style.shrink_to_fit, "Shrink to Fit")
                    .changed()
                {
                    changed = true;
                }
                cols[2].horizontal(|ui| {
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
            if cols[2]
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
            if cols[2].button("Delete Selected Item").clicked() {
                commands.push(Command::RemoveSlideItem {
                    show_id: show.id,
                    group_id,
                    slide_id: slide.id,
                    item_id: item.id,
                });
            }
        }
        cols[2].separator();
        let mut notes = slide.notes.clone();
        cols[2].label("Stage Notes:");
        if cols[2].text_edit_multiline(&mut notes).changed() {
            commands.push(Command::UpdateSlideNotes {
                show_id: show.id,
                group_id,
                slide_id: slide.id,
                notes,
            });
        }
    });
}
