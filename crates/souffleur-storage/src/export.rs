//! Portable native bundle exporter (with optional media bundling) and pure-Rust PDF exporter.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use souffleur_core::ids::{LayoutId, ProjectId, ShowId};
use souffleur_domain::item::SlideItemKind;
use souffleur_domain::overlay::Overlay;
use souffleur_domain::project::{Project, ProjectItemKind};
use souffleur_domain::show::Show;
use souffleur_domain::template::Template;
use souffleur_domain::workspace::DomainDocument;

use crate::atomic::{atomic_write_bytes, atomic_write_json, read_json_validated};
use crate::StorageError;

pub const PORTABLE_BUNDLE_VERSION: u32 = 1;

/// Portable native bundle containing selected shows, projects, templates, overlays, and media list.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PortableBundle {
    pub format_version: u32,
    pub exported_at_unix: u64,
    pub shows: Vec<Show>,
    pub projects: Vec<Project>,
    pub templates: Vec<Template>,
    pub overlays: Vec<Overlay>,
    pub bundled_media: Vec<String>,
}

/// Exports selected shows and projects into `dest_dir/bundle.souffleur.json`, optionally copying
/// referenced local media files into `dest_dir/media/`.
pub fn export_portable_bundle(
    dest_dir: &Path,
    doc: &DomainDocument,
    show_ids: &[ShowId],
    project_ids: &[ProjectId],
    bundle_media: bool,
    now_unix: u64,
) -> Result<PathBuf, StorageError> {
    fs::create_dir_all(dest_dir)?;

    let mut shows = Vec::new();
    for sid in show_ids {
        let show = doc
            .shows
            .get(sid)
            .ok_or_else(|| StorageError::NotFound(format!("show {sid}")))?;
        shows.push(show.clone());
    }

    let mut projects = Vec::new();
    for pid in project_ids {
        let project = doc
            .projects
            .get(pid)
            .ok_or_else(|| StorageError::NotFound(format!("project {pid}")))?;
        projects.push(project.clone());
    }

    let mut bundled_media = Vec::new();
    if bundle_media {
        let media_dir = dest_dir.join("media");
        fs::create_dir_all(&media_dir)?;
        let mut sources = BTreeSet::new();

        for show in &shows {
            for group in show.groups.values() {
                for slide in group.all_slides() {
                    for item in &slide.items {
                        if let SlideItemKind::Media(m) = &item.kind {
                            sources.insert(m.source_path.clone());
                        }
                    }
                }
            }
            for layout in show.layouts.values() {
                for entry in &layout.entries {
                    for att in entry.slide_attachments.values() {
                        if let Some(bg) = &att.background_media {
                            sources.insert(bg.clone());
                        }
                        if let Some(audio) = &att.audio_track {
                            sources.insert(audio.clone());
                        }
                    }
                }
            }
        }

        for project in &projects {
            for item in &project.items {
                match &item.kind {
                    ProjectItemKind::Media { path, .. }
                    | ProjectItemKind::Audio { path, .. }
                    | ProjectItemKind::Pdf { path, .. } => {
                        sources.insert(path.clone());
                    }
                    _ => {}
                }
            }
        }

        for src_str in sources {
            let src_path = Path::new(&src_str);
            if src_path.is_file() {
                if let Some(file_name) = src_path.file_name().and_then(|n| n.to_str()) {
                    let dest_file = media_dir.join(file_name);
                    fs::copy(src_path, &dest_file)?;
                    bundled_media.push(format!("media/{file_name}"));
                }
            }
        }
    }

    let bundle = PortableBundle {
        format_version: PORTABLE_BUNDLE_VERSION,
        exported_at_unix: now_unix,
        shows,
        projects,
        templates: doc.templates.values().cloned().collect(),
        overlays: doc.overlays.values().cloned().collect(),
        bundled_media,
    };

    let bundle_path = dest_dir.join("bundle.souffleur.json");
    atomic_write_json(&bundle_path, &bundle)?;
    Ok(bundle_path)
}

/// Validates and loads a [`PortableBundle`] from disk without panicking.
pub fn import_portable_bundle(bundle_json_path: &Path) -> Result<PortableBundle, StorageError> {
    let bundle: PortableBundle = read_json_validated(bundle_json_path)?;
    if bundle.format_version == 0 || bundle.format_version > PORTABLE_BUNDLE_VERSION {
        return Err(StorageError::InvalidInput(format!(
            "unsupported bundle format_version {}",
            bundle.format_version
        )));
    }
    Ok(bundle)
}

/// Renders a [`Show`] into a valid PDF 1.4 byte stream (one 16:9 landscape page per resolved slide).
pub fn export_show_to_pdf_bytes(show: &Show, layout_override: Option<LayoutId>) -> Vec<u8> {
    let resolved = show.resolve_layout(layout_override);
    let page_count = resolved.len().max(1);

    // Object numbering:
    // 1 = Catalog, 2 = Pages, 3 = Helvetica Font
    // For slide i (0..page_count): page_obj = 4 + 2*i, content_obj = 5 + 2*i
    let mut objects: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut kids_refs = String::new();
    for i in 0..page_count {
        kids_refs.push_str(&format!("{} 0 R ", 4 + 2 * i));
    }

    objects.push((1, b"<< /Type /Catalog /Pages 2 0 R >>".to_vec()));
    objects.push((
        2,
        format!("<< /Type /Pages /Kids [ {kids_refs}] /Count {page_count} >>").into_bytes(),
    ));
    objects.push((
        3,
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
    ));

    for i in 0..page_count {
        let page_id = 4 + 2 * i;
        let content_id = 5 + 2 * i;
        let header_line = if let Some(rs) = resolved.get(i) {
            format!("{} — {}", show.metadata.title, rs.group_name)
        } else {
            show.metadata.title.clone()
        };

        let mut body_lines: Vec<String> = Vec::new();
        if let Some(rs) = resolved.get(i) {
            for item in &rs.slide.items {
                if let SlideItemKind::RichText(rt) = &item.kind {
                    for line in rt.text.lines() {
                        body_lines.push(line.to_string());
                    }
                }
            }
        }
        if body_lines.is_empty() {
            body_lines.push("(Empty Slide)".to_string());
        }

        let mut stream = String::from("BT\n/F1 14 Tf\n48 405 Td\n");
        stream.push_str(&format!("({}) Tj\n", escape_pdf_string(&header_line)));
        stream.push_str("/F1 24 Tf\n0 -48 Td\n");
        for (idx, line) in body_lines.iter().take(10).enumerate() {
            if idx > 0 {
                stream.push_str("0 -32 Td\n");
            }
            stream.push_str(&format!("({}) Tj\n", escape_pdf_string(line)));
        }
        stream.push_str("ET\n");

        objects.push((
            page_id,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 792 445.5] /Resources << /Font << /F1 3 0 R >> >> /Contents {content_id} 0 R >>"
            )
            .into_bytes(),
        ));
        objects.push((
            content_id,
            format!(
                "<< /Length {} >>\nstream\n{}endstream",
                stream.len(),
                stream
            )
            .into_bytes(),
        ));
    }

    let mut pdf = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n");
    let mut offsets: Vec<usize> = vec![0; objects.len() + 1];

    for (id, body) in &objects {
        offsets[*id] = pdf.len();
        pdf.extend_from_slice(format!("{id} 0 obj\n").as_bytes());
        pdf.extend_from_slice(body);
        pdf.extend_from_slice(b"\nendobj\n");
    }

    let xref_offset = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n", offsets.len()).as_bytes());
    pdf.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
            offsets.len()
        )
        .as_bytes(),
    );
    pdf
}

/// Atomically writes a [`Show`] PDF export to `path`.
pub fn export_show_to_pdf_file(
    path: &Path,
    show: &Show,
    layout_override: Option<LayoutId>,
) -> Result<(), StorageError> {
    let bytes = export_show_to_pdf_bytes(show, layout_override);
    atomic_write_bytes(path, &bytes)
}

fn escape_pdf_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}
