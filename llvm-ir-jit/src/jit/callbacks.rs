//! Callbacks for Just-in-Time compiler

use core::ffi::c_void;

use crate::utils::addr::Address;

/// Unique Thread ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TID(u32);

impl TID {
    /// Invalid  [`TID`].
    pub const INVALID: Self = Self(u32::MAX);

    /// Create a new [`TID`].
    ///
    /// # Panics
    /// If `u32::MAX` is passed, this function will [`panic`].
    pub fn new(raw: u32) -> Self {
        if raw == u32::MAX {
            panic!("Thread ID {} exeeded maximum value of {}", raw, u32::MAX);
        }

        Self(raw)
    }

    /// Get raw underlying ID.
    pub const fn raw(&self) -> u32 {
        self.0
    }

    /// Check if [`TID`] is valid.
    pub const fn is_valid(&self) -> bool {
        self.0 == u32::MAX
    }
}

/// Callbacks for Just-in-Time compiler
pub trait Callbacks {
    /// Gets thread ID.
    fn get_tid() -> Option<TID>;

    /// Outputs the character `c`, cast to an [`u8`].
    fn putchar(c: char);

    /// Changes preemption mask and returns its prior state.
    fn mask_preemption(enable: bool) -> bool;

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

    /// Recieves initial memory pool for bootstrapping.
    unsafe fn initial_pool() -> (Address<c_void>, usize);

    /// Recieves initial memory pool for read-only memory.
    unsafe fn initial_pool_read_only() -> (Address<c_void>, usize);

    /// Recieves initial memory pool for read-write memory.
    unsafe fn initial_pool_read_write() -> (Address<c_void>, usize);

    /// Recieves initial memory pool for read-execute memory.
    unsafe fn initial_pool_read_execute() -> (Address<c_void>, usize);
}
