//! Reusable slide templates that update styling while preserving text content.

use serde::{Deserialize, Serialize};
use souffleur_core::ids::{ItemId, TemplateId};

use crate::color::Rect;
use crate::item::{RichTextStyle, SlideItem, SlideItemKind};
use crate::show::{Show, Slide};

/// Reusable slide template with text styling and tagged decorative items.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Template {
    pub id: TemplateId,
    pub name: String,
    pub text_style: RichTextStyle,
    pub text_bounds: Option<Rect>,
    pub decorative_items: Vec<SlideItem>,
}

/// Applies `template` to a single `slide`, preserving all [`RichTextItem`](crate::item::RichTextItem)
/// text content and replacing previously tagged `template_decorative` items cleanly.
pub fn apply_template_to_slide(slide: &mut Slide, template: &Template) {
    slide.items.retain(|item| !item.template_decorative);

    for item in &mut slide.items {
        if let SlideItemKind::RichText(rt) = &mut item.kind {
            rt.style = template.text_style.clone();
            if let Some(bounds) = template.text_bounds {
                item.bounds = bounds;
            }
        }
    }

    for deco in &template.decorative_items {
        let mut cloned = deco.clone();
        cloned.id = ItemId::new();
        cloned.template_decorative = true;
        slide.items.push(cloned);
    }
}

/// Applies `template` to every parent and child slide across all groups in `show`.
pub fn apply_template_to_show(show: &mut Show, template: &Template) {
    for group in show.groups.values_mut() {
        apply_template_to_slide(&mut group.parent_slide, template);
        for child in &mut group.child_slides {
            apply_template_to_slide(child, template);
        }
    }
}
