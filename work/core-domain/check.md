pass

Phase 1 (`core-domain`) passed all verification gates on Windows (`rustc 1.87.0`):

- `cargo fmt --check`: passed
- `cargo clippy --all-targets --all-features -- -D warnings`: passed (0 warnings)
- `cargo build` and `cargo build --release`: passed
- `cargo test` (debug): 5/5 `domain_harness` + 3/3 `foundation_harness` passed
- `cargo test --release`: 5/5 `domain_harness` + 4/4 `foundation_harness` passed
- `python -I _tools/links.py`: 0 broken links
