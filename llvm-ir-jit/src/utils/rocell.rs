//! Owned non-mutable cell: Read-only cell.
//!
//! Yes - it seems weird. The core idea behind owned non-mutable cells is about providing
//! documentation for unsafe blocks. The JIT compiler make use of *pointers* to owned values.
//! [`ReadOnlyCell`]s ensure that all pointer aliasing rules of Rust are still valid.

use core::ops::Deref;

/// Read-only Cell
pub struct ReadOnlyCell<T>(T);

impl<T> ReadOnlyCell<T> {
    /// Create a new [`ReadOnlyCell`].
    pub fn new(t: T) -> Self {
        Self(t)
    }
}

impl<T> Deref for ReadOnlyCell<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
