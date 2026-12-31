//! PDF importer supporting standalone project PDFs and per-page slide shows.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use souffleur_core::ids::{GroupId, ItemId, LayoutId, ShowId, SlideId};
use souffleur_domain::color::{ColorRgba, CropInsets, Rect};
use souffleur_domain::item::{MediaFitMode, MediaItem, SlideItem, SlideItemKind};
use souffleur_domain::project::ProjectItemKind;
use souffleur_domain::show::{Layout, LayoutEntry, Show, ShowMetadata, Slide, SlideGroup};

use crate::StorageError;

/// Maximum PDF file size accepted by starter importer (64 MiB).
pub const MAX_PDF_BYTES: usize = 64 * 1024 * 1024;

/// Metadata extracted from a validated PDF byte stream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdfInspection {
    pub version: String,
    pub page_count: usize,
}

/// Validates untrusted PDF bytes without panicking and counts `/Type /Page` objects.
pub fn inspect_pdf_bytes(bytes: &[u8]) -> Result<PdfInspection, StorageError> {
    if bytes.len() > MAX_PDF_BYTES {
        return Err(StorageError::InvalidInput(format!(
            "PDF exceeds maximum size of {MAX_PDF_BYTES} bytes"
        )));
    }
    if !bytes.starts_with(b"%PDF-") {
        return Err(StorageError::InvalidInput(
            "missing %PDF- header signature".to_string(),
        ));
    }

    let header_end = bytes
        .iter()
        .take(32)
        .position(|&b| b == b'\r' || b == b'\n')
        .unwrap_or(bytes.len().min(16));
    let version = String::from_utf8_lossy(&bytes[5..header_end])
        .trim()
        .to_string();
    let mut ver_parts = version.split('.');
    let valid_version = match (ver_parts.next(), ver_parts.next(), ver_parts.next()) {
        (Some(maj), Some(min), None) => {
            !maj.is_empty()
                && !min.is_empty()
                && maj.chars().all(|c| c.is_ascii_digit())
                && min.chars().all(|c| c.is_ascii_digit())
        }
        _ => false,
    };
    if !valid_version {
        return Err(StorageError::InvalidInput(format!(
            "invalid PDF version header: {version}"
        )));
    }

    let text = String::from_utf8_lossy(bytes);
    if !text.contains("%%EOF") {
        return Err(StorageError::InvalidInput(
            "truncated PDF missing %%EOF trailer".to_string(),
        ));
    }
    let page_count = count_pdf_pages(&text).max(1);

    Ok(PdfInspection {
        version,
        page_count,
    })
}

fn count_pdf_pages(text: &str) -> usize {
    let mut count = 0usize;
    let bytes = text.as_bytes();
    let needle = b"/Type";
    let mut i = 0usize;
    while i + needle.len() <= bytes.len() {
        if &bytes[i..i + needle.len()] == needle {
            let rest = &text[i + needle.len()..];
            let trimmed = rest.trim_start();
            if let Some(after_page) = trimmed.strip_prefix("/Page") {
                if !after_page.starts_with('s')
                    && !after_page
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_alphanumeric())
                {
                    count += 1;
                }
            }
            i += needle.len();
        } else {
            i += 1;
        }
    }
    count
}

/// Validates a PDF file and creates a standalone [`ProjectItemKind::Pdf`].
pub fn import_pdf_as_project_item(path: &Path) -> Result<ProjectItemKind, StorageError> {
    let bytes = fs::read(path)?;
    inspect_pdf_bytes(&bytes)?;
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("Document.pdf")
        .to_string();
    Ok(ProjectItemKind::Pdf {
        path: path.to_string_lossy().to_string(),
        name,
    })
}

/// Validates a PDF file and creates a [`Show`] with one slide per detected PDF page.
pub fn import_pdf_as_show_slides(
    path: &Path,
    title: &str,
    now_unix: u64,
) -> Result<Show, StorageError> {
    let bytes = fs::read(path)?;
    let inspection = inspect_pdf_bytes(&bytes)?;
    let path_str = path.to_string_lossy().to_string();

    let make_slide = |page_num: usize| Slide {
        id: SlideId::new(),
        notes: format!("PDF Page {page_num}"),
        hotkey: None,
        items: vec![SlideItem {
            id: ItemId::new(),
            bounds: Rect::default(),
            z_index: 0,
            opacity: 1.0,
            template_decorative: false,
            kind: SlideItemKind::Media(MediaItem {
                source_path: format!("{path_str}#page={page_num}"),
                is_video: false,
                fit_mode: MediaFitMode::Contain,
                crop: CropInsets::default(),
                loop_playback: false,
                muted: true,
                volume: 1.0,
            }),
        }],
    };

    let parent_slide = make_slide(1);
    let child_slides: Vec<Slide> = (2..=inspection.page_count).map(make_slide).collect();

    let gid = GroupId::new();
    let mut groups = BTreeMap::new();
    groups.insert(
        gid,
        SlideGroup {
            id: gid,
            name: "PDF Pages".to_string(),
            color: ColorRgba::new(234, 88, 12, 255),
            shortcut: None,
            global_group_id: None,
            parent_slide,
            child_slides,
        },
    );

    let lid = LayoutId::new();
    let mut layouts = BTreeMap::new();
    layouts.insert(
        lid,
        Layout {
            id: lid,
            name: "Default".to_string(),
            entries: vec![LayoutEntry {
                group_id: gid,
                slide_attachments: BTreeMap::new(),
            }],
        },
    );

    Ok(Show {
        id: ShowId::new(),
        category: "PDF".to_string(),
        metadata: ShowMetadata {
            title: title.trim().to_string(),
            created_at_unix: now_unix,
            modified_at_unix: now_unix,
            ..ShowMetadata::default()
        },
        groups,
        layouts,
        active_layout_id: lid,
    })
}
