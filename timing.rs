//! Shared helpers for the daily solutions.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Every timing taken by `timed` since the last `take_timings`.
static TIMINGS: Mutex<Vec<(String, Duration)>> = Mutex::new(Vec::new());
/// When true, `timed` records without printing.
static QUIET: AtomicBool = AtomicBool::new(false);

/// Runs `f`, prints how long it took under `label`, and returns its result.
/// The timing is also recorded for `take_timings`.
///
/// ```ignore
/// let answer = timed("Part one", || part_one(&input));
/// ```
pub fn timed<T>(label: &str, f: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = f();
    let elapsed = start.elapsed();
    if !QUIET.load(Ordering::Relaxed) {
        println!("{label} took {elapsed:?}");
    }
    TIMINGS.lock().unwrap().push((label.to_string(), elapsed));
    result
}

/// Stops (or restarts) `timed` printing each timing as it happens.
pub fn set_quiet(quiet: bool) {
    QUIET.store(quiet, Ordering::Relaxed);
}

/// Returns the timings recorded so far, in order, and clears the list.
pub fn take_timings() -> Vec<(String, Duration)> {
    std::mem::take(&mut *TIMINGS.lock().unwrap())
}
