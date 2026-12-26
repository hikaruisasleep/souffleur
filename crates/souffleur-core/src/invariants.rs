//! Runtime invariant helpers following "write asserts, not tests".
//!
//! In debug builds, [`invariant!`] panics immediately at the bad state transition.
//! In release builds, it records the violation, logs to `stderr`, and runs an
//! explicit safe fallback so active audience and stage outputs do not crash.

use std::sync::atomic::{AtomicU64, Ordering};

static INVARIANT_VIOLATIONS: AtomicU64 = AtomicU64::new(0);

/// Records a runtime invariant violation in release builds and writes a diagnostic line to `stderr`.
pub fn record_invariant_violation(file: &str, line: u32, condition: &str, message: &str) {
    let count = INVARIANT_VIOLATIONS.fetch_add(1, Ordering::Relaxed) + 1;
    eprintln!("[souffleur::invariant #{count}] {file}:{line} failed `{condition}`: {message}");
}

/// Returns the cumulative count of invariant violations recorded in this process.
pub fn invariant_violation_count() -> u64 {
    INVARIANT_VIOLATIONS.load(Ordering::Relaxed)
}

/// Resets the invariant violation counter. Intended for verification harnesses.
pub fn reset_invariant_violation_count() {
    INVARIANT_VIOLATIONS.store(0, Ordering::Relaxed);
}

/// Enforces an internal runtime invariant.
///
/// - With `else { ... }`: panics in debug builds; in release builds, logs, increments
///   the violation counter, and evaluates the fallback block.
/// - Without `else`: returns `bool` (`true` if satisfied; panics in debug; logs and
///   returns `false` in release).
#[macro_export]
macro_rules! invariant {
    ($cond:expr, else $fallback:block, $($arg:tt)+) => {{
        if !($cond) {
            let msg = format!($($arg)+);
            if cfg!(debug_assertions) {
                panic!("invariant `{}` failed: {}", stringify!($cond), msg);
            } else {
                $crate::invariants::record_invariant_violation(
                    file!(),
                    line!(),
                    stringify!($cond),
                    &msg,
                );
                $fallback
            }
        }
    }};
    ($cond:expr, $($arg:tt)+) => {{
        if ($cond) {
            true
        } else {
            let msg = format!($($arg)+);
            if cfg!(debug_assertions) {
                panic!("invariant `{}` failed: {}", stringify!($cond), msg);
            } else {
                $crate::invariants::record_invariant_violation(
                    file!(),
                    line!(),
                    stringify!($cond),
                    &msg,
                );
                false
            }
        }
    }};
}

/// Unrecoverable invariant reserved strictly for startup or unrecoverable data-corruption boundaries.
/// Panics in both debug and release builds.
#[macro_export]
macro_rules! fatal_invariant {
    ($cond:expr, $($arg:tt)+) => {{
        if !($cond) {
            panic!("fatal invariant `{}` failed: {}", stringify!($cond), format!($($arg)+));
        }
    }};
}
