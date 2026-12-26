---
type: design
title: "Live Compositor, Vulkan Renderer and Multi-Output — Design"
---

# Live Compositor, Vulkan Renderer and Multi-Output — Design

## Goal
Deliver Phase 4 of `BACKLOG.md` and satisfy `MVP.md` Section 2.4 with a backend-agnostic 3-layer compositor (`crates/souffleur-compositor`) and a Vulkan primary + D3D12-ready renderer (`crates/souffleur-render-vk`) supporting physical multi-monitor outputs and transparent/alpha broadcast output.

## Interfaces and Data Model
- `crates/souffleur-compositor`:
  - `style`: `OutputStyle`, `MetadataDisplayRule`, `apply_output_style` (layer toggles, resolution, crop, background fit, max visible lines, template override, first/last/all-slide metadata).
  - `transition`: `LayerTransition`, `TransitionTransform`, `evaluate_transition` synchronized to `MonotonicClock` (`Cut`, `Crossfade`, `SlideLeft`, `SlideRight`, `Scale`).
  - `output`: `MonitorBounds`, `MonitorInfo`, `OutputTargetKind` (`PhysicalDisplay` and `BroadcastAlpha`), `OutputConfig`.
  - `compositor`: `LiveCompositor` managing independent Background, Slide, and Overlays layers (with locked-overlay protection), audio active flag, and Output Lock ("Live Prepare").
  - `renderer`: `LiveRenderer` trait, `RendererBackendKind` (`Vulkan`, `Direct3D12`, `SoftwareFallback`), `RenderedFrameBuffer`.
- `crates/souffleur-render-vk`:
  - `VulkanLiveRenderer` (feature `vulkan`, `ash::Entry::load()` + instance/device enumeration with safe software fallback if no Vulkan ICD is present on the host).
  - `D3D12FallbackRenderer` (feature `d3d12` seam).
  - `enumerate_windows_monitors`.

## Edge Cases and Invariants
- **Live-output crash boundary**: `VulkanLiveRenderer` falls back cleanly to `SoftwareFallback` when no Vulkan ICD/GPU is present, and `RenderedFrameBuffer::new` enforces `rgba8.len() == width * height * 4` via `invariant!`.
- **Output Lock ("Live Prepare")**: Freezing captures a 3-layer snapshot; staged edits do not leak to `compose_frame` until unlocked.
- **Cross-output sync**: Every output evaluates transitions against the same `MonotonicInstant`.

## Verification Plan
- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, `cargo build --release`
- `cargo test` and `cargo test --release` running `compositor_harness` (dual-destination sync + alpha output, independent layers + locked overlay, Output Lock, Vulkan + monitor identification)
- `python -I _tools/links.py` and `python -I _tools/index.py work`
