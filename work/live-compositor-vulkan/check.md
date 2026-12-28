fail: LiveCompositor, OutputStyle, Output Lock, Win32 monitor enumeration, and secondary egui output windows are wired, but native Vulkan swapchain presentation and OS-level broadcast key-fill/NDI remain incomplete.

- Verified (`vertical_slice_harness` + `compositor_harness`): `LiveCompositor` wired into `AppRuntime` (`Query::ComposeOutputFrame`), synchronized transitions, dual-style rendering, `SetOutputLock`, Win32 `EnumDisplayMonitors`, and secondary `egui` Audience/Broadcast/Stage viewports.
- Remaining: native Vulkan swapchain presentation (`souffleur-render-vk`), exact monitor-positioned borderless fullscreen & always-on-top enforcement, and NDI / OS-level key-fill broadcast output.
