//! Mutable-shared references using [Interior Mutability](https://doc.rust-lang.org/reference/interior-mutability.html)

use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::blocks::r#type::InternalTyped;

use alloc::rc::Rc;
use core::borrow::Borrow;
use core::cell::Ref;
use core::cell::RefCell;
use core::cell::RefMut;
use core::fmt::Debug;
use core::fmt::Display;
use core::fmt::Pointer;
use core::hash::Hash;
use core::ops::Deref;

/// Mutable (shared) reference wrapper.
pub struct InternalReference<T>(Rc<RefCell<T>>)
where
    T: Sized;

impl<T> InternalReference<T>
where
    T: Sized,
{
    /// Create a new reference from owned `T`.
    ///
    /// * `t`: Owned `T`.
    pub fn new(t: T) -> Self {
        InternalReference(Rc::new(RefCell::new(t)))
    }

    /// Immutably borrows the wrapped value.
    ///
    /// The borrow lasts until the returned Ref exits scope. Multiple immutable borrows can be taken out at the same time.
    ///
    /// # Panics
    /// Panics if the value is currently mutably borrowed.
    pub fn as_ref(&self) -> Ref<'_, T> {
        self.0.as_ref().borrow()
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
            Err(t) => return Err(InternalReference(t)),
        }
    }
}

impl<T: Display> Display for InternalReference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.as_ref())
    }
}

impl<T: Debug> Debug for InternalReference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:?}", self.as_ref())
    }
}

impl<T: PartialEq> PartialEq for InternalReference<T> {
    fn eq(&self, other: &Self) -> bool {
        self.as_ref().eq(&other.as_ref())
    }
}

impl<T: Eq> Eq for InternalReference<T> {
    fn assert_receiver_is_total_eq(&self) {}
}

impl<T: PartialOrd> PartialOrd for InternalReference<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.as_ref().partial_cmp(&other.as_ref())
    }
}

impl<T: Ord> Ord for InternalReference<T> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.as_ref().cmp(&other.as_ref())
    }
}

impl<T: Hash> Hash for InternalReference<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.as_ref().hash(state);
    }
}

impl<T> Clone for InternalReference<T> {
    fn clone(&self) -> Self {
        InternalReference(self.0.clone())
    }
}

impl<T: InternalTyped> InternalTyped for InternalReference<T> {
    fn internal_typed(&self) -> ty::TypeInternalRef {
        self.as_ref().internal_typed()
    }
}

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

impl<T: Clone> Reference<T> {
    /// Create `Reference` by cloning inner value of `InternalReference`.
    fn new_from_internal_reference(t: InternalReference<T>) -> Self {
        let inner = t.0.as_ref().borrow().clone();
        Self::new(inner)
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
