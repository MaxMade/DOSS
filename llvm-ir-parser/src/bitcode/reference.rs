use alloc::rc::Rc;
use core::cell::Ref;
use core::cell::RefCell;
use core::cell::RefMut;
use core::fmt::Debug;
use core::fmt::Display;

/// Mutable (shared) reference wrapper.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reference<T>(Rc<RefCell<T>>)
where
    T: Debug + Display + Eq + PartialEq + Eq + PartialEq + Sized;

impl<T> Reference<T>
where
    T: Debug + Display + Eq + PartialEq + Eq + PartialEq + Sized,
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
    #[allow(dead_code)]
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

impl<T> Display for Reference<T>
where
    T: Debug + Display + Eq + PartialEq + Sized,
{
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.as_ref())
    }
}

impl<T> Clone for Reference<T>
where
    T: Debug + Display + Eq + PartialEq + Sized,
{
    fn clone(&self) -> Self {
        Reference(self.0.clone())
    }
}
