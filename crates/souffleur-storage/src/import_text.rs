//! Plain-text lyrics importer with automatic section/group detection.

use std::collections::BTreeMap;

use souffleur_core::ids::{GroupId, LayoutId, ShowId};
use souffleur_domain::color::ColorRgba;
use souffleur_domain::show::{
    default_global_groups, Layout, LayoutEntry, Show, ShowMetadata, Slide, SlideGroup,
};

use crate::StorageError;

/// Imports plain-text lyrics into a [`Show`], automatically detecting section headers
/// (Verse, Chorus, Bridge, Pre-Chorus, Intro, Outro, Tag, Refrain, Ending) and reusing
/// identical repeated sections in the `Default` layout.
pub fn import_plain_text_lyrics(
    title: &str,
    category: &str,
    raw_text: &str,
    now_unix: u64,
) -> Result<Show, StorageError> {
    let trimmed_title = title.trim();
    if trimmed_title.is_empty() {
        return Err(StorageError::InvalidInput(
            "show title must not be empty".to_string(),
        ));
    }
    let normalized = raw_text.replace("\r\n", "\n").replace('\r', "\n");
    if normalized.trim().is_empty() {
        return Err(StorageError::InvalidInput(
            "lyrics text must not be empty".to_string(),
        ));
    }

    let global_defs = default_global_groups();
    let mut parsed_sections: Vec<(String, Vec<String>)> = Vec::new();
    let mut current_header = "Verse 1".to_string();
    let mut current_stanzas: Vec<String> = Vec::new();
    let mut stanza_lines: Vec<String> = Vec::new();

    let flush_stanza = |stanza_lines: &mut Vec<String>, current_stanzas: &mut Vec<String>| {
        if !stanza_lines.is_empty() {
            current_stanzas.push(stanza_lines.join("\n"));
            stanza_lines.clear();
        }
    };

    for raw_line in normalized.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            flush_stanza(&mut stanza_lines, &mut current_stanzas);
            continue;
        }
        if let Some(header) = detect_section_header(line) {
            flush_stanza(&mut stanza_lines, &mut current_stanzas);
            if !current_stanzas.is_empty() {
                parsed_sections
                    .push((current_header.clone(), std::mem::take(&mut current_stanzas)));
            }
            current_header = header;
        } else {
            stanza_lines.push(line.to_string());
        }
    }
    flush_stanza(&mut stanza_lines, &mut current_stanzas);
    if !current_stanzas.is_empty() {
        parsed_sections.push((current_header, current_stanzas));
    }

    if parsed_sections.is_empty() {
        return Err(StorageError::InvalidInput(
            "no lyric lines found after section headers".to_string(),
        ));
    }

    let mut groups: BTreeMap<GroupId, SlideGroup> = BTreeMap::new();
    let mut entries: Vec<LayoutEntry> = Vec::new();
    let mut dedup_key_to_group: BTreeMap<(String, Vec<String>), GroupId> = BTreeMap::new();

    for (header, stanzas) in parsed_sections {
        let key = (header.to_lowercase(), stanzas.clone());
        if let Some(&existing_gid) = dedup_key_to_group.get(&key) {
            entries.push(LayoutEntry {
                group_id: existing_gid,
                slide_attachments: BTreeMap::new(),
            });
            continue;
        }

        let (color, shortcut, global_id) = match_group_style(&header, &global_defs);
        let mut slides_iter = stanzas.into_iter().map(Slide::with_text);
        let parent_slide = slides_iter.next().unwrap_or_else(|| Slide::with_text(""));
        let child_slides: Vec<Slide> = slides_iter.collect();

        let gid = GroupId::new();
        groups.insert(
            gid,
            SlideGroup {
                id: gid,
                name: header,
                color,
                shortcut,
                global_group_id: global_id,
                parent_slide,
                child_slides,
            },
        );
        dedup_key_to_group.insert(key, gid);
        entries.push(LayoutEntry {
            group_id: gid,
            slide_attachments: BTreeMap::new(),
        });
    }

    let layout_id = LayoutId::new();
    let mut layouts = BTreeMap::new();
    layouts.insert(
        layout_id,
        Layout {
            id: layout_id,
            name: "Default".to_string(),
            entries,
        },
    );

    Ok(Show {
        id: ShowId::new(),
        category: category.trim().to_string(),
        metadata: ShowMetadata {
            title: trimmed_title.to_string(),
            created_at_unix: now_unix,
            modified_at_unix: now_unix,
            ..ShowMetadata::default()
        },
        groups,
        layouts,
        active_layout_id: layout_id,
    })
}

fn detect_section_header(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let inner = if trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() > 2 {
        trimmed[1..trimmed.len() - 1].trim()
    } else if let Some(stripped) = trimmed.strip_suffix(':') {
        stripped.trim()
    } else {
        trimmed
    };

    let lower = inner.to_lowercase();
    let keywords = [
        "pre-chorus",
        "prechorus",
        "verse",
        "chorus",
        "bridge",
        "intro",
        "outro",
        "tag",
        "refrain",
        "ending",
        "instrumental",
        "interlude",
    ];

    for kw in keywords {
        if lower == kw {
            return Some(inner.to_string());
        }
        if let Some(rest) = lower.strip_prefix(kw) {
            let rest_trimmed = rest.trim();
            if !rest_trimmed.is_empty()
                && rest_trimmed.len() <= 6
                && rest_trimmed
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '#')
            {
                return Some(inner.to_string());
            }
        }
    }
    None
}

fn match_group_style(
    header: &str,
    global_defs: &[souffleur_domain::show::GlobalGroupDefinition],
) -> (ColorRgba, Option<char>, Option<GroupId>) {
    let lower = header.to_lowercase();
    for def in global_defs {
        if lower.starts_with(&def.name.to_lowercase()) {
            return (def.color, def.shortcut, Some(def.id));
        }
    }
    (ColorRgba::new(100, 116, 139, 255), None, None)
}
