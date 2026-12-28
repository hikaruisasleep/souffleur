fail: compositor/renderer library harnesses pass, but LiveCompositor and VulkanLiveRenderer are disconnected from AppRuntime/souffleur-ui and lack real swapchain/multi-monitor/broadcast outputs.

- Exists: `crates/souffleur-compositor` (`LiveCompositor`, `OutputStyle`, `evaluate_transition`, `LiveRenderer` trait) and `crates/souffleur-render-vk` (CPU RGBA8 framebuffer compositing + `ash` loader probe + `d3d12` stub).
- Missing: wiring `LiveCompositor` into `AppRuntime` and `souffleur-ui`, real Vulkan swapchain presentation, real Windows monitor enumeration, physical multi-monitor output windows, and broadcast alpha/NDI output capture.
