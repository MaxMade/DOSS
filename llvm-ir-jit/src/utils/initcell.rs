//! Specialized [`UnsafeCell`] for delayed initialization.

use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::ops::Deref;
use core::ops::DerefMut;
use core::sync::atomic::AtomicU8;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::alloc::Allocator;

/// Specialized [`UnsafeCell`] for delayed initialization.
pub struct InitCell<T> {
    state: AtomicU8,
    data: UnsafeCell<MaybeUninit<T>>,
}

impl<T> InitCell<T> {
    const INIT_AVAIL: u8 = 0x0;
    const INIT_IN_PROGRESS: u8 = 0x1;
    const INIT_IN_FINISHED: u8 = 0x2;

    /// Create an new uninitialized [`InitCell`].
    pub const fn new() -> Self {
        Self {
            state: AtomicU8::new(Self::INIT_AVAIL),
            data: UnsafeCell::new(MaybeUninit::zeroed()),
        }
    }

    /// Initialized [`InitCell`] with `data`.
    ///
    /// # Panics
    /// This function will [`panic`], if another [`Self::initialize`] call is current executed or
    /// has already finished.
    pub fn initialize(&self, data: T) {
        if self
            .state
            .swap(Self::INIT_IN_PROGRESS, AtomicOrdering::Relaxed)
            != Self::INIT_AVAIL
        {
            panic!();
        }

        unsafe { self.data.get().as_mut().unwrap().write(data) };

        if self
            .state
            .swap(Self::INIT_IN_FINISHED, AtomicOrdering::Relaxed)
            != Self::INIT_IN_PROGRESS
        {
            panic!();
        }
    }

    /// Initialized [`InitCell`] from Function.
    ///
    /// # Unsafe
    /// This function assumes that `f` will call [`MaybeUninit::write`] to initialize the
    /// underlying data. Othewise, dereferencing the [`InitCell`] will yield undefined behaviour.
    ///
    /// # Panics
    /// This function will [`panic`], if another [`Self::initialize`] call is current executed or
    /// has already finished.
    pub unsafe fn initialize_from_fn<F>(&self, f: F)
    where
        F: FnOnce(&mut MaybeUninit<T>),
    {
        if self
            .state
            .swap(Self::INIT_IN_PROGRESS, AtomicOrdering::Relaxed)
            != Self::INIT_AVAIL
        {
            panic!();
        }

        f(self.data.get().as_mut().unwrap());

        if self
            .state
            .swap(Self::INIT_IN_FINISHED, AtomicOrdering::Relaxed)
            != Self::INIT_IN_PROGRESS
        {
            panic!();
        }
    }
}

impl<T> Deref for InitCell<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        if self.state.load(AtomicOrdering::Relaxed) != Self::INIT_IN_FINISHED {
            panic!();
        }

        unsafe { self.data.get().as_ref().unwrap().assume_init_ref() }
    }
}

impl<T> DerefMut for InitCell<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        if self.state.load(AtomicOrdering::Relaxed) != Self::INIT_IN_FINISHED {
            panic!();
        }

        unsafe { self.data.get().as_mut().unwrap().assume_init_mut() }
    }
}

impl<T> AsRef<T> for InitCell<T> {
    fn as_ref(&self) -> &T {
        if self.state.load(AtomicOrdering::Relaxed) != Self::INIT_IN_FINISHED {
            panic!();
        }

        unsafe { self.data.get().as_ref().unwrap().assume_init_ref() }
    }
}

impl<T> AsMut<T> for InitCell<T> {
    fn as_mut(&mut self) -> &mut T {
        if self.state.load(AtomicOrdering::Relaxed) != Self::INIT_IN_FINISHED {
            panic!();
        }

        unsafe { self.data.get().as_mut().unwrap().assume_init_mut() }
    }
}

impl<T: Clone> Clone for InitCell<T> {
    fn clone(&self) -> Self {
        todo!();
    }
}

unsafe impl<T: Allocator> Allocator for InitCell<T> {
    fn allocate(
        &self,
        layout: core::alloc::Layout,
    ) -> Result<core::ptr::NonNull<[u8]>, alloc::alloc::AllocError> {
        let inner = self.as_ref();
        inner.allocate(layout)
    }

    unsafe fn deallocate(&self, ptr: core::ptr::NonNull<u8>, layout: core::alloc::Layout) {
        let inner = self.as_ref();
        inner.deallocate(ptr, layout)
    }
}

unsafe impl<T: Sync> Sync for InitCell<T> {}
unsafe impl<T: Send> Send for InitCell<T> {}
