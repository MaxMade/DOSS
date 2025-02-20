//! Abstraction of an address.

use core::{marker::PhantomData, ptr::NonNull};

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

    /// Calculates the offset from a pointer in bytes.
    pub const fn byte_add(self, count: usize) -> Address<T> {
        let mut ret = self;
        ret.addr += count as u64;
        ret
    }

    /// Creates a new [`Address`].
    pub fn new(ptr: *mut T) -> Address<T> {
        Self::from(ptr)
    }

    /// Acquires the underlying `*mut` pointer.
    pub const fn as_ptr(self) -> *mut T {
        self.addr as _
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

impl<T> From<NonNull<T>> for Address<T> {
    fn from(value: NonNull<T>) -> Self {
        Self {
            addr: value.as_ptr() as u64,
            phantom: PhantomData,
        }
    }
}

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

impl<T> TryInto<NonNull<T>> for Address<T> {
    type Error = ();

    fn try_into(self) -> Result<NonNull<T>, Self::Error> {
        match NonNull::new(self.into()) {
            Some(ptr) => Ok(ptr),
            None => Err(()),
        }
    }
}
