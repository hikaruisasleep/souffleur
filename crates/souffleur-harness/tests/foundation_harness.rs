//! Real-runtime userspace harnesses for Phase 0 (`foundation-workspace`).
//!
//! No mocked unit tests: every harness exercises real runtime instances, real serialization,
//! and untrusted-input boundaries.

use std::io::Cursor;
use std::sync::Arc;

use souffleur_app::AppRuntime;
use souffleur_control::{
    ControlError, ControlSurface, LocalTransportDispatcher, QueryResponse, TransportResponse,
    MAX_TRANSPORT_LINE_BYTES, PROTOCOL_VERSION,
};
use souffleur_core::clock::{
    transition_progress, ManualMonotonicClock, MonotonicClock, MonotonicDuration, MonotonicInstant,
    SystemMonotonicClock,
};
use souffleur_core::i18n::{
    LocaleDictionary, LogicalAlignment, LogicalInsets, PhysicalAlignment, TextDirection,
};

#[test]
fn harness_control_surface_and_ndjson_transport() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(
        1_000,
    )));
    let runtime = AppRuntime::new(clock.clone());

    let arabic_json = r#"{
        "metadata": { "code": "ar", "name": "Arabic", "direction": "rtl" },
        "strings": { "workspace.show": "العرض" }
    }"#;
    let arabic = LocaleDictionary::from_json(arabic_json).expect("valid arabic locale JSON");
    runtime.register_locale(arabic);

    clock.advance(MonotonicDuration::from_millis(250));

    let ndjson_requests = [
        r#"{"id":"1","op":"query","body":{"type":"get_schema_catalog"}}"#,
        r#"{"id":"2","op":"command","body":{"type":"ping"}}"#,
        r#"{"id":"3","op":"command","body":{"type":"next_slide"}}"#,
        r#"{"id":"4","op":"command","body":{"type":"set_output_lock","payload":{"locked":true}}}"#,
        r#"{"id":"5","op":"command","body":{"type":"send_stage_message","payload":{"text":"Cue bridge","flash":true}}}"#,
        r#"{"id":"6","op":"command","body":{"type":"clear_layer","payload":{"layer":"slide"}}}"#,
        r#"{"id":"7","op":"command","body":{"type":"set_locale","payload":{"locale_code":"ar"}}}"#,
        r#"{"id":"8","op":"query","body":{"type":"get_status"}}"#,
        r#"{"id":"9","op":"query","body":{"type":"get_live_state"}}"#,
        r#"{"id":"10","op":"poll_events","body":{"after_seq":0}}"#,
    ];

    let lines = ndjson_requests.join("\n");

    let mut out_buf = Vec::new();
    let handled = LocalTransportDispatcher::serve_ndjson(
        &runtime,
        Cursor::new(lines.as_bytes()),
        &mut out_buf,
    )
    .expect("serve_ndjson succeeds");
    assert_eq!(handled, 10);

    let responses: Vec<TransportResponse> = String::from_utf8(out_buf)
        .expect("utf8 output")
        .lines()
        .map(|l| serde_json::from_str(l).expect("valid response JSON"))
        .collect();
    assert_eq!(responses.len(), 10);
    for resp in &responses {
        assert!(resp.ok, "request {} failed: {:?}", resp.id, resp.error);
    }

    let catalog: QueryResponse =
        serde_json::from_value(responses[0].result.clone().expect("catalog result"))
            .expect("QueryResponse");
    match catalog {
        QueryResponse::SchemaCatalog(cat) => {
            assert_eq!(cat.protocol_version, PROTOCOL_VERSION);
            assert!(cat.operations.len() >= 20);
        }
        other => panic!("unexpected catalog response: {other:?}"),
    }

    let status: QueryResponse =
        serde_json::from_value(responses[7].result.clone().expect("status result"))
            .expect("QueryResponse");
    match status {
        QueryResponse::Status(s) => {
            assert_eq!(s.active_locale, "ar");
            assert_eq!(s.text_direction, TextDirection::Rtl);
            assert!(s.output_locked);
            assert_eq!(s.uptime_micros, 250_000);
            assert_eq!(s.event_count, 6);
        }
        other => panic!("unexpected status response: {other:?}"),
    }

    let live: QueryResponse =
        serde_json::from_value(responses[8].result.clone().expect("live result"))
            .expect("QueryResponse");
    match live {
        QueryResponse::LiveState(l) => {
            assert!(l.output_locked);
            assert!(!l.slide.active);
            assert_eq!(l.current_slide_index, None);
            assert_eq!(
                l.stage_message.as_ref().map(|m| m.text.as_str()),
                Some("Cue bridge")
            );
        }
        other => panic!("unexpected live state response: {other:?}"),
    }

    // Verify Arabic translation + en-US fallback for missing keys.
    assert_eq!(runtime.translate("workspace.show"), "العرض");
    assert_eq!(runtime.translate("layer.clear_all"), "Clear All");

    // Verify events are strictly monotonic.
    let events: Vec<souffleur_control::EventEnvelope> =
        serde_json::from_value(responses[9].result.clone().expect("events result"))
            .expect("event list");
    assert_eq!(events.len(), 6);
    assert_eq!(events[0].seq, 1);
    assert_eq!(events[5].seq, 6);
}

#[test]
fn harness_clock_and_i18n_rtl_primitives() {
    let sys_clock = SystemMonotonicClock::new();
    let t1 = sys_clock.now();
    let t2 = sys_clock.now();
    assert!(t2 >= t1);

    let start = MonotonicInstant::from_micros(10_000);
    let dur = MonotonicDuration::from_millis(1_000);
    assert_eq!(transition_progress(start, start, dur), 0.0);
    assert_eq!(
        transition_progress(MonotonicInstant::from_micros(10_000 + 250_000), start, dur),
        0.25
    );
    assert_eq!(
        transition_progress(MonotonicInstant::from_micros(10_000 + 500_000), start, dur),
        0.5
    );
    assert_eq!(
        transition_progress(
            MonotonicInstant::from_micros(10_000 + 2_000_000),
            start,
            dur
        ),
        1.0
    );
    assert_eq!(
        transition_progress(start, start, MonotonicDuration::from_micros(0)),
        1.0
    );

    assert_eq!(
        LogicalAlignment::Start.resolve(TextDirection::Ltr),
        PhysicalAlignment::Left
    );
    assert_eq!(
        LogicalAlignment::Start.resolve(TextDirection::Rtl),
        PhysicalAlignment::Right
    );
    assert_eq!(
        LogicalAlignment::End.resolve(TextDirection::Rtl),
        PhysicalAlignment::Left
    );

    let insets = LogicalInsets {
        start: 12.0,
        end: 24.0,
        top: 4.0,
        bottom: 8.0,
    };
    assert_eq!(insets.resolve_horizontal(TextDirection::Ltr), (12.0, 24.0));
    assert_eq!(insets.resolve_horizontal(TextDirection::Rtl), (24.0, 12.0));
}

#[test]
fn harness_untrusted_input_fuzz_pass() {
    let clock = Arc::new(ManualMonotonicClock::new(MonotonicInstant::from_micros(0)));
    let runtime = AppRuntime::new(clock);

    let oversized = format!(
        r#"{{"id":"big","op":"command","body":{{"type":"send_stage_message","payload":{{"text":"{}","flash":false}}}}}}"#,
        "a".repeat(MAX_TRANSPORT_LINE_BYTES + 128)
    );

    let fuzz_lines = [
        "",
        "   \t  ",
        "{not json",
        "[]",
        r#"{"id":"x","op":"unknown_op","body":{}}"#,
        r#"{"id":"y","op":"command","body":{"type":"jump_to_slide","payload":{"slide_index":"not_a_number"}}}"#,
        r#"{"id":"z","op":"command","body":{"type":"send_stage_message","payload":{"text":"   ","flash":true}}}"#,
        r#"{"id":"loc","op":"command","body":{"type":"set_locale","payload":{"locale_code":"xx-MISSING"}}}"#,
        &oversized,
    ];

    for line in fuzz_lines {
        let out = LocalTransportDispatcher::handle_line(&runtime, line);
        let resp: TransportResponse = serde_json::from_str(&out).expect("valid error envelope");
        assert!(!resp.ok, "untrusted input unexpectedly succeeded: {line}");
        assert!(resp.error.is_some());
    }

    // Verify Undo returns InvalidState cleanly when history is empty.
    let err = runtime
        .execute(souffleur_control::Command::Undo)
        .expect_err("undo on empty history returns InvalidState");
    assert!(matches!(err, ControlError::InvalidState(_)));

    // Untrusted locale JSON inputs must fail without panicking.
    assert!(LocaleDictionary::from_json("{bad").is_err());
    assert!(LocaleDictionary::from_json(
        r#"{"metadata":{"code":"   ","name":"Blank","direction":"ltr"},"strings":{}}"#
    )
    .is_err());
}

#[cfg(not(debug_assertions))]
#[test]
fn harness_release_invariant_fallback() {
    use souffleur_core::invariants::{invariant_violation_count, reset_invariant_violation_count};

    reset_invariant_violation_count();
    let start = MonotonicInstant::from_micros(50_000);
    let backwards = MonotonicInstant::from_micros(10_000);
    let progress = transition_progress(backwards, start, MonotonicDuration::from_millis(500));
    assert_eq!(progress, 0.0);
    assert_eq!(invariant_violation_count(), 1);
}
