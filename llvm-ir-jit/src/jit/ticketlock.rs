//! Non-preemptable Version of [`TicketLock`] and [`RWTicketLock`].

use core::{
    borrow::{Borrow, BorrowMut},
    marker::PhantomData,
    mem::MaybeUninit,
    ops::{Deref, DerefMut},
};

use crate::{
    jit::callbacks::Callbacks,
    utils::ticketlock::{
        RTicketLockGuard as __RTicketLockGuard, RWTicketLock as __RWTicketLock,
        RWTicketLockGuard as __RWTicketLockGuard, TicketLock as __TicketLock,
        TicketLockGuard as __TicketLockGuard,
    },
};

/// Ticketlock
pub struct TicketLock<T, CBs: Callbacks> {
    inner: __TicketLock<T>,
    phantom: PhantomData<CBs>,
}

/// Guard for implicit unlocking of [`TicketLock`]
pub struct TicketLockGuard<'a, T: 'a, CBs: Callbacks> {
    inner: MaybeUninit<__TicketLockGuard<'a, T>>,
    mask: bool,
    phantom: PhantomData<CBs>,
}

impl<T, CBs: Callbacks> TicketLock<T, CBs> {
    /// Create a new [`TicketLock`] instance.
    pub const fn new(value: T) -> Self {
        Self {
            inner: __TicketLock::new(value),
            phantom: PhantomData,
        }
    }

    /// Returns a mutable reference to the underlying data.
    ///
    /// Since this call borrows the [`TicketLock`] mutably, no actual locking needs to take place –
    /// the mutable borrow statically guarantees no locks exist.
    pub fn get_mut(&mut self) -> &mut T {
        self.inner.get_mut()
    }

    /// Lock [`TicketLock`] instance and get derecencable [`TicketLockGuard`].
    pub fn lock(&self) -> TicketLockGuard<'_, T, CBs> {
        let mask = CBs::mask_preemption(true);
        TicketLockGuard {
            inner: MaybeUninit::new(self.inner.lock()),
            phantom: PhantomData,
            mask,
        }
    }

    /// Execute callback `cb` in critical section of [`TicketLock`].
    pub fn cs<R, F: FnOnce(&mut T) -> R>(&self, cb: F) -> R {
        self.inner.cs(cb)
    }
}

unsafe impl<T: Send, CBs: Callbacks> Send for TicketLock<T, CBs> {}
unsafe impl<T: Send, CBs: Callbacks> Sync for TicketLock<T, CBs> {}

impl<'a, T, CBs: Callbacks> Deref for TicketLockGuard<'a, T, CBs> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe { self.inner.assume_init_ref().deref() }
    }
}

impl<'a, T, CBs: Callbacks> DerefMut for TicketLockGuard<'a, T, CBs> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { self.inner.assume_init_mut().deref_mut() }
    }
}

impl<'a, T, CBs: Callbacks> Drop for TicketLockGuard<'a, T, CBs> {
    fn drop(&mut self) {
        let mask = self.mask;
        let guard = unsafe { self.inner.as_ptr().read() };
        drop(guard);
        CBs::mask_preemption(mask);
    }
}

/// Fair Readers-/Writer Ticketlock
pub struct RWTicketLock<T, CBs: Callbacks> {
    inner: __RWTicketLock<T>,
    phantom: PhantomData<CBs>,
}

impl<T, CBs: Callbacks> RWTicketLock<T, CBs> {
    /// Create an initialized (`RWTicketLock`)
    pub const fn new(value: T) -> Self {
        Self {
            inner: __RWTicketLock::new(value),
            phantom: PhantomData,
        }
    }

    /// Returns a mutable reference to the underlying data.
    ///
    /// Since this call borrows the [`RWTicketLock`] mutably, no actual locking needs to take place
    /// – the mutable borrow statically guarantees no locks exist.
    pub fn get_mut(&mut self) -> &mut T {
        self.inner.get_mut()
    }

    /// Get current number of active readers
    pub fn readers(&self) -> usize {
        self.inner.readers()
    }

    /// Lock [`RWTicketLock`] for reading.
    pub fn lock_shared(&self) -> RTicketLockGuard<'_, T, CBs> {
        let mask = CBs::mask_preemption(true);
        RTicketLockGuard {
            inner: MaybeUninit::new(self.inner.lock_shared()),
            phantom: PhantomData,
            mask,
        }
    }

    /// Lock [`RWTicketLock`] for writing.
    pub fn lock_exclusive(&self) -> RWTicketLockGuard<'_, T, CBs> {
        let mask = CBs::mask_preemption(true);
        RWTicketLockGuard {
            inner: MaybeUninit::new(self.inner.lock_exclusive()),
            phantom: PhantomData,
            mask,
        }
    }

    /// Execute callback `cb` exclusively in critical section of [`RWTicketLock`].
    pub fn cs_exclusive<R, F: FnOnce(&mut T) -> R>(&self, cb: F) -> R {
        let mask = CBs::mask_preemption(true);
        let ret = self.inner.cs_exclusive(cb);
        CBs::mask_preemption(mask);
        ret
    }

    /// Execute callback `cb` shared in critical section of [`RWTicketLock`].
    pub fn cs_shared<R, F: FnOnce(&T) -> R>(&self, cb: F) -> R {
        let mask = CBs::mask_preemption(true);
        let ret = self.inner.cs_shared(cb);
        CBs::mask_preemption(mask);
        ret
    }
}

unsafe impl<T: Send, CBs: Callbacks> Send for RWTicketLock<T, CBs> {}
unsafe impl<T: Send, CBs: Callbacks> Sync for RWTicketLock<T, CBs> {}

/// Guard for shared locked [`RWTicketLock`].
pub struct RTicketLockGuard<'a, T, CBs: Callbacks> {
    inner: MaybeUninit<__RTicketLockGuard<'a, T>>,
    mask: bool,
    phantom: PhantomData<CBs>,
}

impl<'a, T, CBs: Callbacks> Deref for RTicketLockGuard<'a, T, CBs> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe { self.inner.assume_init_ref().deref() }
    }
}

impl<'a, T, CBs: Callbacks> AsRef<T> for RTicketLockGuard<'a, T, CBs> {
    fn as_ref(&self) -> &T {
        unsafe { self.inner.assume_init_ref().as_ref() }
    }
}

impl<'a, T, CBs: Callbacks> Borrow<T> for RTicketLockGuard<'a, T, CBs> {
    fn borrow(&self) -> &T {
        unsafe { self.inner.assume_init_ref().borrow() }
    }
}

impl<'a, T, CBs: Callbacks> Drop for RTicketLockGuard<'a, T, CBs> {
    fn drop(&mut self) {
        let mask = self.mask;
        let guard = unsafe { self.inner.as_ptr().read() };
        drop(guard);
        CBs::mask_preemption(mask);
    }
}

/// Guard for exclusively locked [`RWTicketLock`].
pub struct RWTicketLockGuard<'a, T, CBs: Callbacks> {
    inner: MaybeUninit<__RWTicketLockGuard<'a, T>>,
    mask: bool,
    phantom: PhantomData<CBs>,
}

impl<'a, T, CBs: Callbacks> Deref for RWTicketLockGuard<'a, T, CBs> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        unsafe { self.inner.assume_init_ref().deref() }
    }
}

impl<'a, T, CBs: Callbacks> AsRef<T> for RWTicketLockGuard<'a, T, CBs> {
    fn as_ref(&self) -> &T {
        unsafe { self.inner.assume_init_ref().deref() }
    }
}

impl<'a, T, CBs: Callbacks> Borrow<T> for RWTicketLockGuard<'a, T, CBs> {
    fn borrow(&self) -> &T {
        unsafe { self.inner.assume_init_ref().borrow() }
    }
}

impl<'a, T, CBs: Callbacks> DerefMut for RWTicketLockGuard<'a, T, CBs> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { self.inner.assume_init_mut().deref_mut() }
    }
}

impl<'a, T, CBs: Callbacks> AsMut<T> for RWTicketLockGuard<'a, T, CBs> {
    fn as_mut(&mut self) -> &mut T {
        unsafe { self.inner.assume_init_mut().as_mut() }
    }
}

impl<'a, T, CBs: Callbacks> BorrowMut<T> for RWTicketLockGuard<'a, T, CBs> {
    fn borrow_mut(&mut self) -> &mut T {
        unsafe { self.inner.assume_init_mut().borrow_mut() }
    }
}

impl<'a, T, CBs: Callbacks> Drop for RWTicketLockGuard<'a, T, CBs> {
    fn drop(&mut self) {
        let mask = self.mask;
        let guard = unsafe { self.inner.as_ptr().read() };
        drop(guard);
        CBs::mask_preemption(mask);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern crate std;

    use std::eprintln;
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::Ordering as AtomicOrdering;
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;
    use std::vec::Vec;

    use crate::jit::user_callbacks::UserspaceCallbacks;

    #[test]
    fn rw_stress() {
        const ARRAY_LEN: usize = 64;
        const NUM_READERS: usize = 8;
        const NUM_WRITERS: usize = 8;
        const TIMEOUT: Duration = Duration::new(5 /* seconds */, 0 /* nanoseconds */);

        // Create array
        let mut array: [usize; ARRAY_LEN] = [0; ARRAY_LEN];
        for i in 0..ARRAY_LEN {
            array[i] = i;
        }
        let array: Arc<RWTicketLock<[usize; ARRAY_LEN], UserspaceCallbacks>> =
            Arc::new(RWTicketLock::new(array));

        // Create poison pill
        let poison_pill = Arc::new(AtomicBool::new(false));

        // Create concurrency check
        let concurrent_readers = Arc::new(AtomicBool::new(false));

        // Start writers
        let mut writers = Vec::new();
        for _ in 0..NUM_WRITERS {
            let array = array.clone();
            let poison_pill = poison_pill.clone();

            let writer = thread::spawn(move || {
                while !poison_pill.load(AtomicOrdering::Relaxed) {
                    let mut guard = array.lock_exclusive();
                    let base = guard[0];
                    for i in 0..ARRAY_LEN {
                        assert_eq!(guard[i], base + i);

                        guard[i] += 1;
                    }
                }
            });

            writers.push(writer);
        }

        // Start readers
        let mut readers = Vec::new();
        for _ in 0..NUM_READERS {
            let array = array.clone();
            let poison_pill = poison_pill.clone();
            let concurrent_readers = concurrent_readers.clone();

            let reader = thread::spawn(move || {
                while !poison_pill.load(AtomicOrdering::Relaxed) {
                    let guard = array.lock_shared();
                    let base = guard[0];
                    for i in 0..ARRAY_LEN {
                        assert_eq!(guard[i], base + i);
                    }
                    concurrent_readers.fetch_or(array.readers() > 1, AtomicOrdering::Relaxed);
                }
            });

            readers.push(reader);
        }

        // Wait for timeout
        thread::sleep(TIMEOUT);
        poison_pill.store(true, AtomicOrdering::Relaxed);

        // Wait for readers
        for reader in readers {
            reader.join().unwrap();
        }

        // Wait for writers
        for writer in writers {
            writer.join().unwrap();
        }

        if !concurrent_readers.load(AtomicOrdering::Relaxed) {
            eprintln!("Warning: no concurrent readers detected!");
        }
    }
}
