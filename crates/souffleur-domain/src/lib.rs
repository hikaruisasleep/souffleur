//! Pure Rust domain models for souffleur: projects, folders, shows, slide groups,
//! layouts, slide items, templates, overlays, stage layouts, and multi-step undo/redo.

use thiserror::Error;

pub mod color;
pub mod history;
pub mod item;
pub mod overlay;
pub mod project;
pub mod show;
pub mod stage;
pub mod template;
pub mod workspace;

/// Domain-level validation and lookup errors.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    #[error("invalid color hex string: {0}")]
    InvalidColorHex(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("invalid hierarchy: {0}")]
    InvalidHierarchy(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
}
