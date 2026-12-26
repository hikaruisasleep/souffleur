//! Core MVP slide items: Rich Text (with shrink-to-fit), Image/Video, Basic Shapes,
//! Timers, and Digital Clocks.

use serde::{Deserialize, Serialize};
use souffleur_core::i18n::LogicalAlignment;
use souffleur_core::ids::{ItemId, TimerId};

use crate::color::{ColorRgba, CropInsets, Rect};

/// Text outline style.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextOutline {
    pub color: ColorRgba,
    pub width: f32,
}

/// Text drop-shadow style.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextShadow {
    pub color: ColorRgba,
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
}

/// Typography and layout settings for [`RichTextItem`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextStyle {
    pub font_family: String,
    pub font_size: f32,
    pub font_weight: u16,
    pub color: ColorRgba,
    pub outline: Option<TextOutline>,
    pub shadow: Option<TextShadow>,
    pub alignment: LogicalAlignment,
    pub line_spacing: f32,
    pub shrink_to_fit: bool,
    pub min_font_size: f32,
}

impl Default for RichTextStyle {
    fn default() -> Self {
        Self {
            font_family: "Sans".to_string(),
            font_size: 72.0,
            font_weight: 600,
            color: ColorRgba::WHITE,
            outline: None,
            shadow: None,
            alignment: LogicalAlignment::Center,
            line_spacing: 1.2,
            shrink_to_fit: true,
            min_font_size: 18.0,
        }
    }
}

/// Multi-line styled text item with deterministic shrink-to-fit auto-sizing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextItem {
    pub text: String,
    pub style: RichTextStyle,
}

impl RichTextItem {
    /// Computes an effective font size that fits within `(box_width, box_height)` when
    /// `style.shrink_to_fit` is enabled, clamping down to `style.min_font_size`.
    pub fn compute_effective_font_size(&self, box_width: f32, box_height: f32) -> f32 {
        let base = self.style.font_size.max(1.0);
        if !self.style.shrink_to_fit
            || self.text.is_empty()
            || box_width <= 0.0
            || box_height <= 0.0
        {
            return base;
        }
        let min_size = self.style.min_font_size.max(1.0).min(base);
        let line_spacing = self.style.line_spacing.max(0.8);

        let mut size = base;
        while size > min_size {
            let avg_char_width = (size * 0.55).max(1.0);
            let chars_per_line = (box_width / avg_char_width).floor().max(1.0) as usize;
            let mut total_lines = 0usize;
            for raw_line in self.text.split('\n') {
                let len = raw_line.chars().count();
                let wrapped = len.max(1).div_ceil(chars_per_line);
                total_lines = total_lines.saturating_add(wrapped);
            }
            let total_height = total_lines as f32 * size * line_spacing;
            if total_height <= box_height {
                return size;
            }
            size = (size - 2.0).max(min_size);
        }
        min_size
    }
}

/// Media scaling fit mode.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaFitMode {
    #[default]
    Contain,
    Cover,
    Fill,
}

/// Image or video slide item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MediaItem {
    pub source_path: String,
    pub is_video: bool,
    pub fit_mode: MediaFitMode,
    pub crop: CropInsets,
    pub loop_playback: bool,
    pub muted: bool,
    pub volume: f32,
}

/// Shape border stroke.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShapeStroke {
    pub color: ColorRgba,
    pub width: f32,
}

/// Basic vector shape variants.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "snake_case")]
pub enum ShapeKind {
    Rectangle { corner_radius: f32 },
    Ellipse,
    Line,
}

/// Basic shape slide item (rectangles, ellipses, and lines).
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShapeItem {
    pub shape: ShapeKind,
    pub fill: ColorRgba,
    pub stroke: Option<ShapeStroke>,
}

/// Timer counting mode.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum TimerMode {
    Countdown { duration_secs: u64 },
    CountUp,
}

/// Countdown or count-up timer item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimerItem {
    pub timer_id: TimerId,
    pub mode: TimerMode,
    pub format: String,
    pub style: RichTextStyle,
}

/// Digital wall-clock item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DigitalClockItem {
    pub format_24h: bool,
    pub show_seconds: bool,
    pub style: RichTextStyle,
}

/// Discriminated union of all MVP slide item types.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data", rename_all = "snake_case")]
pub enum SlideItemKind {
    RichText(RichTextItem),
    Media(MediaItem),
    Shape(ShapeItem),
    Timer(TimerItem),
    Clock(DigitalClockItem),
}

/// Positioned, layered item placed on a slide, template, or overlay canvas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SlideItem {
    pub id: ItemId,
    pub bounds: Rect,
    pub z_index: i32,
    pub opacity: f32,
    /// Tagged `true` for decorative items inserted by a template so re-applying replaces them cleanly.
    #[serde(default)]
    pub template_decorative: bool,
    pub kind: SlideItemKind,
}
