//! Safe RAII Ticketlock Implementation

use core::arch::asm;
use core::borrow::Borrow;
use core::borrow::BorrowMut;
use core::cell::UnsafeCell;
use core::hint;
use core::ops::Deref;
use core::ops::DerefMut;
use core::sync::atomic::AtomicBool;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

/// Ticketlock
pub struct TicketLock<T> {
    serving: AtomicUsize,
    ticket: AtomicUsize,
    data: UnsafeCell<T>,
}

/// Guard for implicit unlocking of [`TicketLock`]
pub struct TicketLockGuard<'a, T: 'a> {
    serving: &'a AtomicUsize,
    data: &'a mut T,
}

impl<T> TicketLock<T> {
    /// Create a new [`TicketLock`] instance.
    pub const fn new(value: T) -> Self {
        Self {
            serving: AtomicUsize::new(0),
            ticket: AtomicUsize::new(0),
            data: UnsafeCell::new(value),
        }
    }

    /// Returns a mutable reference to the underlying data.
    ///
    /// Since this call borrows the [`TicketLock`] mutably, no actual locking needs to take place –
    /// the mutable borrow statically guarantees no locks exist.
    pub fn get_mut(&mut self) -> &mut T {
        self.data.get_mut()
    }

    /// Lock [`TicketLock`] instance and get derecencable [`TicketLockGuard`].
    pub fn lock(&self) -> TicketLockGuard<'_, T> {
        // Acquire ticketlock
        let my_ticket = self.ticket.fetch_add(1, AtomicOrdering::Relaxed);
        while my_ticket != self.serving.load(AtomicOrdering::Acquire) {
            unsafe { asm!("pause") };
        }

        // Return ticketlock guard
        unsafe {
            TicketLockGuard {
                serving: &self.serving,
                data: &mut *self.data.get(),
            }
        }
    }

    /// Execute callback `cb` in critical section of [`TicketLock`].
    pub fn cs<R, F: FnOnce(&mut T) -> R>(&self, cb: F) -> R {
        let mut guard = self.lock();
        cb(&mut *guard)
    }
}

unsafe impl<T: Send> Send for TicketLock<T> {}
unsafe impl<T: Send> Sync for TicketLock<T> {}

impl<'a, T> Deref for TicketLockGuard<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.data
    }
}

impl<'a, T> DerefMut for TicketLockGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.data
    }
}

impl<'a, T> Drop for TicketLockGuard<'a, T> {
    fn drop(&mut self) {
        // Release ticketlock
        self.serving.fetch_add(1, AtomicOrdering::Release);
    }
}

/// Fair Readers-/Writer Ticketlock
pub struct RWTicketLock<T> {
    ticket: AtomicUsize,
    serving: AtomicUsize,
    active_readers: AtomicUsize,
    active_writer: AtomicBool,
    value: UnsafeCell<T>,
}

impl<T> RWTicketLock<T> {
    /// Create an initialized [`RWTicketLock`]
    pub const fn new(value: T) -> Self {
        Self {
            ticket: AtomicUsize::new(0),
            serving: AtomicUsize::new(0),
            active_readers: AtomicUsize::new(0),
            active_writer: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    /// Returns a mutable reference to the underlying data.
    ///
    /// Since this call borrows the [`RWTicketLock`] mutably, no actual locking needs to take place
    /// – the mutable borrow statically guarantees no locks exist.
    pub fn get_mut(&mut self) -> &mut T {
        self.value.get_mut()
    }

    /// Get current number of active readers
    pub fn readers(&self) -> usize {
        self.active_readers.load(AtomicOrdering::Relaxed)
    }

    /// Lock [`RWTicketLock`] for reading.
    pub fn lock_shared(&self) -> RTicketLockGuard<'_, T> {
        // Fetch ticket
        let ticket = self.ticket.fetch_add(1, AtomicOrdering::Relaxed);

        // Wait for our turn
        while self.serving.load(AtomicOrdering::Acquire) != ticket {
            hint::spin_loop();
        }

        // Wait if a writer is active
        while self.active_writer.load(AtomicOrdering::Acquire) {
            hint::spin_loop();
        }

        // Continue reading
        self.active_readers.fetch_add(1, AtomicOrdering::Release);

        // "Unlock" other readers
        self.serving.fetch_add(1, AtomicOrdering::Release);

        unsafe {
            RTicketLockGuard {
                active_readers: &self.active_readers,
                value: self.value.get().as_ref().unwrap(),
            }
        }
    }

    /// Lock [`RWTicketLock`] for writing.
    pub fn lock_exclusive(&self) -> RWTicketLockGuard<'_, T> {
        // Fetch ticket
        let ticket = self.ticket.fetch_add(1, AtomicOrdering::Relaxed);

        // Wait for our turn
        while self.serving.load(AtomicOrdering::Acquire) != ticket {
            hint::spin_loop();
        }

        // Set writer active
        self.active_writer.store(true, AtomicOrdering::Release);

        // Wait if other readers are active
        while self.active_readers.load(AtomicOrdering::Acquire) != 0 {
            hint::spin_loop();
        }

        unsafe {
            RWTicketLockGuard {
                active_writer: &self.active_writer,
                serving: &self.serving,
                value: self.value.get().as_mut().unwrap(),
            }
        }
    }

    /// Execute callback `cb` exclusively in critical section of [`RWTicketLock`].
    pub fn cs_exclusive<R, F: FnOnce(&mut T) -> R>(&self, cb: F) -> R {
        let mut guard = self.lock_exclusive();
        cb(&mut *guard)
    }

    /// Execute callback `cb` shared in critical section of [`RWTicketLock`].
    pub fn cs_shared<R, F: FnOnce(&T) -> R>(&self, cb: F) -> R {
        let guard = self.lock_shared();
        cb(&*guard)
    }
}

unsafe impl<T: Send> Send for RWTicketLock<T> {}
unsafe impl<T: Send> Sync for RWTicketLock<T> {}

/// Guard for shared locked [`RWTicketLock`].
pub struct RTicketLockGuard<'a, T> {
    active_readers: &'a AtomicUsize,
    value: &'a T,
}

impl<'a, T> Deref for RTicketLockGuard<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.value
    }
}

impl<'a, T> AsRef<T> for RTicketLockGuard<'a, T> {
    fn as_ref(&self) -> &T {
        self.value
    }
}

impl<'a, T> Borrow<T> for RTicketLockGuard<'a, T> {
    fn borrow(&self) -> &T {
        self.value
    }
}

impl<'a, T> Drop for RTicketLockGuard<'a, T> {
    fn drop(&mut self) {
        self.active_readers.fetch_sub(1, AtomicOrdering::Release);
    }
}

/// Guard for exclusively locked [`RWTicketLock`].
pub struct RWTicketLockGuard<'a, T> {
    active_writer: &'a AtomicBool,
    serving: &'a AtomicUsize,
    value: &'a mut T,
}

impl<'a, T> Deref for RWTicketLockGuard<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.value
    }
}

impl<'a, T> AsRef<T> for RWTicketLockGuard<'a, T> {
    fn as_ref(&self) -> &T {
        self.value
    }
}

impl<'a, T> Borrow<T> for RWTicketLockGuard<'a, T> {
    fn borrow(&self) -> &T {
        self.value
    }
}

impl<'a, T> DerefMut for RWTicketLockGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.value
    }
}

impl<'a, T> AsMut<T> for RWTicketLockGuard<'a, T> {
    fn as_mut(&mut self) -> &mut T {
        self.value
    }
}

impl<'a, T> BorrowMut<T> for RWTicketLockGuard<'a, T> {
    fn borrow_mut(&mut self) -> &mut T {
        self.value
    }
}

impl<'a, T> Drop for RWTicketLockGuard<'a, T> {
    fn drop(&mut self) {
        self.active_writer.store(false, AtomicOrdering::Release);
        self.serving.fetch_add(1, AtomicOrdering::Release);
    }
}
