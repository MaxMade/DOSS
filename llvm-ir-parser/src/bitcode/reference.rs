//! Mutable-shared references using [Interior Mutability](https://doc.rust-lang.org/reference/interior-mutability.html)

use alloc::rc::Rc;
use core::cell::Ref;
use core::cell::RefCell;
use core::cell::RefMut;
use core::fmt::Debug;
use core::fmt::Display;

/// Mutable (shared) reference wrapper.
pub struct Reference<T>(Rc<RefCell<T>>)
where
    T: Sized;

impl<T> Reference<T>
where
    T: Sized,
{
    /// Create a new reference from owned `T`.
    ///
    /// * `t`: Owned `T`.
    pub fn new(t: T) -> Self {
        Reference(Rc::new(RefCell::new(t)))
    }

    /// Immutably borrows the wrapped value.
    ///
    /// The borrow lasts until the returned Ref exits scope. Multiple immutable borrows can be taken out at the same time.
    ///
    /// # Panics
    /// Panics if the value is currently mutably borrowed.
    pub fn as_ref(&self) -> Ref<T> {
        self.0.borrow()
    }

    /// Mutably borrows the wrapped value.
    ///
    /// The borrow lasts until the returned RefMut or all RefMuts derived from it exit scope. The value cannot be borrowed while this borrow is active.
    ///
    /// # Panics
    /// Panics if the value is currently borrowed.
    pub fn as_mut(&self) -> RefMut<T> {
        self.0.borrow_mut()
    }

    /// Get pointer to embedded `T`.
    pub fn as_ptr(&self) -> *mut T {
        self.0.as_ptr()
    }

    /// Returns the inner value, if the Rc has exactly one strong reference.
    ///
    /// Otherwise, an Err is returned with the same Rc that was passed in.
    /// This will succeed even if there are outstanding weak references.
    pub fn try_unwrap(this: Self) -> Result<T, Self> {
        match Rc::try_unwrap(this.0) {
            Ok(t) => return Ok(t.into_inner()),
            Err(t) => return Err(Reference(t)),
        }
    }
}

impl<T: Display> Display for Reference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.as_ref())
    }
}

impl<T: Debug> Debug for Reference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:?}", self.as_ref())
    }
}

impl<T: PartialEq> PartialEq for Reference<T> {
    fn eq(&self, other: &Self) -> bool {
        self.as_ref().eq(&other.as_ref())
    }
}

impl<T: Eq> Eq for Reference<T> {
    fn assert_receiver_is_total_eq(&self) {}
}

impl<T: PartialOrd> PartialOrd for Reference<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.as_ref().partial_cmp(&other.as_ref())
    }
}

impl<T: Ord> Ord for Reference<T> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.as_ref().cmp(&other.as_ref())
    }
}

impl<T> Clone for Reference<T> {
    fn clone(&self) -> Self {
        Reference(self.0.clone())
    }
}
