//! Index-based Element Storage

use core::fmt::Debug;
use core::fmt::Display;
use core::hash::Hash;
use core::marker::PhantomData;
use core::slice::Iter;
use core::slice::IterMut;

use alloc::vec::Vec;

/// Index to element of type `T` belonging to [`Storage<T>`]
#[derive(Debug)]
pub struct Index<T> {
    index: u32,
    phanton: PhantomData<T>,
}

impl<T> Eq for Index<T> {}

impl<T> PartialEq for Index<T> {
    fn eq(&self, other: &Self) -> bool {
        self.index.eq(&other.index)
    }
}

impl<T> Ord for Index<T> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.index.cmp(&other.index)
    }
}

impl<T> PartialOrd for Index<T> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.index.partial_cmp(&other.index)
    }
}

impl<T> Clone for Index<T> {
    fn clone(&self) -> Self {
        Self {
            index: self.index,
            phanton: PhantomData,
        }
    }
}

impl<T> Copy for Index<T> {}

impl<T> Hash for Index<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.index.hash(state)
    }
}

impl<T> Index<T> {
    /// Create [`Index`] from raw value.
    ///
    /// # Safety
    /// `index` must refer to a valid index within the associated [`Storage`]. Thus, it is the
    /// reposibility of programmer to ensure this property.
    pub unsafe fn from_raw(index: usize) -> Self {
        Self {
            index: u32::try_from(index).unwrap(),
            phanton: PhantomData,
        }
    }
}

impl<T> Into<usize> for Index<T> {
    fn into(self) -> usize {
        usize::try_from(self.index).unwrap()
    }
}

impl<T> Display for Index<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Index:{}({})", core::any::type_name::<T>(), self.index)
    }
}

/// Container of all [`Index`]s for type `T`.
pub struct Storage<T>(Vec<T>);

impl<T> Storage<T> {
    /// Create a new [`Storage`] container.
    pub const fn new() -> Storage<T> {
        Self(Vec::new())
    }

    /// Add new element and get [`Index`] to it.
    pub fn add(&mut self, t: T) -> Index<T> {
        let index = self.0.len();
        self.0.push(t);
        Index {
            index: u32::try_from(index).unwrap(),
            phanton: PhantomData,
        }
    }

    /// Return an [`Iterator`] over all elements.
    pub fn iter(&self) -> Iter<'_, T> {
        self.0.iter()
    }

    /// Return an [`Iterator`] over all elements.
    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        self.0.iter_mut()
    }

    /// Get shared reference to element using [`Index`].
    pub fn get(&self, index: Index<T>) -> &T {
        &self.0[usize::try_from(index.index).unwrap()]
    }

    /// Get exclusive reference to element using [`Index`].
    pub fn get_mut(&mut self, index: Index<T>) -> &mut T {
        &mut self.0[usize::try_from(index.index).unwrap()]
    }

    /// Get shared reference to element using raw index.
    pub fn get_raw(&self, index: usize) -> Option<&T> {
        self.0.get(index)
    }

    /// Get exclusive reference to element using raw index.
    pub fn get_mut_raw(&mut self, index: usize) -> Option<&mut T> {
        self.0.get_mut(index)
    }

    /// Get number of elements.
    pub fn num_elements(&self) -> usize {
        self.0.len()
    }

    /// Call `f` for each registered element with its associated [`Index`].
    pub fn for_each<F>(&self, f: F)
    where
        F: FnMut(Index<T>, &T),
    {
        let mut f = f;
        for (index, element) in self.iter().enumerate() {
            let reference = Index {
                index: u32::try_from(index).unwrap(),
                phanton: PhantomData,
            };
            f(reference, element);
        }
    }

    /// Call `f` for each registered element with its associated [`Index`].
    pub fn for_each_mut<F>(&mut self, f: F)
    where
        F: FnMut(Index<T>, &mut T),
    {
        let mut f = f;
        for (index, element) in self.iter_mut().enumerate() {
            let reference = Index {
                index: u32::try_from(index).unwrap(),
                phanton: PhantomData,
            };
            f(reference, element);
        }
    }

    /// Clear [`Storage`].
    pub fn clear(&mut self) {
        self.0.clear()
    }
}

impl<T> core::ops::Index<Index<T>> for Storage<T> {
    type Output = T;

    fn index(&self, reference: Index<T>) -> &Self::Output {
        &self.0[usize::try_from(reference.index).unwrap()]
    }
}

impl<T> core::ops::IndexMut<Index<T>> for Storage<T> {
    fn index_mut(&mut self, reference: Index<T>) -> &mut Self::Output {
        &mut self.0[usize::try_from(reference.index).unwrap()]
    }
}

impl<T: Debug> Debug for Storage<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let len = self.num_elements();
        write!(f, "[")?;
        for (i, element) in self.iter().enumerate() {
            write!(f, "{:?}", element)?;
            if i < len - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, "]")
    }
}

impl<T: Display> Display for Storage<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let len = self.num_elements();
        write!(f, "[")?;
        for (i, element) in self.iter().enumerate() {
            write!(f, "{}", element)?;
            if i < len - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, "]")
    }
}
