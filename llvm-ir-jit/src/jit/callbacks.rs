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

/// Data can be read.
pub const PROT_READ: i32 = 1 << 0;

/// Data can be written.
pub const PROT_WRITE: i32 = 1 << 1;

/// Data can be executed.
pub const PROT_EXEC: i32 = 1 << 2;

/// Data cannot be accessed.
pub const PROT_NONE: i32 = 0;

/// Callbacks for Just-in-Time compiler
pub trait Callbacks {
    /// Gets thread ID.
    fn get_tid() -> TID;

    /// Output the character `c`, cast to an [`u8`].
    fn putchar(c: char);

    /// Allocates `size` bytes and returns a pointer to the allocated memory.
    ///
    /// On error, [`malloc`](Callbacks::malloc) return `None`.
    fn malloc(size: usize) -> Option<Address<c_void>>;

    /// Frees the memory space pointed to by `ptr`, which must have been returned by a previous call to [`malloc`](Callbacks::malloc).
    unsafe fn free(ptr: Address<c_void>);

    /// Changes the access protections to be that specified by `prot` for those whole pages
    /// containing any part of the address space of the process starting at address `addr` and
    /// continuing for `len` bytes.
    unsafe fn mprotect(
        addr: Address<c_void>,
        len: usize,
        prot: i32,
    ) -> Result<Address<c_void>, Address<c_void>>;

    /// Copy from `src` to `dst` across mapping boundaries. If `dst` is currently mapped read-only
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
}
