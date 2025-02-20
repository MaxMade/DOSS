//! Shared references.

use alloc::sync::Arc;
use alloc::sync::Weak;
use core::borrow::Borrow;
use core::fmt::Debug;
use core::fmt::Display;
use core::fmt::Pointer;
use core::hash::Hash;
use core::ops::Deref;

/// Shared reference wrapper.
pub struct Reference<T>(Arc<T>)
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
        Reference(Arc::new(t))
    }

    /// Creates a new `WeakReference` to this allocation.
    pub fn downgrade(&self) -> WeakReference<T> {
        WeakReference(Arc::downgrade(&self.0))
    }

    /// Constructs a new `Reference<T>` while giving you a `WeakReference<T>` to the allocation, to
    /// allow you to construct a `T` which holds a `WeakReference<T>` to itself.
    pub fn new_cyclic<F>(data_fn: F) -> Reference<T>
    where
        F: FnOnce(&Weak<T>) -> T,
    {
        Self(Arc::new_cyclic(data_fn))
    }

    /// Returns a mutable reference into the given Arc, if there are no other Rc or Weak pointers to the same allocation.
    ///
    /// Returns None otherwise, because it is not safe to mutate a shared value.
    pub fn get_mut(&mut self) -> Option<&mut T> {
        Arc::get_mut(&mut self.0)
    }

    /// Provides a raw pointer to the data.
    pub fn as_ptr(&self) -> *const T {
        Arc::as_ptr(&self.0)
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

impl<T> From<Arc<T>> for Reference<T> {
    fn from(value: Arc<T>) -> Self {
        Self(value)
    }
}

/// Weak-Shared reference wrapper.
pub struct WeakReference<T>(Weak<T>)
where
    T: Sized;

impl<T> WeakReference<T>
where
    T: Sized,
{
    /// Attempts to upgrade the `WeakReference` to a `Reference`, delaying dropping of the inner
    /// value if successful.
    ///
    /// Returns `None` if the inner value has since been dropped.
    pub fn upgrade(&self) -> Option<Reference<T>> {
        match self.0.upgrade() {
            Some(value) => Some(Reference(value)),
            None => None,
        }
    }
}

impl<T> Clone for WeakReference<T> {
    fn clone(&self) -> Self {
        Self { 0: self.0.clone() }
    }
}

impl<T: Debug> Debug for WeakReference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl<T: Display> Display for WeakReference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0.upgrade().unwrap())
    }
}

impl<T: Eq> Eq for WeakReference<T> {}

impl<T: PartialEq> PartialEq for WeakReference<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0.upgrade().unwrap().eq(&other.0.upgrade().unwrap())
    }
}

impl<T: Ord> Ord for WeakReference<T> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.0.upgrade().unwrap().cmp(&other.0.upgrade().unwrap())
    }
}

impl<T: PartialOrd> PartialOrd for WeakReference<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0
            .upgrade()
            .unwrap()
            .partial_cmp(&other.0.upgrade().unwrap())
    }
}

impl<T: Hash> Hash for WeakReference<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.0.upgrade().unwrap().hash(state);
    }
}

impl<T: Pointer> Pointer for WeakReference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:p}", self.0.upgrade().unwrap())
    }
}

impl<T> From<Weak<T>> for WeakReference<T> {
    fn from(value: Weak<T>) -> Self {
        Self(value)
    }
}
