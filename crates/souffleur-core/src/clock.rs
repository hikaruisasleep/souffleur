//! Shared monotonic clock abstraction for cross-output transition and timer synchronization.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::invariant;

/// Monotonic timestamp in microseconds relative to a clock epoch.
#[derive(
    Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct MonotonicInstant(u64);

impl MonotonicInstant {
    /// Creates an instant from a microsecond count.
    pub const fn from_micros(micros: u64) -> Self {
        Self(micros)
    }

    /// Returns the raw microsecond count.
    pub const fn as_micros(self) -> u64 {
        self.0
    }

    /// Returns the elapsed duration since `earlier`, saturating at zero.
    pub const fn saturating_duration_since(self, earlier: Self) -> MonotonicDuration {
        MonotonicDuration(self.0.saturating_sub(earlier.0))
    }

    /// Advances the instant by `duration`, returning `None` on `u64` overflow.
    pub const fn checked_add(self, duration: MonotonicDuration) -> Option<Self> {
        match self.0.checked_add(duration.0) {
            Some(v) => Some(Self(v)),
            None => None,
        }
    }
}

/// Monotonic duration in microseconds.
#[derive(
    Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub struct MonotonicDuration(u64);

impl MonotonicDuration {
    /// Creates a duration from microseconds.
    pub const fn from_micros(micros: u64) -> Self {
        Self(micros)
    }

    /// Creates a duration from milliseconds.
    pub const fn from_millis(millis: u64) -> Self {
        Self(millis.saturating_mul(1_000))
    }

    /// Creates a duration from whole seconds.
    pub const fn from_secs(secs: u64) -> Self {
        Self(secs.saturating_mul(1_000_000))
    }

    /// Returns the duration in microseconds.
    pub const fn as_micros(self) -> u64 {
        self.0
    }

    /// Returns the duration in milliseconds as `f64`.
    pub fn as_millis_f64(self) -> f64 {
        self.0 as f64 / 1_000.0
    }
}

/// Computes normalized transition progress in `[0.0, 1.0]` synchronized to the monotonic clock.
///
/// Zero-duration transitions complete immediately (`1.0`). Backwards timestamps trip a debug
/// invariant and safely fall back to `0.0` in release builds.
pub fn transition_progress(
    now: MonotonicInstant,
    start: MonotonicInstant,
    duration: MonotonicDuration,
) -> f32 {
    if duration.as_micros() == 0 {
        return 1.0;
    }
    invariant!(
        now >= start,
        else { return 0.0; },
        "transition_progress received backwards timestamp: now={} < start={}",
        now.as_micros(),
        start.as_micros()
    );
    let elapsed = now.saturating_duration_since(start).as_micros() as f64;
    let total = duration.as_micros() as f64;
    (elapsed / total).clamp(0.0, 1.0) as f32
}

/// Thread-safe monotonic clock source.
pub trait MonotonicClock: Send + Sync {
    /// Returns the current monotonic instant.
    fn now(&self) -> MonotonicInstant;
}

/// Production monotonic clock backed by `std::time::Instant`.
#[derive(Debug)]
pub struct SystemMonotonicClock {
    origin: Instant,
}

impl SystemMonotonicClock {
    /// Anchors a new system monotonic clock at the current instant.
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemMonotonicClock {
    fn default() -> Self {
        Self::new()
    }
}

impl MonotonicClock for SystemMonotonicClock {
    fn now(&self) -> MonotonicInstant {
        let elapsed = self.origin.elapsed().as_micros();
        let clamped = u64::try_from(elapsed).unwrap_or(u64::MAX);
        MonotonicInstant::from_micros(clamped)
    }
}

/// Deterministic monotonic clock for headless harnesses and synchronized simulation.
#[derive(Debug)]
pub struct ManualMonotonicClock {
    micros: AtomicU64,
}

impl ManualMonotonicClock {
    /// Creates a manual clock starting at `start`.
    pub fn new(start: MonotonicInstant) -> Self {
        Self {
            micros: AtomicU64::new(start.as_micros()),
        }
    }

    /// Advances the clock by `delta` microseconds.
    pub fn advance(&self, delta: MonotonicDuration) -> MonotonicInstant {
        let prev = self.micros.fetch_add(delta.as_micros(), Ordering::SeqCst);
        MonotonicInstant::from_micros(prev.saturating_add(delta.as_micros()))
    }

    /// Sets the clock to `instant`, enforcing monotonicity in debug builds and clamping in release.
    pub fn set(&self, instant: MonotonicInstant) {
        let current = self.micros.load(Ordering::SeqCst);
        invariant!(
            instant.as_micros() >= current,
            else {
                return;
            },
            "ManualMonotonicClock::set moved backwards: {} < {}",
            instant.as_micros(),
            current
        );
        self.micros.store(instant.as_micros(), Ordering::SeqCst);
    }
}

impl MonotonicClock for ManualMonotonicClock {
    fn now(&self) -> MonotonicInstant {
        MonotonicInstant::from_micros(self.micros.load(Ordering::SeqCst))
    }
}
