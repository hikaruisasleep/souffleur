//! Backend-agnostic 3-layer live compositor, synchronized transition engine,
//! Output Styles, Output Lock ("Live Prepare"), and renderer traits.

use thiserror::Error;

pub mod compositor;
pub mod output;
pub mod renderer;
pub mod style;
pub mod transition;

/// Errors returned by compositor or live renderer backends.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CompositorError {
    #[error("invalid output dimensions: {0}x{1}")]
    InvalidDimensions(u32, u32),
    #[error("renderer backend error: {0}")]
    BackendFailure(String),
}
