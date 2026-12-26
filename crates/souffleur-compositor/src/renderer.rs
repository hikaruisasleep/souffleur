//! Backend-agnostic live renderer traits and frame buffer types.

use souffleur_core::invariant;

use crate::compositor::ComposedFrame;
use crate::output::{MonitorInfo, OutputConfig};
use crate::CompositorError;

/// Active GPU/compositing backend.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RendererBackendKind {
    Vulkan,
    Direct3D12,
    SoftwareFallback,
}

/// CPU-visible RGBA8 frame buffer produced by [`LiveRenderer::present`] for inspection,
/// alpha-channel broadcast capture, or headless verification.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedFrameBuffer {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
    pub has_alpha: bool,
}

impl RenderedFrameBuffer {
    /// Constructs a [`RenderedFrameBuffer`], enforcing `rgba8.len() == width * height * 4`.
    pub fn new(width: u32, height: u32, mut rgba8: Vec<u8>, has_alpha: bool) -> Self {
        let expected = (width as usize)
            .saturating_mul(height as usize)
            .saturating_mul(4);
        invariant!(
            rgba8.len() == expected,
            else {
                rgba8.resize(expected, 0);
            },
            "RenderedFrameBuffer byte length {} != expected {}",
            rgba8.len(),
            expected
        );
        Self {
            width,
            height,
            rgba8,
            has_alpha,
        }
    }

    /// Reads the `(r, g, b, a)` pixel at `(x, y)` if in bounds.
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let idx = ((y as usize) * (self.width as usize) + (x as usize)) * 4;
        Some([
            self.rgba8[idx],
            self.rgba8[idx + 1],
            self.rgba8[idx + 2],
            self.rgba8[idx + 3],
        ])
    }
}

/// Backend-agnostic live display renderer implemented by Vulkan (primary) and D3D12 (fallback).
pub trait LiveRenderer: Send + Sync {
    fn backend_kind(&self) -> RendererBackendKind;
    fn adapter_name(&self) -> &str;
    fn is_hardware_accelerated(&self) -> bool;
    fn enumerate_monitors(&self) -> Vec<MonitorInfo>;
    fn present(
        &mut self,
        output: &OutputConfig,
        frame: &ComposedFrame,
    ) -> Result<RenderedFrameBuffer, CompositorError>;
}
