//! Callbacks for Just-in-Time compiler

use core::ffi::c_void;
use core::fmt::Display;
use core::fmt::LowerHex;
use core::fmt::UpperHex;
use core::iter::Step;
use core::ops::RangeInclusive;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

use crate::utils::addr::Address;

static EPOCH: AtomicUsize = AtomicUsize::new(0);

/// Abstraction of the [`Epoch`] for reclamation.
#[derive(Debug, Clone, Copy, PartialOrd, Ord, PartialEq, Eq, Hash)]
pub struct Epoch(usize);

impl Epoch {
    /// Get current [`Epoch`].
    pub fn current() -> Self {
        Self(EPOCH.load(AtomicOrdering::Relaxed))
    }

    /// Advance and return the prior [`Epoch`].
    pub fn advance() -> Epoch {
        Epoch(EPOCH.fetch_add(1, AtomicOrdering::Relaxed))
    }

    /// Get raw underlying counter.
    pub const fn raw(&self) -> usize {
        self.0
    }

    /// Create [`Epoch from raw value`].
    pub unsafe fn from_raw(raw: usize) -> Epoch {
        Self(raw)
    }
}

impl Display for Epoch {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Epoch@{}", self.0)
    }
}

/// Unique Thread ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TID(u32);

impl TID {
    /// Create a new [`TID`].
    pub fn new(raw: u32) -> Self {
        Self(raw)
    }

    /// Get raw underlying ID.
    pub const fn raw(&self) -> u32 {
        self.0
    }
}

impl Display for TID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl LowerHex for TID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        LowerHex::fmt(&self.0, f)
    }
}

impl UpperHex for TID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        UpperHex::fmt(&self.0, f)
    }
}

impl Step for TID {
    fn steps_between(start: &Self, end: &Self) -> (usize, Option<usize>) {
        match end.0.checked_sub(start.0) {
            Some(between) => (between as _, Some(between as _)),
            None => (0, None),
        }
    }

    fn forward_checked(start: Self, count: usize) -> Option<Self> {
        Some(TID(start.0.checked_add(count as _)?))
    }

    fn backward_checked(start: Self, count: usize) -> Option<Self> {
        Some(TID(start.0.checked_sub(count as _)?))
    }

    fn forward_overflowing(start: Self, count: usize) -> (Self, bool) {
        let (value, overflow) = start.0.overflowing_add(count as _);
        (Self(value), overflow)
    }

    fn backward_overflowing(start: Self, count: usize) -> (Self, bool) {
        let (value, overflow) = start.0.overflowing_add(count as _);
        (Self(value), overflow)
    }
}

/// Callbacks for Just-in-Time compiler
pub trait Callbacks {
    /// Gets thread ID.
    fn get_tid() -> TID;

    /// Get valid [`TID`] range.
    fn tid_range() -> RangeInclusive<TID>;

    /// Outputs the character `c`, cast to an [`u8`].
    fn putchar(c: char);

    /// Changes preemption mask and returns its prior state.
    fn mask_preemption(block: bool) -> bool;

    /// Checks if currently preemptable.
    fn preemptable() -> bool {
        let blocked = Self::mask_preemption(true);
        Self::mask_preemption(blocked);
        !blocked
    }

    /// Creates a new thread.
    fn create_thread(f: extern "C" fn());

    /// Allocates `size` bytes and returns a pointer to the allocated memory.
    ///
    /// On error, [`malloc`](Callbacks::malloc) return `None`.
    fn malloc(size: usize) -> Option<Address<c_void>>;

    /// Frees the memory space pointed to by `ptr`, which must have been returned by a previous call to [`malloc`](Callbacks::malloc).
    unsafe fn free(ptr: Address<c_void>);

    /// Copies from `src` to `dst` across mapping boundaries. If `dst` is currently mapped read-only
    /// or executable, [`mmemcpy`](Callbacks::mmemcpy) must not fail.
    ///
    /// # Panics
    /// If the underlying lengths of `dst` and `src` do not match, this function shall [`panic`].
    unsafe fn mmemcpy(dst: &mut [u8], src: &[u8]);

    /// Stops the world and pause all forms of concurrency.
    fn stop_the_world();

    /// Resumes the world and restart all forms of concurrency.
    fn resume_the_world();

    /// Try to update the thread-specific epoch.
    fn try_update_epoch();

    /// Get the oldest *active* [`Epoch`] of all threads.
    fn oldest_epoch() -> Epoch;

    /// Recieves initial memory pool for bootstrapping.
    unsafe fn initial_pool() -> (Address<c_void>, usize);

    /// Recieves initial memory pool for read-only memory.
    unsafe fn initial_pool_read_only() -> (Address<c_void>, usize);

    /// Recieves initial memory pool for read-write memory.
    unsafe fn initial_pool_read_write() -> (Address<c_void>, usize);

    /// Recieves initial memory pool for read-execute memory.
    unsafe fn initial_pool_read_execute() -> (Address<c_void>, usize);
}
