//! Abstraction of an address.

use core::{fmt::Pointer, ptr::NonNull};

/// Abstraction of an address.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Address<T>(*const T);

impl<T> Address<T> {
    /// Calculates the distance between two pointers within the same allocation. The returned value is in units of `bytes`
    pub fn byte_offset_from(&self, other: Self) -> isize {
        unsafe { self.0.byte_offset_from(other.0) }
    }

    /// Calculates the offset from a pointer in bytes.
    pub const fn byte_add(self, count: usize) -> Address<T> {
        unsafe { Self(self.0.byte_add(count)) }
    }

    /// Creates a new [`Address`].
    pub const fn new(ptr: *const T) -> Address<T> {
        Self(ptr as _)
    }

    /// Creates a new [`Address`].
    pub const fn new_mut(ptr: *mut T) -> Address<T> {
        Self(ptr as _)
    }

    /// Acquires the underlying `*mut` pointer.
    pub const fn as_ptr(self) -> *mut T {
        self.0 as _
    }
}

impl<T> Pointer for Address<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:p}", self.0)
    }
}

impl<T> Clone for Address<T> {
    fn clone(&self) -> Self {
        Self(self.0)
    }
}

impl<T> Copy for Address<T> {}

impl<T> From<NonNull<T>> for Address<T> {
    fn from(value: NonNull<T>) -> Self {
        Self(value.as_ptr())
    }
}

impl<T> From<*const T> for Address<T> {
    fn from(value: *const T) -> Self {
        Self(value)
    }
}

impl<T> From<*mut T> for Address<T> {
    fn from(value: *mut T) -> Self {
        Self(value as _)
    }
}

impl<T> Into<*const T> for Address<T> {
    fn into(self) -> *const T {
        self.0
    }
}

impl<T> Into<*mut T> for Address<T> {
    fn into(self) -> *mut T {
        self.0 as _
    }
}

impl<T> TryInto<NonNull<T>> for Address<T> {
    type Error = ();

    fn try_into(self) -> Result<NonNull<T>, Self::Error> {
        match NonNull::new(self.into()) {
            Some(ptr) => Ok(ptr),
            None => Err(()),
        }
    }
}

unsafe impl<T> Send for Address<T> {}
unsafe impl<T> Sync for Address<T> {}
