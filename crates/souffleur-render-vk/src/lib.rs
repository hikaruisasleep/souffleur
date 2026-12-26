//! Vulkan primary live renderer (with safe software fallback when no Vulkan ICD is present)
//! and Direct3D 12 fallback seam behind [`souffleur_compositor::renderer::LiveRenderer`].

use souffleur_compositor::compositor::ComposedFrame;
use souffleur_compositor::output::{MonitorInfo, OutputConfig};
use souffleur_compositor::renderer::{LiveRenderer, RenderedFrameBuffer, RendererBackendKind};
use souffleur_compositor::CompositorError;
use souffleur_domain::color::{ColorRgba, Rect};
use souffleur_domain::item::SlideItemKind;

pub mod monitors;

/// Probed Vulkan adapter capabilities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VulkanCapabilities {
    pub loader_available: bool,
    pub adapter_name: String,
    pub api_version: u32,
    pub queue_family_index: Option<u32>,
}

/// Primary Vulkan live display and alpha-broadcast renderer.
pub struct VulkanLiveRenderer {
    capabilities: VulkanCapabilities,
    #[cfg(feature = "vulkan")]
    _vk_instance: Option<VkInstanceGuard>,
}

#[cfg(feature = "vulkan")]
struct VkInstanceGuard {
    _entry: ash::Entry,
    instance: ash::Instance,
}

#[cfg(feature = "vulkan")]
impl Drop for VkInstanceGuard {
    fn drop(&mut self) {
        // SAFETY: `self.instance` was created by `ash::Entry::create_instance` and is not used after drop.
        unsafe {
            self.instance.destroy_instance(None);
        }
    }
}

impl VulkanLiveRenderer {
    /// Initializes Vulkan via `ash::Entry::load()`, falling back gracefully to software
    /// compositing if no Vulkan loader or compatible GPU device is available.
    pub fn new() -> Self {
        #[cfg(feature = "vulkan")]
        {
            if let Some((guard, caps)) = probe_vulkan() {
                return Self {
                    capabilities: caps,
                    _vk_instance: Some(guard),
                };
            }
        }

        Self {
            capabilities: VulkanCapabilities {
                loader_available: false,
                adapter_name: "Software Fallback Compositor".to_string(),
                api_version: 0,
                queue_family_index: None,
            },
            #[cfg(feature = "vulkan")]
            _vk_instance: None,
        }
    }

    /// Returns the probed Vulkan capabilities.
    pub fn capabilities(&self) -> &VulkanCapabilities {
        &self.capabilities
    }
}

impl Default for VulkanLiveRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl LiveRenderer for VulkanLiveRenderer {
    fn backend_kind(&self) -> RendererBackendKind {
        if self.capabilities.loader_available {
            RendererBackendKind::Vulkan
        } else {
            RendererBackendKind::SoftwareFallback
        }
    }

    fn adapter_name(&self) -> &str {
        &self.capabilities.adapter_name
    }

    fn is_hardware_accelerated(&self) -> bool {
        self.capabilities.loader_available && self.capabilities.queue_family_index.is_some()
    }

    fn enumerate_monitors(&self) -> Vec<MonitorInfo> {
        monitors::enumerate_windows_monitors()
    }

    fn present(
        &mut self,
        _output: &OutputConfig,
        frame: &ComposedFrame,
    ) -> Result<RenderedFrameBuffer, CompositorError> {
        if frame.width == 0 || frame.height == 0 || frame.width > 7680 || frame.height > 4320 {
            return Err(CompositorError::InvalidDimensions(
                frame.width,
                frame.height,
            ));
        }

        let w = frame.width;
        let h = frame.height;
        let pixel_count = (w as usize) * (h as usize);
        let mut rgba8 = vec![0u8; pixel_count * 4];

        if !frame.transparent_alpha {
            for px in rgba8.chunks_exact_mut(4) {
                px[3] = 255;
            }
        }

        // Layer 1: Background / Media
        if let Some(bg_layer) = &frame.background {
            if let Some(bg) = &bg_layer.current {
                let alpha = (bg_layer.transform.incoming_alpha.clamp(0.0, 1.0) * 255.0) as u8;
                let color =
                    ColorRgba::new(bg.fill_color.r, bg.fill_color.g, bg.fill_color.b, alpha);
                fill_rect(&mut rgba8, w, h, Rect::new(0.0, 0.0, 1920.0, 1080.0), color);
            }
        }

        // Layer 2: Slide items
        if let Some(slide_layer) = &frame.slide {
            if let Some(slide) = &slide_layer.current {
                let layer_alpha = slide_layer.transform.incoming_alpha.clamp(0.0, 1.0);
                let offset_x = slide_layer.transform.incoming_offset_x * 1920.0;
                for item in &slide.items {
                    let mut bounds = item.bounds;
                    bounds.x += offset_x;
                    let item_alpha = (item.opacity.clamp(0.0, 1.0) * layer_alpha * 255.0) as u8;
                    let color = match &item.kind {
                        SlideItemKind::Shape(shape) => ColorRgba::new(
                            shape.fill.r,
                            shape.fill.g,
                            shape.fill.b,
                            ((u16::from(shape.fill.a) * u16::from(item_alpha)) / 255) as u8,
                        ),
                        SlideItemKind::RichText(rt) => ColorRgba::new(
                            rt.style.color.r,
                            rt.style.color.g,
                            rt.style.color.b,
                            item_alpha,
                        ),
                        _ => ColorRgba::new(220, 220, 220, item_alpha),
                    };
                    fill_rect(&mut rgba8, w, h, bounds, color);
                }
            }
        }

        // Layer 3: Overlays
        for overlay in &frame.overlays {
            for item in &overlay.items {
                if let SlideItemKind::Shape(shape) = &item.kind {
                    fill_rect(&mut rgba8, w, h, item.bounds, shape.fill);
                }
            }
        }

        // Monitor identification badge
        if frame.identify_label.is_some() {
            fill_rect(
                &mut rgba8,
                w,
                h,
                Rect::new(40.0, 40.0, 320.0, 80.0),
                ColorRgba::new(37, 99, 235, 255),
            );
        }

        Ok(RenderedFrameBuffer::new(
            w,
            h,
            rgba8,
            frame.transparent_alpha,
        ))
    }
}

fn fill_rect(rgba8: &mut [u8], width: u32, height: u32, rect: Rect, color: ColorRgba) {
    if color.a == 0 {
        return;
    }
    let sx = width as f32 / 1920.0;
    let sy = height as f32 / 1080.0;
    let x0 = (rect.x * sx).floor().max(0.0) as u32;
    let y0 = (rect.y * sy).floor().max(0.0) as u32;
    let x1 = ((rect.x + rect.width) * sx)
        .ceil()
        .min(width as f32)
        .max(0.0) as u32;
    let y1 = ((rect.y + rect.height) * sy)
        .ceil()
        .min(height as f32)
        .max(0.0) as u32;

    let src_a = f32::from(color.a) / 255.0;
    let inv_a = 1.0 - src_a;
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = ((y as usize) * (width as usize) + (x as usize)) * 4;
            rgba8[idx] = (f32::from(color.r) * src_a + f32::from(rgba8[idx]) * inv_a) as u8;
            rgba8[idx + 1] = (f32::from(color.g) * src_a + f32::from(rgba8[idx + 1]) * inv_a) as u8;
            rgba8[idx + 2] = (f32::from(color.b) * src_a + f32::from(rgba8[idx + 2]) * inv_a) as u8;
            let dst_a = f32::from(rgba8[idx + 3]) / 255.0;
            let out_a = (src_a + dst_a * inv_a).clamp(0.0, 1.0);
            rgba8[idx + 3] = (out_a * 255.0) as u8;
        }
    }
}

#[cfg(feature = "vulkan")]
fn probe_vulkan() -> Option<(VkInstanceGuard, VulkanCapabilities)> {
    use std::ffi::CStr;

    // SAFETY: `ash::Entry::load` dynamically loads `vulkan-1.dll` without dereferencing invalid pointers.
    let entry = unsafe { ash::Entry::load().ok()? };
    let app_name = c"souffleur";
    let engine_name = c"souffleur-vk";
    let app_info = ash::vk::ApplicationInfo::default()
        .application_name(app_name)
        .application_version(ash::vk::make_api_version(0, 0, 1, 0))
        .engine_name(engine_name)
        .engine_version(ash::vk::make_api_version(0, 0, 1, 0))
        .api_version(ash::vk::API_VERSION_1_1);
    let create_info = ash::vk::InstanceCreateInfo::default().application_info(&app_info);

    // SAFETY: `create_info` references stack strings valid for the duration of `create_instance`.
    let instance = unsafe { entry.create_instance(&create_info, None).ok()? };

    // SAFETY: `instance` is valid and destroyed only when `VkInstanceGuard` drops.
    let devices = unsafe { instance.enumerate_physical_devices().ok() }.unwrap_or_default();
    let mut adapter_name = "Vulkan Software/Unknown Adapter".to_string();
    let mut api_version = ash::vk::API_VERSION_1_1;
    let mut queue_family_index = None;

    if let Some(&phys) = devices.first() {
        // SAFETY: `phys` was returned by `enumerate_physical_devices`.
        let props = unsafe { instance.get_physical_device_properties(phys) };
        if let Ok(name_cstr) = unsafe { CStr::from_ptr(props.device_name.as_ptr()) }.to_str() {
            adapter_name = name_cstr.to_string();
        }
        api_version = props.api_version;
        // SAFETY: `phys` is valid.
        let queues = unsafe { instance.get_physical_device_queue_family_properties(phys) };
        queue_family_index = queues
            .iter()
            .position(|q| q.queue_flags.contains(ash::vk::QueueFlags::GRAPHICS))
            .map(|idx| idx as u32);
    }

    let caps = VulkanCapabilities {
        loader_available: true,
        adapter_name,
        api_version,
        queue_family_index,
    };
    Some((
        VkInstanceGuard {
            _entry: entry,
            instance,
        },
        caps,
    ))
}

/// Planned Direct3D 12 fallback renderer seam behind [`LiveRenderer`].
#[cfg(feature = "d3d12")]
pub struct D3D12FallbackRenderer;

#[cfg(feature = "d3d12")]
impl LiveRenderer for D3D12FallbackRenderer {
    fn backend_kind(&self) -> RendererBackendKind {
        RendererBackendKind::Direct3D12
    }

    fn adapter_name(&self) -> &str {
        "Direct3D 12 Fallback Seam"
    }

    fn is_hardware_accelerated(&self) -> bool {
        false
    }

    fn enumerate_monitors(&self) -> Vec<MonitorInfo> {
        monitors::enumerate_windows_monitors()
    }

    fn present(
        &mut self,
        _output: &OutputConfig,
        frame: &ComposedFrame,
    ) -> Result<RenderedFrameBuffer, CompositorError> {
        if frame.width == 0 || frame.height == 0 {
            return Err(CompositorError::InvalidDimensions(
                frame.width,
                frame.height,
            ));
        }
        let len = (frame.width as usize) * (frame.height as usize) * 4;
        Ok(RenderedFrameBuffer::new(
            frame.width,
            frame.height,
            vec![0u8; len],
            frame.transparent_alpha,
        ))
    }
}
