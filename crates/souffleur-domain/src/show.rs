//! Shows, metadata, parent/child slide groups, layouts (arrangements), and attachments.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use souffleur_core::ids::{GroupId, ItemId, LayoutId, OverlayId, ShowId, SlideId};

use crate::color::{ColorRgba, Rect};
use crate::item::{RichTextItem, RichTextStyle, SlideItem, SlideItemKind};
use crate::DomainError;

/// Neutral slate color used for ungrouped slides before any group leader.
pub const UNGROUPED_GROUP_COLOR: ColorRgba = ColorRgba::new(71, 85, 105, 255);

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
    #[serde(default)]
    pub hotkey: Option<char>,
    pub items: Vec<SlideItem>,
}

impl Slide {
    /// Creates a slide containing a single centered [`RichTextItem`].
    pub fn with_text(text: impl Into<String>) -> Self {
        Self {
            id: SlideId::new(),
            notes: String::new(),
            hotkey: None,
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
    /// Returns `true` when this group has an explicit label (i.e. not an ungrouped slide run).
    pub fn is_grouped(&self) -> bool {
        !self.name.trim().is_empty()
    }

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
    #[serde(default)]
    pub is_group_leader: bool,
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
    /// Creates a new Show with one ungrouped starter slide and a `Default` layout.
    pub fn new(title: impl Into<String>, category: impl Into<String>, now_unix: u64) -> Self {
        let title = title.into();
        let category = category.into();
        let group_id = GroupId::new();
        let group = SlideGroup {
            id: group_id,
            name: String::new(),
            color: UNGROUPED_GROUP_COLOR,
            shortcut: None,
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
                    is_group_leader: group.is_grouped() && slide.id == group.parent_slide.id,
                    slide_id: slide.id,
                    occurrence_index,
                    slide: slide.clone(),
                    attachment,
                });
            }
        }
        resolved
    }

    /// Assigns `name` / `color` / `shortcut` to `slide_id`, making it a group leader.
    ///
    /// All consecutive ungrouped slides following `slide_id` (up to the next group leader)
    /// automatically receive this new group. If `slide_id` was previously receiving a group
    /// from an earlier leader, the prior slides keep that earlier group while `slide_id` and
    /// its followers discard it in favor of the new group.
    pub fn set_slide_group(
        &mut self,
        group_id: GroupId,
        slide_id: SlideId,
        name: String,
        color: ColorRgba,
        shortcut: Option<char>,
    ) -> Result<GroupId, DomainError> {
        let trimmed = name.trim().to_string();
        if trimmed.is_empty() {
            return Err(DomainError::InvalidInput(
                "group name must not be empty".to_string(),
            ));
        }

        let is_parent = self
            .groups
            .get(&group_id)
            .ok_or_else(|| DomainError::NotFound(format!("group {group_id}")))?
            .parent_slide
            .id
            == slide_id;

        if is_parent {
            let group = self
                .groups
                .get_mut(&group_id)
                .ok_or_else(|| DomainError::NotFound(format!("group {group_id}")))?;
            group.name = trimmed;
            group.color = color;
            group.shortcut = shortcut.map(|c| c.to_ascii_uppercase());
            group.global_group_id = None;
            return Ok(group_id);
        }

        let (new_parent, new_children, moved_ids) = {
            let group = self
                .groups
                .get_mut(&group_id)
                .ok_or_else(|| DomainError::NotFound(format!("group {group_id}")))?;
            let split_idx = group
                .child_slides
                .iter()
                .position(|s| s.id == slide_id)
                .ok_or_else(|| DomainError::NotFound(format!("slide {slide_id}")))?;
            let mut tail = group.child_slides.split_off(split_idx);
            let moved_ids: Vec<SlideId> = tail.iter().map(|s| s.id).collect();
            let new_parent = tail.remove(0);
            (new_parent, tail, moved_ids)
        };

        let new_gid = GroupId::new();
        self.groups.insert(
            new_gid,
            SlideGroup {
                id: new_gid,
                name: trimmed,
                color,
                shortcut: shortcut.map(|c| c.to_ascii_uppercase()),
                global_group_id: None,
                parent_slide: new_parent,
                child_slides: new_children,
            },
        );

        for layout in self.layouts.values_mut() {
            let mut next_entries = Vec::with_capacity(layout.entries.len() + 1);
            for mut entry in layout.entries.drain(..) {
                let matches = entry.group_id == group_id;
                let mut moved_attachments = BTreeMap::new();
                if matches {
                    for sid in &moved_ids {
                        if let Some(att) = entry.slide_attachments.remove(sid) {
                            moved_attachments.insert(*sid, att);
                        }
                    }
                }
                next_entries.push(entry);
                if matches {
                    next_entries.push(LayoutEntry {
                        group_id: new_gid,
                        slide_attachments: moved_attachments,
                    });
                }
            }
            layout.entries = next_entries;
        }

        Ok(new_gid)
    }

    /// Clears the group led by `slide_id` so it and its ungrouped followers either
    /// inherit the preceding leader's group or become ungrouped.
    pub fn clear_slide_group(
        &mut self,
        layout_id: Option<LayoutId>,
        group_id: GroupId,
        slide_id: SlideId,
    ) -> Result<(), DomainError> {
        let (is_leader, is_grouped) = {
            let group = self
                .groups
                .get(&group_id)
                .ok_or_else(|| DomainError::NotFound(format!("group {group_id}")))?;
            (group.parent_slide.id == slide_id, group.is_grouped())
        };
        if !is_leader || !is_grouped {
            return Ok(());
        }

        let total_refs: usize = self
            .layouts
            .values()
            .map(|l| l.entries.iter().filter(|e| e.group_id == group_id).count())
            .sum();

        let target_lid = layout_id.unwrap_or(self.active_layout_id);
        let merge_prev_gid = if total_refs == 1 {
            self.layouts.get(&target_lid).and_then(|l| {
                let pos = l.entries.iter().position(|e| e.group_id == group_id)?;
                if pos > 0 {
                    let prev_gid = l.entries[pos - 1].group_id;
                    (prev_gid != group_id && self.groups.contains_key(&prev_gid))
                        .then_some((pos, prev_gid))
                } else {
                    None
                }
            })
        } else {
            None
        };

        if let Some((pos, prev_gid)) = merge_prev_gid {
            if let Some(removed_group) = self.groups.remove(&group_id) {
                if let Some(prev_group) = self.groups.get_mut(&prev_gid) {
                    prev_group.child_slides.push(removed_group.parent_slide);
                    prev_group.child_slides.extend(removed_group.child_slides);
                }
            }
            if let Some(layout) = self.layouts.get_mut(&target_lid) {
                if pos < layout.entries.len() && layout.entries[pos].group_id == group_id {
                    let removed_entry = layout.entries.remove(pos);
                    if let Some(prev_entry) = layout.entries.get_mut(pos - 1) {
                        prev_entry
                            .slide_attachments
                            .extend(removed_entry.slide_attachments);
                    }
                }
            }
        } else if let Some(group) = self.groups.get_mut(&group_id) {
            group.name.clear();
            group.color = UNGROUPED_GROUP_COLOR;
            group.shortcut = None;
            group.global_group_id = None;
        }

        Ok(())
    }

    /// Returns `true` when `group_id` is referenced more than once across show layouts.
    pub fn is_group_linked(&self, group_id: GroupId) -> bool {
        let refs: usize = self
            .layouts
            .values()
            .map(|l| l.entries.iter().filter(|e| e.group_id == group_id).count())
            .sum();
        refs > 1
    }

    /// Returns the next incremental `Group n+1` name if `group_id` is linked.
    pub fn preview_unlinked_group_name(&self, group_id: GroupId) -> Option<String> {
        if !self.is_group_linked(group_id) {
            return None;
        }
        let group = self.groups.get(&group_id)?;
        let existing_lower: HashSet<String> = self
            .groups
            .values()
            .map(|g| g.name.trim().to_lowercase())
            .collect();
        Some(Self::next_unlinked_group_name(&group.name, &existing_lower))
    }

    /// Unlinks a repeated/linked layout entry at `occurrence_index` into its own independent
    /// [`SlideGroup`] named `Group n+1`, cloning slides with fresh IDs and preserving attachments.
    pub fn unlink_group_occurrence(
        &mut self,
        layout_id: Option<LayoutId>,
        occurrence_index: usize,
    ) -> Result<GroupId, DomainError> {
        let target_lid = layout_id.unwrap_or(self.active_layout_id);
        let orig_gid = {
            let layout = self
                .layouts
                .get(&target_lid)
                .ok_or_else(|| DomainError::NotFound(format!("layout {target_lid}")))?;
            layout
                .entries
                .get(occurrence_index)
                .map(|e| e.group_id)
                .ok_or_else(|| {
                    DomainError::NotFound(format!("layout occurrence {occurrence_index}"))
                })?
        };
        if !self.is_group_linked(orig_gid) {
            return Err(DomainError::InvalidInput(
                "group is not linked to multiple occurrences".to_string(),
            ));
        }

        let orig_group = self
            .groups
            .get(&orig_gid)
            .ok_or_else(|| DomainError::NotFound(format!("group {orig_gid}")))?
            .clone();
        let existing_lower: HashSet<String> = self
            .groups
            .values()
            .map(|g| g.name.trim().to_lowercase())
            .collect();
        let next_name = Self::next_unlinked_group_name(&orig_group.name, &existing_lower);

        let mut slide_id_map: BTreeMap<SlideId, SlideId> = BTreeMap::new();
        let clone_fresh = |src: &Slide, map: &mut BTreeMap<SlideId, SlideId>| -> Slide {
            let mut s = src.clone();
            let new_sid = SlideId::new();
            map.insert(src.id, new_sid);
            s.id = new_sid;
            s.hotkey = None;
            for item in &mut s.items {
                item.id = ItemId::new();
            }
            s
        };

        let parent_slide = clone_fresh(&orig_group.parent_slide, &mut slide_id_map);
        let child_slides: Vec<Slide> = orig_group
            .child_slides
            .iter()
            .map(|s| clone_fresh(s, &mut slide_id_map))
            .collect();

        let new_gid = GroupId::new();
        self.groups.insert(
            new_gid,
            SlideGroup {
                id: new_gid,
                name: next_name,
                color: orig_group.color,
                shortcut: None,
                global_group_id: None,
                parent_slide,
                child_slides,
            },
        );

        if let Some(layout) = self.layouts.get_mut(&target_lid) {
            if let Some(entry) = layout.entries.get_mut(occurrence_index) {
                entry.group_id = new_gid;
                let remapped: BTreeMap<SlideId, LayoutSlideAttachment> = entry
                    .slide_attachments
                    .iter()
                    .filter_map(|(old_sid, att)| {
                        slide_id_map
                            .get(old_sid)
                            .map(|new_sid| (*new_sid, att.clone()))
                    })
                    .collect();
                entry.slide_attachments = remapped;
            }
        }

        Ok(new_gid)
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

    fn split_trailing_number(name: &str) -> (&str, Option<u32>) {
        let trimmed = name.trim();
        if let Some((prefix, suffix)) = trimmed.rsplit_once(' ') {
            if !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) {
                if let Ok(num) = suffix.parse::<u32>() {
                    return (prefix.trim_end(), Some(num));
                }
            }
        }
        (trimmed, None)
    }

    /// Computes the next available `Group n+1` name for an unlinked group occurrence.
    pub fn next_unlinked_group_name(group_name: &str, existing_lower: &HashSet<String>) -> String {
        let (raw_base, num_opt) = Self::split_trailing_number(group_name);
        let base = if raw_base.is_empty() {
            "Group"
        } else {
            raw_base
        };
        let mut n = num_opt.unwrap_or(1).saturating_add(1);
        loop {
            let candidate = format!("{base} {n}");
            if !existing_lower.contains(&candidate.to_lowercase()) {
                return candidate;
            }
            n = n.saturating_add(1);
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
