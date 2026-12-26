pass

Phase 4 (`live-compositor-vulkan`) passed all verification gates on Windows (`rustc 1.87.0`):

- `cargo fmt --check`: passed
- `cargo clippy --all-targets --all-features -- -D warnings`: passed (0 warnings, covering both `vulkan` and `d3d12` features)
- `cargo build` and `cargo build --release`: passed
- `cargo test` (debug): 4/4 `compositor_harness` + 4/4 `ui_harness` + 5/5 `storage_harness` + 5/5 `domain_harness` + 3/3 `foundation_harness` passed
- `cargo test --release`: 4/4 `compositor_harness` + 4/4 `ui_harness` + 5/5 `storage_harness` + 5/5 `domain_harness` + 4/4 `foundation_harness` passed
- `python -I _tools/links.py`: 0 broken links
