//! Thread-local Storage.

use core::cell::UnsafeCell;
use core::marker::PhantomData;

use alloc::collections::btree_map::BTreeMap;

use crate::jit::callbacks::Callbacks;
use crate::jit::callbacks::TID;

/// Thread-local Storage.
#[derive(Debug)]
pub struct ThreadLocalStorage<T, CBs: Callbacks> {
    storage: BTreeMap<TID, UnsafeCell<T>>,
    phantom: PhantomData<CBs>,
}

impl<T, CBs: Callbacks> ThreadLocalStorage<T, CBs> {
    /// Create a new, empty [`ThreadLocalStorage`] instance.
    pub const fn new() -> Self {
        Self {
            storage: BTreeMap::new(),
            phantom: PhantomData,
        }
    }

    /// Initialize [`ThreadLocalStorage`] from [`Iterator`].
    pub fn initialize<Iter: Iterator<Item = (TID, T)>>(&mut self, iter: Iter) {
        for (key, value) in iter {
            self.storage.insert(key, UnsafeCell::new(value));
        }
    }

    /// Get element of type `T` associated with current thread.
    pub fn get(&self) -> &T {
        let tid = CBs::get_tid();
        let element = self.storage.get(&tid).unwrap();
        unsafe { &*element.get() }
    }

    /// Get element of type `T` associated with current thread.
    pub fn get_mut(&self) -> &mut T {
        let tid = CBs::get_tid();
        let element = self.storage.get(&tid).unwrap();
        unsafe { &mut *element.get() }
    }
}

unsafe impl<T, CBs: Callbacks> Send for ThreadLocalStorage<T, CBs> {}
unsafe impl<T, CBs: Callbacks> Sync for ThreadLocalStorage<T, CBs> {}
