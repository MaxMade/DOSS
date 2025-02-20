//! Abstraction of an address.

use core::marker::PhantomData;

/// Abstraction of an address.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address<T> {
    addr: u64,
    phantom: PhantomData<T>,
}

impl<T> Address<T> {
    /// Calculates the distance between two pointers within the same allocation. The returned value is in units of `bytes`
    pub fn byte_offset_from(&self, other: Self) -> isize {
        self.addr as isize - other.addr as isize
    }
}

impl<T> Clone for Address<T> {
    fn clone(&self) -> Self {
        Self {
            addr: self.addr,
            phantom: PhantomData,
        }
    }
}

impl<T> Copy for Address<T> {}

impl<T> From<*const T> for Address<T> {
    fn from(value: *const T) -> Self {
        Self {
            addr: value as u64,
            phantom: PhantomData,
        }
    }
}

impl<T> From<*mut T> for Address<T> {
    fn from(value: *mut T) -> Self {
        Self {
            addr: value as u64,
            phantom: PhantomData,
        }
    }
}

impl<T> Into<*const T> for Address<T> {
    fn into(self) -> *const T {
        self.addr as _
    }
}

impl<T> Into<*mut T> for Address<T> {
    fn into(self) -> *mut T {
        self.addr as _
    }
}
