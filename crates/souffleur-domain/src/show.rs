//! Shows, metadata, parent/child slide groups, layouts (arrangements), and attachments.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use souffleur_core::ids::{GroupId, ItemId, LayoutId, OverlayId, ShowId, SlideId};

use crate::color::{ColorRgba, Rect};
use crate::item::{RichTextItem, RichTextStyle, SlideItem, SlideItemKind};

/// Global reusable group preset (name, color, keyboard shortcut).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlobalGroupDefinition {
    pub id: GroupId,
    pub name: String,
    pub color: ColorRgba,
    pub shortcut: Option<char>,
}

/// Returns the starter set of global slide group definitions.
pub fn default_global_groups() -> Vec<GlobalGroupDefinition> {
    vec![
        GlobalGroupDefinition {
            id: GroupId::new(),
            name: "Verse".to_string(),
            color: ColorRgba::new(59, 130, 246, 255),
            shortcut: Some('V'),
        },
        GlobalGroupDefinition {
            id: GroupId::new(),
            name: "Chorus".to_string(),
            color: ColorRgba::new(239, 68, 68, 255),
            shortcut: Some('C'),
        },
        GlobalGroupDefinition {
            id: GroupId::new(),
            name: "Bridge".to_string(),
            color: ColorRgba::new(168, 85, 247, 255),
            shortcut: Some('B'),
        },
        GlobalGroupDefinition {
            id: GroupId::new(),
            name: "Pre-Chorus".to_string(),
            color: ColorRgba::new(245, 158, 11, 255),
            shortcut: Some('P'),
        },
        GlobalGroupDefinition {
            id: GroupId::new(),
            name: "Intro".to_string(),
            color: ColorRgba::new(16, 185, 129, 255),
            shortcut: Some('I'),
        },
        GlobalGroupDefinition {
            id: GroupId::new(),
            name: "Outro".to_string(),
            color: ColorRgba::new(107, 114, 128, 255),
            shortcut: Some('O'),
        },
        GlobalGroupDefinition {
            id: GroupId::new(),
            name: "Tag".to_string(),
            color: ColorRgba::new(236, 72, 153, 255),
            shortcut: Some('T'),
        },
    ]
}

/// Core metadata for a Show.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowMetadata {
    pub title: String,
    pub artist_author: String,
    pub copyright: String,
    pub ccli: String,
    pub musical_key: String,
    pub created_at_unix: u64,
    pub modified_at_unix: u64,
}

/// A single slide containing notes and an ordered stack of [`SlideItem`]s.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slide {
    pub id: SlideId,
    pub notes: String,
    pub items: Vec<SlideItem>,
}

impl Slide {
    /// Creates a slide containing a single centered [`RichTextItem`].
    pub fn with_text(text: impl Into<String>) -> Self {
        Self {
            id: SlideId::new(),
            notes: String::new(),
            items: vec![SlideItem {
                id: ItemId::new(),
                bounds: Rect::new(120.0, 140.0, 1680.0, 800.0),
                z_index: 0,
                opacity: 1.0,
                template_decorative: false,
                kind: SlideItemKind::RichText(RichTextItem {
                    text: text.into(),
                    style: RichTextStyle::default(),
                }),
            }],
        }
    }
}

/// Parent/child slide group within a Show.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SlideGroup {
    pub id: GroupId,
    pub name: String,
    pub color: ColorRgba,
    pub shortcut: Option<char>,
    pub global_group_id: Option<GroupId>,
    pub parent_slide: Slide,
    pub child_slides: Vec<Slide>,
}

impl SlideGroup {
    /// Returns references to the parent slide followed by all child slides in order.
    pub fn all_slides(&self) -> Vec<&Slide> {
        let mut out = Vec::with_capacity(1 + self.child_slides.len());
        out.push(&self.parent_slide);
        out.extend(self.child_slides.iter());
        out
    }

    /// Finds a mutable slide by `slide_id` within this group.
    pub fn find_slide_mut(&mut self, slide_id: SlideId) -> Option<&mut Slide> {
        if self.parent_slide.id == slide_id {
            return Some(&mut self.parent_slide);
        }
        self.child_slides.iter_mut().find(|s| s.id == slide_id)
    }
}

/// Supported transition types for layout slide overrides.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionKind {
    Cut,
    #[default]
    Crossfade,
    SlideLeft,
    SlideRight,
    Scale,
}

/// Per-slide transition override.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransitionOverride {
    pub kind: TransitionKind,
    pub duration_ms: u32,
}

/// Per-occurrence attachments on a slide inside a [`Layout`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutSlideAttachment {
    pub background_media: Option<String>,
    pub overlay_id: Option<OverlayId>,
    pub audio_track: Option<String>,
    pub transition_override: Option<TransitionOverride>,
    pub disabled: bool,
}

/// One group reference in a [`Layout`] arrangement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayoutEntry {
    pub group_id: GroupId,
    #[serde(default)]
    pub slide_attachments: BTreeMap<SlideId, LayoutSlideAttachment>,
}

/// Named arrangement referencing [`SlideGroup`]s in any order (including repeats).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layout {
    pub id: LayoutId,
    pub name: String,
    pub entries: Vec<LayoutEntry>,
}

/// Flattened, non-disabled slide produced by resolving a [`Layout`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResolvedSlide {
    pub group_id: GroupId,
    pub group_name: String,
    pub group_color: ColorRgba,
    pub slide_id: SlideId,
    pub occurrence_index: usize,
    pub slide: Slide,
    pub attachment: LayoutSlideAttachment,
}

/// Lightweight show summary for lists and quick search.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowSummary {
    pub id: ShowId,
    pub title: String,
    pub category: String,
    pub artist_author: String,
    pub active_layout_id: LayoutId,
    pub group_count: usize,
}

/// A presentation show owning slide groups and named layouts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Show {
    pub id: ShowId,
    pub category: String,
    pub metadata: ShowMetadata,
    pub groups: BTreeMap<GroupId, SlideGroup>,
    pub layouts: BTreeMap<LayoutId, Layout>,
    pub active_layout_id: LayoutId,
}

impl Show {
    /// Creates a new Show with one default `Verse` group and a `Default` layout.
    pub fn new(title: impl Into<String>, category: impl Into<String>, now_unix: u64) -> Self {
        let title = title.into();
        let category = category.into();
        let group_id = GroupId::new();
        let group = SlideGroup {
            id: group_id,
            name: "Verse 1".to_string(),
            color: ColorRgba::new(59, 130, 246, 255),
            shortcut: Some('V'),
            global_group_id: None,
            parent_slide: Slide::with_text(&title),
            child_slides: Vec::new(),
        };
        let layout_id = LayoutId::new();
        let layout = Layout {
            id: layout_id,
            name: "Default".to_string(),
            entries: vec![LayoutEntry {
                group_id,
                slide_attachments: BTreeMap::new(),
            }],
        };
        let mut groups = BTreeMap::new();
        groups.insert(group_id, group);
        let mut layouts = BTreeMap::new();
        layouts.insert(layout_id, layout);

        Self {
            id: ShowId::new(),
            category,
            metadata: ShowMetadata {
                title,
                created_at_unix: now_unix,
                modified_at_unix: now_unix,
                ..ShowMetadata::default()
            },
            groups,
            layouts,
            active_layout_id: layout_id,
        }
    }

    /// Resolves enabled slides for `layout_override` (or `active_layout_id`) in playback order.
    pub fn resolve_layout(&self, layout_override: Option<LayoutId>) -> Vec<ResolvedSlide> {
        let target_id = layout_override.unwrap_or(self.active_layout_id);
        let Some(layout) = self
            .layouts
            .get(&target_id)
            .or_else(|| self.layouts.values().next())
        else {
            return Vec::new();
        };

        let mut resolved = Vec::new();
        for (occurrence_index, entry) in layout.entries.iter().enumerate() {
            let Some(group) = self.groups.get(&entry.group_id) else {
                continue;
            };
            for slide in group.all_slides() {
                let attachment = entry
                    .slide_attachments
                    .get(&slide.id)
                    .cloned()
                    .unwrap_or_default();
                if attachment.disabled {
                    continue;
                }
                resolved.push(ResolvedSlide {
                    group_id: group.id,
                    group_name: group.name.clone(),
                    group_color: group.color,
                    slide_id: slide.id,
                    occurrence_index,
                    slide: slide.clone(),
                    attachment,
                });
            }
        }
        resolved
    }

    /// Duplicates this show with a new [`ShowId`] and updated timestamps.
    pub fn duplicate(&self, now_unix: u64) -> Self {
        let mut copy = self.clone();
        copy.id = ShowId::new();
        copy.metadata.title = format!("{} (Copy)", self.metadata.title);
        copy.metadata.created_at_unix = now_unix;
        copy.metadata.modified_at_unix = now_unix;
        copy
    }

    /// Returns a lightweight summary for list views.
    pub fn summary(&self) -> ShowSummary {
        ShowSummary {
            id: self.id,
            title: self.metadata.title.clone(),
            category: self.category.clone(),
            artist_author: self.metadata.artist_author.clone(),
            active_layout_id: self.active_layout_id,
            group_count: self.groups.len(),
        }
    }

    /// Case-insensitive search across show metadata and slide text.
    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return true;
        }
        if self.metadata.title.to_lowercase().contains(&q)
            || self.metadata.artist_author.to_lowercase().contains(&q)
            || self.metadata.ccli.to_lowercase().contains(&q)
            || self.category.to_lowercase().contains(&q)
        {
            return true;
        }
        self.groups.values().any(|g| {
            g.all_slides().into_iter().any(|s| {
                s.items.iter().any(|item| match &item.kind {
                    SlideItemKind::RichText(rt) => rt.text.to_lowercase().contains(&q),
                    _ => false,
                })
            })
        })
    }
}
