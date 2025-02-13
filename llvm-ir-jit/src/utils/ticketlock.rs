//! Safe RAII Ticketlock Implementation

use core::arch::asm;
use core::cell::UnsafeCell;
use core::ops::Deref;
use core::ops::DerefMut;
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
