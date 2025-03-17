//! Mutable-shared references using [Interior Mutability](https://doc.rust-lang.org/reference/interior-mutability.html)

use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::blocks::r#type::InternalTyped;

use alloc::rc::Rc;
use alloc::rc::Weak;
use core::cell::Ref;
use core::cell::RefCell;
use core::cell::RefMut;
use core::fmt::Debug;
use core::fmt::Display;
use core::hash::Hash;

use super::bitcode::Bitcode;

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

    /// Downgrade [`InternalReference`] to [`InternalWeakReference`].
    ///
    /// # Panics
    ///
    /// Triggers `panic!` if the inner value has since been dropped.
    pub fn downgrade(&self) -> InternalWeakReference<T> {
        InternalWeakReference(Rc::<_>::downgrade(&self.0))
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
    pub fn as_ptr(&self) -> *const T {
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
    fn typed(&self, bitcode: &Bitcode) -> ty::TypeInternalRef {
        self.as_ref().typed(bitcode)
    }
}

/// Mutable (shared) reference wrapper.
pub struct InternalWeakReference<T>(Weak<RefCell<T>>)
where
    T: Sized;

impl<T> InternalWeakReference<T>
where
    T: Sized,
{
    /// Create a new weak reference from (strong) reference `reference`.
    ///
    /// * `t`: Owned `T`.
    pub fn new(reference: &InternalReference<T>) -> Self {
        InternalWeakReference(Rc::<_>::downgrade(&reference.0))
    }

    /// Upgrade [`InternalWeakReference`] to [`InternalReference`].
    ///
    /// # Panics
    ///
    /// Triggers `panic!` if the inner value has since been dropped.
    pub fn upgrade(&self) -> InternalReference<T> {
        InternalReference(self.0.upgrade().unwrap())
    }

    /// Get pointer to embedded `T`.
    pub fn as_ptr(&self) -> *const T {
        self.upgrade().as_ptr()
    }
}

impl<T: Display> Display for InternalWeakReference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.clone().upgrade().as_ref())
    }
}

impl<T: Debug> Debug for InternalWeakReference<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{:?}", self.clone().upgrade().as_ref())
    }
}

impl<T: PartialEq> PartialEq for InternalWeakReference<T> {
    fn eq(&self, other: &Self) -> bool {
        self.clone()
            .upgrade()
            .as_ref()
            .eq(&other.clone().upgrade().as_ref())
    }
}

impl<T: Eq> Eq for InternalWeakReference<T> {
    fn assert_receiver_is_total_eq(&self) {}
}

impl<T: PartialOrd> PartialOrd for InternalWeakReference<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.clone()
            .upgrade()
            .as_ref()
            .partial_cmp(&other.clone().upgrade().as_ref())
    }
}

impl<T: Ord> Ord for InternalWeakReference<T> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.clone()
            .upgrade()
            .as_ref()
            .cmp(&other.clone().upgrade().as_ref())
    }
}

impl<T: Hash> Hash for InternalWeakReference<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.clone().upgrade().as_ref().hash(state);
    }
}

impl<T> Clone for InternalWeakReference<T> {
    fn clone(&self) -> Self {
        InternalWeakReference(self.0.clone())
    }
}

impl<T: InternalTyped> InternalTyped for InternalWeakReference<T> {
    fn typed(&self, bitcode: &Bitcode) -> ty::TypeInternalRef {
        self.clone().upgrade().as_ref().typed(bitcode)
    }
}
