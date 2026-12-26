//! Per-output styling overrides (enabled layers, resolution, crop, max lines, template, metadata).

use serde::{Deserialize, Serialize};
use souffleur_core::ids::{ItemId, OutputStyleId};
use souffleur_domain::color::{CropInsets, Rect};
use souffleur_domain::item::{MediaFitMode, RichTextItem, RichTextStyle, SlideItem, SlideItemKind};
use souffleur_domain::show::Slide;
use souffleur_domain::template::{apply_template_to_slide, Template};

/// Controls when show metadata (title, CCLI, copyright) renders on an output.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetadataDisplayRule {
    Never,
    #[default]
    FirstSlideOnly,
    LastSlideOnly,
    FirstAndLast,
    AllSlides,
}

impl MetadataDisplayRule {
    /// Returns `true` if metadata should be rendered for `slide_index` out of `total_slides`.
    pub const fn should_display(self, slide_index: usize, total_slides: usize) -> bool {
        if total_slides == 0 {
            return false;
        }
        match self {
            Self::Never => false,
            Self::FirstSlideOnly => slide_index == 0,
            Self::LastSlideOnly => slide_index + 1 == total_slides,
            Self::FirstAndLast => slide_index == 0 || slide_index + 1 == total_slides,
            Self::AllSlides => true,
        }
    }
}

/// Per-output visual style override.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutputStyle {
    pub id: OutputStyleId,
    pub name: String,
    pub enable_background: bool,
    pub enable_slide: bool,
    pub enable_overlays: bool,
    pub width: u32,
    pub height: u32,
    pub crop: CropInsets,
    pub background_fit: MediaFitMode,
    pub max_visible_lines: Option<usize>,
    pub template_override: Option<Template>,
    pub metadata_rule: MetadataDisplayRule,
    pub transparent_alpha: bool,
}

impl OutputStyle {
    /// Standard 1080p full-screen audience projector style.
    pub fn fullscreen_projector(name: impl Into<String>) -> Self {
        Self {
            id: OutputStyleId::new(),
            name: name.into(),
            enable_background: true,
            enable_slide: true,
            enable_overlays: true,
            width: 1920,
            height: 1080,
            crop: CropInsets::default(),
            background_fit: MediaFitMode::Cover,
            max_visible_lines: None,
            template_override: None,
            metadata_rule: MetadataDisplayRule::FirstSlideOnly,
            transparent_alpha: false,
        }
    }

    /// Standard 1080p broadcast lower-third style with transparent alpha channel.
    pub fn broadcast_lower_third(name: impl Into<String>) -> Self {
        Self {
            id: OutputStyleId::new(),
            name: name.into(),
            enable_background: false,
            enable_slide: true,
            enable_overlays: true,
            width: 1920,
            height: 1080,
            crop: CropInsets::default(),
            background_fit: MediaFitMode::Contain,
            max_visible_lines: Some(2),
            template_override: None,
            metadata_rule: MetadataDisplayRule::FirstSlideOnly,
            transparent_alpha: true,
        }
    }
}

/// Applies `style` to a resolved `slide` without mutating the source domain slide.
pub fn apply_output_style(
    slide: &Slide,
    style: &OutputStyle,
    slide_index: usize,
    total_slides: usize,
    metadata_line: &str,
) -> Slide {
    let mut styled = slide.clone();

    if let Some(template) = &style.template_override {
        apply_template_to_slide(&mut styled, template);
    }

    if let Some(max_lines) = style.max_visible_lines {
        for item in &mut styled.items {
            if let SlideItemKind::RichText(rt) = &mut item.kind {
                let truncated: Vec<&str> = rt.text.lines().take(max_lines).collect();
                rt.text = truncated.join("\n");
            }
        }
    }

    if !metadata_line.trim().is_empty()
        && style
            .metadata_rule
            .should_display(slide_index, total_slides)
    {
        styled.items.push(SlideItem {
            id: ItemId::new(),
            bounds: Rect::new(
                48.0,
                (style.height as f32 - 64.0).max(0.0),
                (style.width as f32 - 96.0).max(0.0),
                44.0,
            ),
            z_index: 100,
            opacity: 0.9,
            template_decorative: true,
            kind: SlideItemKind::RichText(RichTextItem {
                text: metadata_line.to_string(),
                style: RichTextStyle {
                    font_size: 20.0,
                    shrink_to_fit: false,
                    ..RichTextStyle::default()
                },
            }),
        });
    }

    styled
}
