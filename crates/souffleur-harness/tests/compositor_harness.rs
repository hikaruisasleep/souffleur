//! Real-runtime userspace harnesses for Phase 4 (`live-compositor-vulkan`).

use std::collections::BTreeMap;

use souffleur_compositor::compositor::{BackgroundContent, LiveCompositor};
use souffleur_compositor::output::{MonitorBounds, OutputConfig, OutputTargetKind};
use souffleur_compositor::renderer::LiveRenderer;
use souffleur_compositor::style::OutputStyle;
use souffleur_compositor::transition::{evaluate_transition, LayerTransition};
use souffleur_core::clock::{
    ManualMonotonicClock, MonotonicClock, MonotonicDuration, MonotonicInstant,
};
use souffleur_core::ids::{OutputId, OverlayId};
use souffleur_domain::color::ColorRgba;
use souffleur_domain::item::SlideItemKind;
use souffleur_domain::overlay::Overlay;
use souffleur_domain::show::{Slide, TransitionKind, TransitionOverride};
use souffleur_render_vk::VulkanLiveRenderer;

#[test]
fn harness_dual_destination_sync_and_output_styles() {
    let clock = ManualMonotonicClock::new(MonotonicInstant::from_micros(1_000_000));
    let mut compositor = LiveCompositor::new();

    let mut proj_style = OutputStyle::fullscreen_projector("Main Projector");
    proj_style.width = 640;
    proj_style.height = 360;

    let mut bcast_style = OutputStyle::broadcast_lower_third("OBS Alpha");
    bcast_style.width = 640;
    bcast_style.height = 360;

    let output_a = OutputConfig {
        id: OutputId::new(),
        name: "Projector A".to_string(),
        enabled: true,
        style: proj_style,
        target: OutputTargetKind::PhysicalDisplay {
            monitor_name: "DISPLAY1".to_string(),
            bounds: MonitorBounds {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
                dpi_scale: 1.0,
            },
            always_on_top: true,
            identify_overlay: false,
        },
    };
    let output_b = OutputConfig {
        id: OutputId::new(),
        name: "Broadcast B".to_string(),
        enabled: true,
        style: bcast_style,
        target: OutputTargetKind::BroadcastAlpha {
            key_fill: true,
            premultiplied_alpha: false,
        },
    };

    let t0 = clock.now();
    compositor.set_background(
        BackgroundContent {
            source_path: "media/stars.mp4".to_string(),
            is_video: true,
            fill_color: ColorRgba::new(20, 40, 90, 255),
        },
        Some(TransitionOverride {
            kind: TransitionKind::Crossfade,
            duration_ms: 1000,
        }),
        t0,
    );
    compositor.set_slide(
        Slide::with_text("Line 1\nLine 2\nLine 3\nLine 4"),
        Some(TransitionOverride {
            kind: TransitionKind::Crossfade,
            duration_ms: 1000,
        }),
        t0,
    );

    // Advance clock to 50% of the 1000ms transition.
    clock.advance(MonotonicDuration::from_millis(500));
    let t_mid = clock.now();

    let frame_a = compositor.compose_frame(&output_a, t_mid, 0, 3, "CCLI #12345");
    let frame_b = compositor.compose_frame(&output_b, t_mid, 0, 3, "CCLI #12345");

    // Synchronized transition progress across both outputs.
    let slide_a = frame_a.slide.as_ref().expect("output A slide");
    let slide_b = frame_b.slide.as_ref().expect("output B slide");
    assert_eq!(slide_a.transform.progress, 0.5);
    assert_eq!(slide_b.transform.progress, 0.5);

    // Output A has background; Output B has background disabled and slide truncated to 2 lines.
    assert!(frame_a.background.is_some());
    assert!(frame_b.background.is_none());
    match &slide_b.current.as_ref().expect("b slide").items[0].kind {
        SlideItemKind::RichText(rt) => assert_eq!(rt.text, "Line 1\nLine 2"),
        other => panic!("expected RichText, got {other:?}"),
    }

    let mut renderer = VulkanLiveRenderer::new();
    let buf_a = renderer
        .present(&output_a, &frame_a)
        .expect("present output A");
    let buf_b = renderer
        .present(&output_b, &frame_b)
        .expect("present output B");

    // Output A is opaque; Output B has transparent alpha outside slide items.
    assert_eq!(buf_a.pixel(0, 0).expect("corner")[3], 255);
    assert_eq!(buf_b.pixel(0, 0).expect("corner")[3], 0);
}

#[test]
fn harness_independent_layers_and_locked_overlay() {
    let clock = ManualMonotonicClock::new(MonotonicInstant::from_micros(0));
    let mut compositor = LiveCompositor::new();
    let output = OutputConfig {
        id: OutputId::new(),
        name: "Main".to_string(),
        enabled: true,
        style: OutputStyle::fullscreen_projector("Main"),
        target: OutputTargetKind::BroadcastAlpha {
            key_fill: false,
            premultiplied_alpha: false,
        },
    };

    let unlocked_id = OverlayId::new();
    let locked_id = OverlayId::new();
    let mut overlays = BTreeMap::new();
    overlays.insert(
        unlocked_id,
        Overlay {
            id: unlocked_id,
            name: "Alert".to_string(),
            locked: false,
            items: Vec::new(),
        },
    );
    overlays.insert(
        locked_id,
        Overlay {
            id: locked_id,
            name: "Logo".to_string(),
            locked: true,
            items: Vec::new(),
        },
    );

    let t0 = clock.now();
    compositor.set_background(
        BackgroundContent {
            source_path: "bg.mp4".to_string(),
            is_video: true,
            fill_color: ColorRgba::BLACK,
        },
        None,
        t0,
    );
    compositor.set_slide(Slide::with_text("Verse 1"), None, t0);
    compositor.trigger_overlay(unlocked_id, &overlays);
    compositor.trigger_overlay(locked_id, &overlays);
    compositor.audio_active = true;

    clock.advance(MonotonicDuration::from_millis(500));
    let t1 = clock.now();

    // Clear Slide layer -> background & overlays remain active.
    compositor.clear_slide(t1);
    clock.advance(MonotonicDuration::from_millis(500));
    let t2 = clock.now();
    let f2 = compositor.compose_frame(&output, t2, 0, 1, "");
    assert!(f2.slide.is_none());
    assert!(f2.background.is_some());
    assert_eq!(f2.overlays.len(), 2);

    // Clear Overlays -> locked overlay survives.
    compositor.clear_overlays(&overlays);
    let f3 = compositor.compose_frame(&output, t2, 0, 1, "");
    assert_eq!(f3.overlays.len(), 1);
    assert_eq!(f3.overlays[0].id, locked_id);

    // Clear Audio -> visual layers unaffected.
    compositor.clear_audio();
    assert!(!compositor.audio_active);
    assert!(compositor
        .compose_frame(&output, t2, 0, 1, "")
        .background
        .is_some());

    // Clear All -> everything cleared.
    compositor.clear_all(t2);
    clock.advance(MonotonicDuration::from_millis(500));
    let f4 = compositor.compose_frame(&output, clock.now(), 0, 1, "");
    assert!(f4.background.is_none());
    assert!(f4.slide.is_none());
    assert!(f4.overlays.is_empty());
}

#[test]
fn harness_output_lock_live_prepare() {
    let clock = ManualMonotonicClock::new(MonotonicInstant::from_micros(0));
    let mut compositor = LiveCompositor::new();
    let output = OutputConfig {
        id: OutputId::new(),
        name: "Audience".to_string(),
        enabled: true,
        style: OutputStyle::fullscreen_projector("Audience"),
        target: OutputTargetKind::BroadcastAlpha {
            key_fill: false,
            premultiplied_alpha: false,
        },
    };

    compositor.set_slide(Slide::with_text("Frozen Slide 1"), None, clock.now());
    clock.advance(MonotonicDuration::from_millis(400));

    compositor.set_output_lock(true, clock.now());
    assert!(compositor.is_output_locked());

    // Edit/navigate ahead while locked.
    compositor.set_slide(Slide::with_text("Staged Slide 2"), None, clock.now());
    clock.advance(MonotonicDuration::from_millis(400));

    let while_locked = compositor.compose_frame(&output, clock.now(), 0, 2, "");
    match &while_locked
        .slide
        .expect("slide")
        .current
        .expect("current")
        .items[0]
        .kind
    {
        SlideItemKind::RichText(rt) => assert_eq!(rt.text, "Frozen Slide 1"),
        other => panic!("expected RichText, got {other:?}"),
    }

    // Unlock and advance past transition -> Staged Slide 2 goes live.
    compositor.set_output_lock(false, clock.now());
    assert!(!compositor.is_output_locked());
    clock.advance(MonotonicDuration::from_millis(400));

    let after_unlock = compositor.compose_frame(&output, clock.now(), 1, 2, "");
    match &after_unlock
        .slide
        .expect("slide")
        .current
        .expect("current")
        .items[0]
        .kind
    {
        SlideItemKind::RichText(rt) => assert_eq!(rt.text, "Staged Slide 2"),
        other => panic!("expected RichText, got {other:?}"),
    }
}

#[test]
fn harness_vulkan_renderer_and_monitor_identification() {
    let mut renderer = VulkanLiveRenderer::new();
    let monitors = renderer.enumerate_monitors();
    assert!(!monitors.is_empty());
    let (pw, ph) = monitors[0].bounds.physical_size();
    assert!(pw > 0 && ph > 0);

    let mut style = OutputStyle::fullscreen_projector("Stage Check");
    style.width = 320;
    style.height = 180;

    let output = OutputConfig {
        id: OutputId::new(),
        name: "Main Hall".to_string(),
        enabled: true,
        style,
        target: OutputTargetKind::PhysicalDisplay {
            monitor_name: monitors[0].name.clone(),
            bounds: monitors[0].bounds,
            always_on_top: true,
            identify_overlay: true,
        },
    };

    let compositor = LiveCompositor::new();
    let frame = compositor.compose_frame(&output, MonotonicInstant::from_micros(0), 0, 1, "");
    assert_eq!(
        frame.identify_label.as_deref(),
        Some("Main Hall (DISPLAY1 (Primary))")
    );

    let buf = renderer.present(&output, &frame).expect("present");
    // Top-left identify badge draws blue at (40,40) in 1920x1080 -> (7,7) in 320x180.
    let badge_px = buf.pixel(10, 10).expect("badge pixel");
    assert_eq!(badge_px, [37, 99, 235, 255]);

    // Verify SlideLeft, Scale, and Cut transitions.
    let t_start = MonotonicInstant::from_micros(10_000);
    let t_half = MonotonicInstant::from_micros(10_000 + 500_000);
    let dur = MonotonicDuration::from_millis(1000);

    let cut = evaluate_transition(
        &LayerTransition {
            kind: TransitionKind::Cut,
            start: t_start,
            duration: dur,
        },
        t_start,
    );
    assert_eq!(cut.progress, 1.0);

    let slide_left = evaluate_transition(
        &LayerTransition {
            kind: TransitionKind::SlideLeft,
            start: t_start,
            duration: dur,
        },
        t_half,
    );
    assert_eq!(slide_left.incoming_offset_x, 0.5);
    assert_eq!(slide_left.outgoing_offset_x, -0.5);

    let scale = evaluate_transition(
        &LayerTransition {
            kind: TransitionKind::Scale,
            start: t_start,
            duration: dur,
        },
        t_half,
    );
    assert!((scale.incoming_scale - 0.925).abs() < 1e-5);
}
