//! Adaptiver Counter to determine elapsed time logically

use core::fmt::Display;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

/// [`Strategy`] to update [`AdaptiverCounter`].
#[derive(Debug)]
pub enum Strategy {
    /// Upate: `value = value + increment`.
    Increment(usize),
    /// Upate: `value = value * factor`.
    Factor(usize),
    /// Upate: `value = value * value`.
    Quadratic,
    /// Upate: `value = value * value * value`.
    Cubic,
}

impl Display for Strategy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Strategy::Increment(value) => write!(f, "Increment (+{})", value),
            Strategy::Factor(value) => write!(f, "Factor (*{})", value),
            Strategy::Quadratic => write!(f, "Quadratic"),
            Strategy::Cubic => write!(f, "Cubic"),
        }
    }
}

/// Adaptiver Counter
#[derive(Debug)]
pub struct AdaptiverCounter<const MIN: usize, const MAX: usize> {
    counter: AtomicUsize,
    interval: AtomicUsize,
    strategy: Strategy,
}

impl<const MIN: usize, const MAX: usize> AdaptiverCounter<MIN, MAX> {
    /// Create a new [`AdaptiverCounter`].
    pub fn new(strategy: Strategy) -> Self {
        if MIN == 0 {
            panic!("Invalid minimal interval: {}", MIN);
        }

        Self {
            counter: AtomicUsize::new(0),
            interval: AtomicUsize::new(MIN),
            strategy,
        }
    }

    /// Increase [`AdaptiverCounter`] and check if period elapsed.
    pub fn tick(&self, success: bool) -> bool {
        // Fetch current value.
        let counter = self.counter.fetch_add(1, AtomicOrdering::Relaxed);
        let interval = self.interval.load(AtomicOrdering::Relaxed);

        // Check if elapsed
        if counter % interval == 0 {
            return true;
        }

        // Early out: if last iteration was successfull
        if success {
            return false;
        }

        // Update interval if necessary
        let _ = self.interval.fetch_update(
            AtomicOrdering::Relaxed,
            AtomicOrdering::Relaxed,
            |interval| match self.strategy {
                Strategy::Increment(value) => Some(interval + value),
                Strategy::Factor(value) => Some(interval * value),
                Strategy::Quadratic => Some(interval * interval),
                Strategy::Cubic => Some(interval * interval * interval),
            },
        );

        false
    }

    /// Reset the [`AdaptiverCounter`] to its default value.
    pub fn reset(&self) {
        self.counter.store(0, AtomicOrdering::Relaxed);
        self.interval.store(MIN, AtomicOrdering::Relaxed);
    }
}
