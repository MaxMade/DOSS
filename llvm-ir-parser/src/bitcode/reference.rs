//! Shared references.

use alloc::rc::Rc;
use core::borrow::Borrow;
use core::fmt::Debug;
use core::fmt::Display;
use core::fmt::Pointer;
use core::hash::Hash;
use core::ops::Deref;

/// Shared reference wrapper.
pub struct Reference<T>(Rc<T>)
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
        Reference(Rc::new(t))
    }
}

impl<T> AsRef<T> for Reference<T> {
    fn as_ref(&self) -> &T {
        &self.0
    }
}

impl<T> Deref for Reference<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> Borrow<T> for Reference<T> {
    fn borrow(&self) -> &T {
        self.0.borrow()
    }
}

impl<T> Clone for Reference<T> {
    fn clone(&self) -> Self {
        Self { 0: self.0.clone() }
    }
}

impl<T: Debug> Debug for Reference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl<T: Default> Default for Reference<T> {
    fn default() -> Self {
        Self::new(T::default())
    }
}

impl<T: Display> Display for Reference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl<T: Eq> Eq for Reference<T> {}

impl<T: PartialEq> PartialEq for Reference<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq(&other.0)
    }
}

impl<T: Ord> Ord for Reference<T> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

impl<T: PartialOrd> PartialOrd for Reference<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.partial_cmp(&other.0)
    }
}

impl<T: Hash> Hash for Reference<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl<T: Pointer> Pointer for Reference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:p}", self.0)
    }
}
