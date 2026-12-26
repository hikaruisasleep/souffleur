//! Portable domain document aggregating folders, projects, shows, templates,
//! overlays, and stage layouts with cycle-safe mutation helpers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use souffleur_core::ids::{
    FolderId, GroupId, ItemId, OverlayId, ProjectId, ShowId, SlideId, StageLayoutId, TemplateId,
};

use crate::item::SlideItemKind;
use crate::overlay::Overlay;
use crate::project::{Folder, Project, ProjectItem, ProjectItemKind};
use crate::show::{default_global_groups, GlobalGroupDefinition, Show, ShowSummary};
use crate::stage::StageLayout;
use crate::template::{apply_template_to_show, Template};
use crate::DomainError;

/// Portable user domain document (contains zero machine-local state).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DomainDocument {
    pub folders: BTreeMap<FolderId, Folder>,
    pub projects: BTreeMap<ProjectId, Project>,
    pub shows: BTreeMap<ShowId, Show>,
    pub global_groups: Vec<GlobalGroupDefinition>,
    pub templates: BTreeMap<TemplateId, Template>,
    pub overlays: BTreeMap<OverlayId, Overlay>,
    pub stage_layouts: BTreeMap<StageLayoutId, StageLayout>,
}

impl Default for DomainDocument {
    fn default() -> Self {
        Self::new()
    }
}

impl DomainDocument {
    /// Creates an empty domain document seeded with default global slide groups.
    pub fn new() -> Self {
        Self {
            folders: BTreeMap::new(),
            projects: BTreeMap::new(),
            shows: BTreeMap::new(),
            global_groups: default_global_groups(),
            templates: BTreeMap::new(),
            overlays: BTreeMap::new(),
            stage_layouts: BTreeMap::new(),
        }
    }

    pub fn create_folder(
        &mut self,
        name: impl Into<String>,
        parent_id: Option<FolderId>,
    ) -> Result<Folder, DomainError> {
        let trimmed = name.into().trim().to_string();
        if trimmed.is_empty() {
            return Err(DomainError::InvalidInput(
                "folder name must not be empty".to_string(),
            ));
        }
        if let Some(pid) = parent_id {
            if !self.folders.contains_key(&pid) {
                return Err(DomainError::NotFound(format!("parent folder {pid}")));
            }
        }
        let folder = Folder {
            id: FolderId::new(),
            name: trimmed,
            parent_id,
        };
        self.folders.insert(folder.id, folder.clone());
        Ok(folder)
    }

    pub fn rename_folder(
        &mut self,
        folder_id: FolderId,
        name: impl Into<String>,
    ) -> Result<(), DomainError> {
        let trimmed = name.into().trim().to_string();
        if trimmed.is_empty() {
            return Err(DomainError::InvalidInput(
                "folder name must not be empty".to_string(),
            ));
        }
        let folder = self
            .folders
            .get_mut(&folder_id)
            .ok_or_else(|| DomainError::NotFound(format!("folder {folder_id}")))?;
        folder.name = trimmed;
        Ok(())
    }

    /// Moves `folder_id` under `new_parent`, rejecting self-parenting and ancestor cycles.
    pub fn move_folder(
        &mut self,
        folder_id: FolderId,
        new_parent: Option<FolderId>,
    ) -> Result<(), DomainError> {
        if !self.folders.contains_key(&folder_id) {
            return Err(DomainError::NotFound(format!("folder {folder_id}")));
        }
        if let Some(target_parent) = new_parent {
            if target_parent == folder_id {
                return Err(DomainError::InvalidHierarchy(
                    "cannot parent a folder to itself".to_string(),
                ));
            }
            if !self.folders.contains_key(&target_parent) {
                return Err(DomainError::NotFound(format!(
                    "parent folder {target_parent}"
                )));
            }
            let mut cursor = Some(target_parent);
            while let Some(cid) = cursor {
                if cid == folder_id {
                    return Err(DomainError::InvalidHierarchy(
                        "circular folder hierarchy detected".to_string(),
                    ));
                }
                cursor = self.folders.get(&cid).and_then(|f| f.parent_id);
            }
        }
        if let Some(folder) = self.folders.get_mut(&folder_id) {
            folder.parent_id = new_parent;
        }
        Ok(())
    }

    /// Deletes `folder_id`, reparenting child folders and projects to its parent.
    pub fn delete_folder(&mut self, folder_id: FolderId) -> Result<(), DomainError> {
        let removed = self
            .folders
            .remove(&folder_id)
            .ok_or_else(|| DomainError::NotFound(format!("folder {folder_id}")))?;
        for child in self.folders.values_mut() {
            if child.parent_id == Some(folder_id) {
                child.parent_id = removed.parent_id;
            }
        }
        for project in self.projects.values_mut() {
            if project.folder_id == Some(folder_id) {
                project.folder_id = removed.parent_id;
            }
        }
        Ok(())
    }

    pub fn create_project(
        &mut self,
        name: impl Into<String>,
        folder_id: Option<FolderId>,
    ) -> Result<Project, DomainError> {
        let trimmed = name.into().trim().to_string();
        if trimmed.is_empty() {
            return Err(DomainError::InvalidInput(
                "project name must not be empty".to_string(),
            ));
        }
        if let Some(fid) = folder_id {
            if !self.folders.contains_key(&fid) {
                return Err(DomainError::NotFound(format!("folder {fid}")));
            }
        }
        let project = Project {
            id: ProjectId::new(),
            name: trimmed,
            folder_id,
            items: Vec::new(),
        };
        self.projects.insert(project.id, project.clone());
        Ok(project)
    }

    pub fn rename_project(
        &mut self,
        project_id: ProjectId,
        name: impl Into<String>,
    ) -> Result<(), DomainError> {
        let trimmed = name.into().trim().to_string();
        if trimmed.is_empty() {
            return Err(DomainError::InvalidInput(
                "project name must not be empty".to_string(),
            ));
        }
        let project = self
            .projects
            .get_mut(&project_id)
            .ok_or_else(|| DomainError::NotFound(format!("project {project_id}")))?;
        project.name = trimmed;
        Ok(())
    }

    pub fn delete_project(&mut self, project_id: ProjectId) -> Result<Project, DomainError> {
        self.projects
            .remove(&project_id)
            .ok_or_else(|| DomainError::NotFound(format!("project {project_id}")))
    }

    pub fn add_project_item(
        &mut self,
        project_id: ProjectId,
        kind: ProjectItemKind,
    ) -> Result<ProjectItem, DomainError> {
        let project = self
            .projects
            .get_mut(&project_id)
            .ok_or_else(|| DomainError::NotFound(format!("project {project_id}")))?;
        let item = ProjectItem {
            id: ItemId::new(),
            kind,
        };
        project.items.push(item.clone());
        Ok(item)
    }

    pub fn reorder_project_item(
        &mut self,
        project_id: ProjectId,
        from_index: usize,
        to_index: usize,
    ) -> Result<(), DomainError> {
        let project = self
            .projects
            .get_mut(&project_id)
            .ok_or_else(|| DomainError::NotFound(format!("project {project_id}")))?;
        if from_index >= project.items.len() || to_index >= project.items.len() {
            return Err(DomainError::InvalidInput(
                "project item index out of range".to_string(),
            ));
        }
        let item = project.items.remove(from_index);
        project.items.insert(to_index, item);
        Ok(())
    }

    pub fn remove_project_item(
        &mut self,
        project_id: ProjectId,
        item_id: ItemId,
    ) -> Result<ProjectItem, DomainError> {
        let project = self
            .projects
            .get_mut(&project_id)
            .ok_or_else(|| DomainError::NotFound(format!("project {project_id}")))?;
        let pos = project
            .items
            .iter()
            .position(|i| i.id == item_id)
            .ok_or_else(|| DomainError::NotFound(format!("project item {item_id}")))?;
        Ok(project.items.remove(pos))
    }

    pub fn create_show(
        &mut self,
        title: impl Into<String>,
        category: impl Into<String>,
        now_unix: u64,
    ) -> Result<Show, DomainError> {
        let title_str = title.into();
        if title_str.trim().is_empty() {
            return Err(DomainError::InvalidInput(
                "show title must not be empty".to_string(),
            ));
        }
        let show = Show::new(title_str.trim(), category.into().trim(), now_unix);
        self.shows.insert(show.id, show.clone());
        Ok(show)
    }

    pub fn duplicate_show(&mut self, show_id: ShowId, now_unix: u64) -> Result<Show, DomainError> {
        let existing = self
            .shows
            .get(&show_id)
            .ok_or_else(|| DomainError::NotFound(format!("show {show_id}")))?;
        let copy = existing.duplicate(now_unix);
        self.shows.insert(copy.id, copy.clone());
        Ok(copy)
    }

    pub fn delete_show(&mut self, show_id: ShowId) -> Result<Show, DomainError> {
        self.shows
            .remove(&show_id)
            .ok_or_else(|| DomainError::NotFound(format!("show {show_id}")))
    }

    pub fn search_shows(&self, query: Option<&str>) -> Vec<ShowSummary> {
        let q = query.unwrap_or("");
        self.shows
            .values()
            .filter(|s| s.matches_query(q))
            .map(Show::summary)
            .collect()
    }

    pub fn update_slide_text(
        &mut self,
        show_id: ShowId,
        group_id: GroupId,
        slide_id: SlideId,
        item_id: ItemId,
        new_text: String,
        now_unix: u64,
    ) -> Result<(), DomainError> {
        let show = self
            .shows
            .get_mut(&show_id)
            .ok_or_else(|| DomainError::NotFound(format!("show {show_id}")))?;
        let group = show
            .groups
            .get_mut(&group_id)
            .ok_or_else(|| DomainError::NotFound(format!("group {group_id}")))?;
        let slide = group
            .find_slide_mut(slide_id)
            .ok_or_else(|| DomainError::NotFound(format!("slide {slide_id}")))?;
        let item = slide
            .items
            .iter_mut()
            .find(|i| i.id == item_id)
            .ok_or_else(|| DomainError::NotFound(format!("item {item_id}")))?;
        match &mut item.kind {
            SlideItemKind::RichText(rt) => {
                rt.text = new_text;
                show.metadata.modified_at_unix = now_unix;
                Ok(())
            }
            _ => Err(DomainError::InvalidInput(
                "target item is not a RichText item".to_string(),
            )),
        }
    }

    pub fn upsert_template(&mut self, template: Template) {
        self.templates.insert(template.id, template);
    }

    pub fn apply_template_to_show(
        &mut self,
        show_id: ShowId,
        template_id: TemplateId,
        now_unix: u64,
    ) -> Result<(), DomainError> {
        let template = self
            .templates
            .get(&template_id)
            .cloned()
            .ok_or_else(|| DomainError::NotFound(format!("template {template_id}")))?;
        let show = self
            .shows
            .get_mut(&show_id)
            .ok_or_else(|| DomainError::NotFound(format!("show {show_id}")))?;
        apply_template_to_show(show, &template);
        show.metadata.modified_at_unix = now_unix;
        Ok(())
    }

    pub fn upsert_overlay(&mut self, overlay: Overlay) {
        self.overlays.insert(overlay.id, overlay);
    }

    pub fn set_overlay_locked(
        &mut self,
        overlay_id: OverlayId,
        locked: bool,
    ) -> Result<(), DomainError> {
        let overlay = self
            .overlays
            .get_mut(&overlay_id)
            .ok_or_else(|| DomainError::NotFound(format!("overlay {overlay_id}")))?;
        overlay.locked = locked;
        Ok(())
    }

    pub fn upsert_stage_layout(&mut self, layout: StageLayout) {
        self.stage_layouts.insert(layout.id, layout);
    }
}
