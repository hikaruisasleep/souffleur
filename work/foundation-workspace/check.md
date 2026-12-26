pass

Phase 0 (`foundation-workspace`) passed all verification gates on Windows (`rustc 1.87.0`):

- `cargo fmt --check`: passed
- `cargo clippy --all-targets --all-features -- -D warnings`: passed (0 warnings)
- `cargo build` and `cargo build --release`: passed
- `cargo test` (debug): 3/3 real-runtime harnesses passed (`harness_control_surface_and_ndjson_transport`, `harness_clock_and_i18n_rtl_primitives`, `harness_untrusted_input_fuzz_pass`)
- `cargo test --release`: 4/4 real-runtime harnesses passed (including `harness_release_invariant_fallback` verifying release-mode fallback and violation counting)
- `python -I _tools/links.py`: 0 broken links
