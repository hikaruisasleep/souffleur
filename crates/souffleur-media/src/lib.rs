//! Local media and audio library browsing, off-thread thumbnail generation,
//! live media transport, and sequential/looping audio playlists with fade-out.

use thiserror::Error;

pub mod audio;
pub mod library;
pub mod thumbnail;
pub mod transport;

/// Errors returned by media scanning, thumbnail generation, or playback validation.
#[derive(Debug, Error)]
pub enum MediaError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid media folder: {0}")]
    InvalidFolder(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
}
