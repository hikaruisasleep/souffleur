//! Real-time 16:9 compositor renderer for `egui` previews, slide thumbnails,
//! live Audience/Broadcast windows, and Stage Confidence displays.

use std::collections::BTreeMap;
use std::path::Path;

use egui::text::LayoutJob;
use egui::{
    Align, Align2, Color32, ColorImage, FontId, Pos2, Rect as EguiRect, Stroke, TextureHandle, Vec2,
};
use souffleur_compositor::compositor::ComposedFrame;
use souffleur_control::StageLiveSnapshot;
use souffleur_core::i18n::{PhysicalAlignment, TextDirection};
use souffleur_domain::color::ColorRgba;
use souffleur_domain::item::{ShapeKind, SlideItemKind};
use souffleur_domain::show::Slide;

/// Caches decoded local image textures for `egui` rendering without panicking on corrupt files.
#[derive(Default)]
pub struct TextureCache {
    textures: BTreeMap<String, Option<TextureHandle>>,
}

impl TextureCache {
    pub fn get_or_load(&mut self, ctx: &egui::Context, path: &str) -> Option<&TextureHandle> {
        if !self.textures.contains_key(path) {
            let loaded = load_image_texture(ctx, path);
            self.textures.insert(path.to_string(), loaded);
        }
        self.textures.get(path).and_then(|opt| opt.as_ref())
    }
}

fn load_image_texture(ctx: &egui::Context, path: &str) -> Option<TextureHandle> {
    let p = Path::new(path);
    if !p.is_file() {
        return None;
    }
    let img = image::open(p).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_img = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(path, color_img, egui::TextureOptions::LINEAR))
}

pub(crate) fn to_color32(c: ColorRgba, alpha_scale: f32) -> Color32 {
    let a = ((f32::from(c.a) * alpha_scale.clamp(0.0, 1.0)).round() as i32).clamp(0, 255) as u8;
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, a)
}

/// Lays out wrapped rich text within `item_rect` at proportional `font_px` scale.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_wrapped_rich_text(
    painter: &egui::Painter,
    ctx: &egui::Context,
    item_rect: EguiRect,
    text: &str,
    font_px: f32,
    color: Color32,
    alignment: PhysicalAlignment,
    shadow: Option<(Vec2, Color32)>,
) {
    let halign = match alignment {
        PhysicalAlignment::Left => Align::LEFT,
        PhysicalAlignment::Center => Align::Center,
        PhysicalAlignment::Right => Align::RIGHT,
    };
    let max_width = (item_rect.width() - 4.0).max(8.0);
    let mut job = LayoutJob::simple(
        text.to_string(),
        FontId::proportional(font_px.max(3.0)),
        color,
        max_width,
    );
    job.halign = halign;
    let galley = ctx.fonts(|f| f.layout_job(job));
    let anchor_x = match alignment {
        PhysicalAlignment::Left => item_rect.left() + 2.0,
        PhysicalAlignment::Center => item_rect.center().x,
        PhysicalAlignment::Right => item_rect.right() - 2.0,
    };
    let pos = Pos2::new(anchor_x, item_rect.center().y - galley.size().y * 0.5);
    if let Some((offset, shadow_color)) = shadow {
        let mut shadow_job = LayoutJob::simple(
            text.to_string(),
            FontId::proportional(font_px.max(3.0)),
            shadow_color,
            max_width,
        );
        shadow_job.halign = halign;
        let shadow_galley = ctx.fonts(|f| f.layout_job(shadow_job));
        painter.galley(pos + offset, shadow_galley, shadow_color);
    }
    painter.galley(pos, galley, color);
}

#[allow(clippy::too_many_arguments)]
fn draw_slide_items(
    painter: &egui::Painter,
    ctx: &egui::Context,
    rect: EguiRect,
    slide: &Slide,
    alpha: f32,
    offset_x_norm: f32,
    scale_factor: f32,
    textures: &mut TextureCache,
    timer_remaining_secs: Option<u64>,
    wall_clock: &str,
) {
    if alpha <= 0.01 {
        return;
    }
    let sx = rect.width() / 1920.0;
    let sy = rect.height() / 1080.0;
    let mut items = slide.items.clone();
    items.sort_by_key(|i| i.z_index);

    for item in items {
        let item_alpha = (alpha * item.opacity).clamp(0.0, 1.0);
        let cx = item.bounds.x + item.bounds.width * 0.5 + offset_x_norm * 1920.0;
        let cy = item.bounds.y + item.bounds.height * 0.5;
        let w = item.bounds.width * scale_factor;
        let h = item.bounds.height * scale_factor;
        let item_rect = EguiRect::from_center_size(
            Pos2::new(rect.left() + cx * sx, rect.top() + cy * sy),
            Vec2::new((w * sx).max(1.0), (h * sy).max(1.0)),
        );

        match &item.kind {
            SlideItemKind::Shape(shape) => {
                let fill = to_color32(shape.fill, item_alpha);
                match shape.shape {
                    ShapeKind::Rectangle { corner_radius } => {
                        painter.rect_filled(item_rect, corner_radius * sx, fill);
                        if let Some(stroke) = shape.stroke {
                            painter.rect_stroke(
                                item_rect,
                                corner_radius * sx,
                                Stroke::new(
                                    (stroke.width * sx).max(1.0),
                                    to_color32(stroke.color, item_alpha),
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
            SlideItemKind::Media(media) => {
                if let Some(tex) = textures.get_or_load(ctx, &media.source_path) {
                    painter.image(
                        tex.id(),
                        item_rect,
                        EguiRect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::from_white_alpha((item_alpha * 255.0) as u8),
                    );
                } else {
                    painter.rect_filled(
                        item_rect,
                        2.0,
                        Color32::from_rgba_unmultiplied(30, 41, 59, (item_alpha * 220.0) as u8),
                    );
                }
            }
            SlideItemKind::RichText(rt) => {
                let eff = rt.compute_effective_font_size(item.bounds.width, item.bounds.height);
                let font_px = (eff * sy * scale_factor).max(3.0);
                let phys_align = rt.style.alignment.resolve(TextDirection::Ltr);
                let shadow = rt.style.shadow.map(|s| {
                    (
                        Vec2::new(s.offset_x * sx, s.offset_y * sy),
                        to_color32(s.color, item_alpha),
                    )
                });
                paint_wrapped_rich_text(
                    painter,
                    ctx,
                    item_rect,
                    &rt.text,
                    font_px,
                    to_color32(rt.style.color, item_alpha),
                    phys_align,
                    shadow,
                );
            }
            SlideItemKind::Timer(timer) => {
                let secs = timer_remaining_secs.unwrap_or(match timer.mode {
                    souffleur_domain::item::TimerMode::Countdown { duration_secs } => duration_secs,
                    souffleur_domain::item::TimerMode::CountUp => 0,
                });
                let label = format!("{:02}:{:02}", secs / 60, secs % 60);
                let font_px = (timer.style.font_size * sy * scale_factor).max(3.0);
                painter.text(
                    item_rect.center(),
                    Align2::CENTER_CENTER,
                    label,
                    FontId::monospace(font_px),
                    to_color32(timer.style.color, item_alpha),
                );
            }
            SlideItemKind::Clock(_) => {
                let font_px = (32.0 * sy * scale_factor).max(8.0);
                painter.text(
                    item_rect.center(),
                    Align2::CENTER_CENTER,
                    wall_clock,
                    FontId::monospace(font_px),
                    Color32::from_rgba_unmultiplied(248, 250, 252, (item_alpha * 255.0) as u8),
                );
            }
        }
    }
}

/// Renders a live [`ComposedFrame`] into `rect` (3 layers + transitions + alpha checkerboard + ID badge).
#[allow(clippy::too_many_arguments)]
pub fn render_composed_frame(
    ui: &mut egui::Ui,
    rect: EguiRect,
    frame: &ComposedFrame,
    textures: &mut TextureCache,
    show_alpha_checkerboard: bool,
    timer_remaining_secs: Option<u64>,
    wall_clock: &str,
) {
    let painter = ui.painter_at(rect);

    if frame.transparent_alpha && show_alpha_checkerboard {
        let cell = 12.0;
        let cols = (rect.width() / cell).ceil() as i32;
        let rows = (rect.height() / cell).ceil() as i32;
        for r in 0..rows {
            for c in 0..cols {
                let light = (r + c) % 2 == 0;
                let color = if light {
                    Color32::from_rgb(44, 48, 58)
                } else {
                    Color32::from_rgb(30, 34, 42)
                };
                let tile = EguiRect::from_min_size(
                    Pos2::new(rect.left() + c as f32 * cell, rect.top() + r as f32 * cell),
                    Vec2::splat(cell),
                )
                .intersect(rect);
                painter.rect_filled(tile, 0.0, color);
            }
        }
    } else if !frame.transparent_alpha {
        painter.rect_filled(rect, 2.0, Color32::BLACK);
    }

    // Layer 1: Background
    if let Some(bg) = &frame.background {
        if let Some(prev) = &bg.previous {
            draw_background(
                &painter,
                ui.ctx(),
                rect,
                prev,
                bg.transform.outgoing_alpha,
                textures,
            );
        }
        if let Some(curr) = &bg.current {
            draw_background(
                &painter,
                ui.ctx(),
                rect,
                curr,
                bg.transform.incoming_alpha,
                textures,
            );
        }
    }

    // Layer 2: Slide (outgoing + incoming with transition transform)
    if let Some(slide_layer) = &frame.slide {
        if let Some(prev) = &slide_layer.previous {
            draw_slide_items(
                &painter,
                ui.ctx(),
                rect,
                prev,
                slide_layer.transform.outgoing_alpha,
                slide_layer.transform.outgoing_offset_x,
                1.0,
                textures,
                timer_remaining_secs,
                wall_clock,
            );
        }
        if let Some(curr) = &slide_layer.current {
            draw_slide_items(
                &painter,
                ui.ctx(),
                rect,
                curr,
                slide_layer.transform.incoming_alpha,
                slide_layer.transform.incoming_offset_x,
                slide_layer.transform.incoming_scale,
                textures,
                timer_remaining_secs,
                wall_clock,
            );
        }
    }

    // Layer 3: Overlays
    for overlay in &frame.overlays {
        let synthetic = Slide {
            id: souffleur_core::ids::SlideId::new(),
            notes: String::new(),
            hotkey: None,
            items: overlay.items.clone(),
        };
        draw_slide_items(
            &painter,
            ui.ctx(),
            rect,
            &synthetic,
            1.0,
            0.0,
            1.0,
            textures,
            timer_remaining_secs,
            wall_clock,
        );
    }

    // Monitor Identification Badge
    if let Some(label) = &frame.identify_label {
        let badge_rect = EguiRect::from_min_size(
            rect.min + Vec2::new(12.0, 12.0),
            Vec2::new((rect.width() * 0.45).max(160.0), 34.0),
        );
        painter.rect_filled(badge_rect, 6.0, Color32::from_rgb(37, 99, 235));
        painter.text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(14.0),
            Color32::WHITE,
        );
    }
}

fn draw_background(
    painter: &egui::Painter,
    ctx: &egui::Context,
    rect: EguiRect,
    bg: &souffleur_compositor::compositor::BackgroundContent,
    alpha: f32,
    textures: &mut TextureCache,
) {
    if alpha <= 0.01 {
        return;
    }
    if let Some(tex) = textures.get_or_load(ctx, &bg.source_path) {
        painter.image(
            tex.id(),
            rect,
            EguiRect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::from_white_alpha((alpha.clamp(0.0, 1.0) * 255.0) as u8),
        );
    } else {
        painter.rect_filled(rect, 0.0, to_color32(bg.fill_color, alpha));
    }
}

/// Renders a clipped miniature slide card using the exact same proportional scale and item
/// layout as the live output compositor.
#[allow(clippy::too_many_arguments)]
pub fn render_slide_thumbnail(
    ui: &mut egui::Ui,
    rect: EguiRect,
    slide: &Slide,
    accent: ColorRgba,
    is_live: bool,
    textures: &mut TextureCache,
    timer_remaining_secs: Option<u64>,
    wall_clock: &str,
) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, Color32::from_rgb(15, 23, 42));
    draw_slide_items(
        &painter,
        ui.ctx(),
        rect,
        slide,
        1.0,
        0.0,
        1.0,
        textures,
        timer_remaining_secs,
        wall_clock,
    );
    let border_color = if is_live {
        Color32::from_rgb(250, 204, 21)
    } else {
        Color32::from_rgba_unmultiplied(accent.r, accent.g, accent.b, 200)
    };
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(if is_live { 2.5 } else { 1.2 }, border_color),
        egui::StrokeKind::Inside,
    );
}

/// Renders a ProPresenter-style slide card with recessed checkerboard well, top-left
/// shortcut pill, and color-coded group footer bar.
#[allow(clippy::too_many_arguments)]
pub fn render_slide_card(
    ui: &mut egui::Ui,
    rect: EguiRect,
    slide: &Slide,
    slide_number: usize,
    group_label: Option<&str>,
    shortcut_key: Option<&str>,
    accent: ColorRgba,
    is_live: bool,
    is_selected: bool,
    textures: &mut TextureCache,
    timer_remaining_secs: Option<u64>,
    wall_clock: &str,
) {
    let painter = ui.painter_at(rect);
    let footer_h = 20.0_f32;
    let thumb_rect = EguiRect::from_min_max(
        rect.min,
        Pos2::new(
            rect.right(),
            (rect.bottom() - footer_h).max(rect.top() + 8.0),
        ),
    );
    let footer_rect = EguiRect::from_min_max(Pos2::new(rect.left(), thumb_rect.bottom()), rect.max);

    // Subtle dark checkerboard well behind slide preview.
    let cell = 10.0;
    let cols = (thumb_rect.width() / cell).ceil() as i32;
    let rows = (thumb_rect.height() / cell).ceil() as i32;
    for r in 0..rows {
        for c in 0..cols {
            let color = if (r + c) % 2 == 0 {
                Color32::from_rgb(16, 17, 21)
            } else {
                Color32::from_rgb(23, 25, 31)
            };
            let tile = EguiRect::from_min_size(
                Pos2::new(
                    thumb_rect.left() + c as f32 * cell,
                    thumb_rect.top() + r as f32 * cell,
                ),
                Vec2::splat(cell),
            )
            .intersect(thumb_rect);
            painter.rect_filled(tile, 0.0, color);
        }
    }

    draw_slide_items(
        &painter.with_clip_rect(thumb_rect),
        ui.ctx(),
        thumb_rect,
        slide,
        1.0,
        0.0,
        1.0,
        textures,
        timer_remaining_secs,
        wall_clock,
    );

    if is_selected {
        painter.rect_filled(
            thumb_rect,
            0.0,
            Color32::from_rgba_unmultiplied(59, 130, 246, 38),
        );
    }

    if let Some(sc) = shortcut_key {
        let badge_rect =
            EguiRect::from_min_size(thumb_rect.min + Vec2::new(4.0, 4.0), Vec2::new(18.0, 16.0));
        painter.rect_filled(badge_rect, 3.0, Color32::from_rgb(245, 158, 11));
        painter.text(
            badge_rect.center(),
            Align2::CENTER_CENTER,
            sc,
            FontId::proportional(10.5),
            Color32::from_rgb(15, 23, 42),
        );
    }

    if is_live {
        let live_rect = EguiRect::from_min_size(
            Pos2::new(thumb_rect.right() - 36.0, thumb_rect.top() + 4.0),
            Vec2::new(32.0, 15.0),
        );
        painter.rect_filled(live_rect, 3.0, Color32::from_rgb(245, 158, 11));
        painter.text(
            live_rect.center(),
            Align2::CENTER_CENTER,
            "LIVE",
            FontId::proportional(9.5),
            Color32::from_rgb(15, 23, 42),
        );
    }

    let footer_bg = Color32::from_rgb(accent.r, accent.g, accent.b);
    painter.rect_filled(footer_rect, 0.0, footer_bg);
    let luma =
        0.299 * f32::from(accent.r) + 0.587 * f32::from(accent.g) + 0.114 * f32::from(accent.b);
    let footer_fg = if luma > 155.0 {
        Color32::from_rgb(15, 23, 42)
    } else {
        Color32::WHITE
    };
    let footer_text = match group_label {
        Some(name) => format!("{slide_number}  {name}"),
        None => format!("{slide_number}"),
    };
    painter.with_clip_rect(footer_rect).text(
        Pos2::new(footer_rect.left() + 6.0, footer_rect.center().y),
        Align2::LEFT_CENTER,
        footer_text,
        FontId::proportional(11.5),
        footer_fg,
    );

    if is_live && is_selected {
        painter.rect_stroke(
            rect,
            3.0,
            Stroke::new(2.5, Color32::from_rgb(245, 158, 11)),
            egui::StrokeKind::Inside,
        );
        painter.rect_stroke(
            rect.shrink(3.0),
            2.0,
            Stroke::new(2.0, Color32::from_rgb(96, 165, 250)),
            egui::StrokeKind::Inside,
        );
    } else {
        let (border_w, border_color) = if is_live {
            (2.5, Color32::from_rgb(245, 158, 11))
        } else if is_selected {
            (2.5, Color32::from_rgb(59, 130, 246))
        } else {
            (1.0, Color32::from_rgb(68, 72, 84))
        };
        painter.rect_stroke(
            rect,
            3.0,
            Stroke::new(border_w, border_color),
            egui::StrokeKind::Inside,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_fitted_stage_text(
    painter: &egui::Painter,
    ctx: &egui::Context,
    box_rect: EguiRect,
    text: &str,
    max_font_px: f32,
    min_font_px: f32,
    color: Color32,
    halign: Align,
) {
    if box_rect.width() <= 8.0 || box_rect.height() <= 8.0 {
        return;
    }
    let clipped = painter.with_clip_rect(box_rect);
    let max_width = (box_rect.width() - 12.0).max(16.0);
    let max_height = (box_rect.height() - 8.0).max(10.0);

    let mut font_px = max_font_px.max(min_font_px);
    let mut best_galley = {
        let mut job = LayoutJob::simple(
            text.to_string(),
            FontId::proportional(font_px),
            color,
            max_width,
        );
        job.halign = halign;
        ctx.fonts(|f| f.layout_job(job))
    };

    while font_px > min_font_px && best_galley.size().y > max_height {
        font_px = (font_px * 0.85).max(min_font_px);
        let mut job = LayoutJob::simple(
            text.to_string(),
            FontId::proportional(font_px),
            color,
            max_width,
        );
        job.halign = halign;
        best_galley = ctx.fonts(|f| f.layout_job(job));
    }

    let anchor_x = match halign {
        Align::LEFT => box_rect.left() + 6.0,
        Align::Center => box_rect.center().x,
        Align::RIGHT => box_rect.right() - 6.0,
    };
    let y = (box_rect.center().y - best_galley.size().y * 0.5).max(box_rect.top() + 4.0);
    clipped.galley(Pos2::new(anchor_x, y), best_galley, color);
}

/// Renders the Stage Confidence display (current slide, next slide, notes, countdown timer, clock, cue).
pub fn render_stage_confidence_view(
    ui: &mut egui::Ui,
    rect: EguiRect,
    stage: &StageLiveSnapshot,
    wall_clock: &str,
    flash_on: bool,
) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 4.0, Color32::from_rgb(8, 12, 20));

    let pad = (rect.width() * 0.02).max(8.0);
    let inner = rect.shrink(pad);
    let top_h = inner.height() * 0.62;
    let left_w = inner.width() * 0.58;

    let current_rect = EguiRect::from_min_size(inner.min, Vec2::new(left_w - pad * 0.5, top_h));
    let next_rect = EguiRect::from_min_size(
        Pos2::new(inner.left() + left_w + pad * 0.5, inner.top()),
        Vec2::new(inner.width() - left_w - pad * 0.5, top_h * 0.56),
    );
    let notes_rect = EguiRect::from_min_size(
        Pos2::new(next_rect.left(), next_rect.bottom() + pad * 0.5),
        Vec2::new(next_rect.width(), top_h - next_rect.height() - pad * 0.5),
    );
    let bottom_y = inner.top() + top_h + pad * 0.6;
    let bottom_h = (inner.bottom() - bottom_y).max(32.0);
    let timer_rect = EguiRect::from_min_size(
        Pos2::new(inner.left(), bottom_y),
        Vec2::new(inner.width() * 0.28, bottom_h),
    );
    let clock_rect = EguiRect::from_min_size(
        Pos2::new(timer_rect.right() + pad * 0.5, bottom_y),
        Vec2::new(inner.width() * 0.24, bottom_h),
    );
    let msg_rect = EguiRect::from_min_max(
        Pos2::new(clock_rect.right() + pad * 0.5, bottom_y),
        inner.max,
    );

    let panel_bg = Color32::from_rgb(17, 24, 39);
    for (r, border) in [
        (current_rect, Color32::from_rgb(59, 130, 246)),
        (next_rect, Color32::from_rgb(71, 85, 105)),
        (notes_rect, Color32::from_rgb(71, 85, 105)),
        (timer_rect, Color32::from_rgb(245, 158, 11)),
        (clock_rect, Color32::from_rgb(71, 85, 105)),
    ] {
        painter.rect_filled(r, 4.0, panel_bg);
        painter.rect_stroke(r, 4.0, Stroke::new(1.2, border), egui::StrokeKind::Inside);
    }

    let cur_hdr_h = (rect.height() * 0.045).clamp(16.0, 28.0);
    let cur_label = if stage.current_group_name.is_empty() {
        "CURRENT SLIDE".to_string()
    } else {
        format!("CURRENT • {}", stage.current_group_name)
    };
    let cur_hdr_rect =
        EguiRect::from_min_size(current_rect.min, Vec2::new(current_rect.width(), cur_hdr_h));
    painter.with_clip_rect(cur_hdr_rect).text(
        current_rect.min + Vec2::new(8.0, 4.0),
        Align2::LEFT_TOP,
        cur_label,
        FontId::proportional((rect.height() * 0.032).max(10.0)),
        Color32::from_rgb(96, 165, 250),
    );
    let cur_body = EguiRect::from_min_max(
        Pos2::new(current_rect.left() + 4.0, current_rect.top() + cur_hdr_h),
        Pos2::new(current_rect.right() - 4.0, current_rect.bottom() - 4.0),
    );
    paint_fitted_stage_text(
        &painter,
        ui.ctx(),
        cur_body,
        if stage.current_slide_text.is_empty() {
            "(Blank)"
        } else {
            &stage.current_slide_text
        },
        (rect.height() * 0.065).max(13.0),
        10.0,
        Color32::WHITE,
        Align::Center,
    );

    let nxt_hdr_h = (rect.height() * 0.04).clamp(14.0, 24.0);
    let nxt_label = if stage.next_group_name.is_empty() {
        "NEXT (+1)".to_string()
    } else {
        format!("NEXT (+1) • {}", stage.next_group_name)
    };
    let nxt_hdr_rect =
        EguiRect::from_min_size(next_rect.min, Vec2::new(next_rect.width(), nxt_hdr_h));
    painter.with_clip_rect(nxt_hdr_rect).text(
        next_rect.min + Vec2::new(8.0, 4.0),
        Align2::LEFT_TOP,
        nxt_label,
        FontId::proportional((rect.height() * 0.028).max(9.0)),
        Color32::from_rgb(148, 163, 184),
    );
    let nxt_body = EguiRect::from_min_max(
        Pos2::new(next_rect.left() + 4.0, next_rect.top() + nxt_hdr_h),
        Pos2::new(next_rect.right() - 4.0, next_rect.bottom() - 4.0),
    );
    paint_fitted_stage_text(
        &painter,
        ui.ctx(),
        nxt_body,
        if stage.next_slide_text.is_empty() {
            "(End of Show)"
        } else {
            &stage.next_slide_text
        },
        (rect.height() * 0.042).max(11.0),
        9.0,
        Color32::from_rgb(203, 213, 225),
        Align::Center,
    );

    let notes_hdr_h = (rect.height() * 0.036).clamp(14.0, 22.0);
    let notes_hdr_rect =
        EguiRect::from_min_size(notes_rect.min, Vec2::new(notes_rect.width(), notes_hdr_h));
    painter.with_clip_rect(notes_hdr_rect).text(
        notes_rect.min + Vec2::new(8.0, 4.0),
        Align2::LEFT_TOP,
        "NOTES",
        FontId::proportional((rect.height() * 0.026).max(9.0)),
        Color32::from_rgb(148, 163, 184),
    );
    let notes_body = EguiRect::from_min_max(
        Pos2::new(notes_rect.left() + 4.0, notes_rect.top() + notes_hdr_h),
        Pos2::new(notes_rect.right() - 4.0, notes_rect.bottom() - 4.0),
    );
    paint_fitted_stage_text(
        &painter,
        ui.ctx(),
        notes_body,
        if stage.slide_notes.is_empty() {
            "—"
        } else {
            &stage.slide_notes
        },
        (rect.height() * 0.034).max(10.0),
        9.0,
        Color32::from_rgb(226, 232, 240),
        Align::Center,
    );

    let timer_str = match stage.timer_remaining_secs {
        Some(s) => format!("{:02}:{:02}", s / 60, s % 60),
        None => "--:--".to_string(),
    };
    let timer_px = (rect.height() * 0.065)
        .min(timer_rect.height() * 0.55)
        .max(12.0);
    painter.with_clip_rect(timer_rect).text(
        timer_rect.center(),
        Align2::CENTER_CENTER,
        timer_str,
        FontId::monospace(timer_px),
        Color32::from_rgb(251, 191, 36),
    );

    let clock_px = (rect.height() * 0.055)
        .min(clock_rect.height() * 0.5)
        .max(11.0);
    painter.with_clip_rect(clock_rect).text(
        clock_rect.center(),
        Align2::CENTER_CENTER,
        wall_clock,
        FontId::monospace(clock_px),
        Color32::WHITE,
    );

    let msg_active = stage.stage_message.as_ref();
    let msg_bg = match msg_active {
        Some(m) if m.flash && flash_on => Color32::from_rgb(220, 38, 38),
        Some(_) => Color32::from_rgb(180, 83, 9),
        None => panel_bg,
    };
    painter.rect_filled(msg_rect, 4.0, msg_bg);
    painter.rect_stroke(
        msg_rect,
        4.0,
        Stroke::new(1.2, Color32::from_rgb(239, 68, 68)),
        egui::StrokeKind::Inside,
    );
    paint_fitted_stage_text(
        &painter,
        ui.ctx(),
        msg_rect.shrink(4.0),
        msg_active
            .map(|m| m.text.as_str())
            .unwrap_or("No stage alert"),
        (rect.height() * 0.045).max(11.0),
        9.0,
        Color32::WHITE,
        Align::Center,
    );
}
