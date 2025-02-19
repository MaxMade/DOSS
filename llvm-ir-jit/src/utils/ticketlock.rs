//! Safe RAII Ticketlock Implementation

use core::arch::asm;
use core::cell::UnsafeCell;
use core::fmt::Display;
use core::marker::PhantomData;
use core::ops::Deref;
use core::ops::DerefMut;
use core::sync::atomic::AtomicBool;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

/// Token to signal initialization.
///
/// The [`InitializationToken`] is used to signal an ongoing initialization where no concurrent
/// access is possible. Thus, it can be used to get an exclusive reference from a otherwise shared
/// lock.
#[derive(Debug)]
pub struct InitializationToken(PhantomData<()>);

impl Display for InitializationToken {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Init:Token")
    }
}

/// Ticketlock
pub struct TicketLock<T> {
    initialized: AtomicBool,
    serving: AtomicUsize,
    ticket: AtomicUsize,
    data: UnsafeCell<T>,
}

/// Guard for implicit unlocking of [`TicketLock`]
pub struct TicketLockGuard<'a, T: 'a> {
    serving: &'a AtomicUsize,
    data: &'a mut T,
}

/// Guard for implicit unlocking of [`TicketLock`] during Initialization
pub struct InitTicketLockGuard<'a, T: 'a>(TicketLockGuard<'a, T>);

impl<T> TicketLock<T> {
    /// Create a new [`TicketLock`] instance.
    pub const fn new(value: T) -> Self {
        Self {
            initialized: AtomicBool::new(true),
            serving: AtomicUsize::new(0),
            ticket: AtomicUsize::new(0),
            data: UnsafeCell::new(value),
        }
    }

    /// Create a new [`TicketLock`] instance.
    pub const fn new_for_init(value: T) -> (Self, InitializationToken) {
        let lock = Self {
            initialized: AtomicBool::new(false),
            serving: AtomicUsize::new(0),
            ticket: AtomicUsize::new(0),
            data: UnsafeCell::new(value),
        };
        let token = InitializationToken(PhantomData);

        (lock, token)
    }

    /// Returns a mutable reference to the underlying data.
    ///
    /// Since this call borrows the [`TicketLock`] mutably, no actual locking needs to take place –
    /// the mutable borrow statically guarantees no locks exist.
    pub fn get_mut(&mut self) -> &mut T {
        self.data.get_mut()
    }

    /// "Lock' [`TicketLock`] instance during initialization and get derecencable [`TicketLockGuard`].
    pub fn init_lock(&self, token: InitializationToken) -> InitTicketLockGuard<T> {
        let _ = token;

        // Return ticketlock guard
        unsafe {
            InitTicketLockGuard(TicketLockGuard {
                serving: &self.serving,
                data: &mut *self.data.get(),
            })
        }
    }

    /// Lock [`TicketLock`] instance and get derecencable [`TicketLockGuard`].
    pub fn lock(&self) -> TicketLockGuard<'_, T> {
        if !self.initialized.load(AtomicOrdering::Relaxed) {
            panic!("Unable to perform locking operations during initialisation phase");
        }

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
        if !self.initialized.load(AtomicOrdering::Relaxed) {
            panic!("Unable to perform locking operations during initialisation phase");
        }

        let mut guard = self.lock();
        cb(&mut *guard)
    }

    /// Execute callback `cb` in critical section of [`TicketLock`] during initialization.
    pub fn init_cs<R, F: FnOnce(&mut T) -> R>(
        &self,
        cb: F,
        token: InitializationToken,
    ) -> (InitializationToken, R) {
        if !self.initialized.load(AtomicOrdering::Relaxed) {
            panic!("Unable to perform locking operations during initialisation phase");
        }

        let mut guard = self.init_lock(token);
        let r = cb(&mut *guard);
        let token = guard.unlock();

        (token, r)
    }
}

unsafe impl<T: Send> Send for TicketLock<T> {}
unsafe impl<T: Send> Sync for TicketLock<T> {}

impl<'a, T> TicketLockGuard<'a, T> {
    /// Unlock [`TicketLock`]
    pub fn unlock(self) {}
}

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

impl<'a, T> InitTicketLockGuard<'a, T> {
    /// Unlock [`TicketLock`]
    pub fn unlock(self) -> InitializationToken {
        InitializationToken(PhantomData)
    }
}

impl<'a, T> Deref for InitTicketLockGuard<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.0.data
    }
}

impl<'a, T> DerefMut for InitTicketLockGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.0.data
    }
}

impl<'a, T> Drop for InitTicketLockGuard<'a, T> {
    fn drop(&mut self) {
        panic!("A guard must never be dropped during initialization! Use unlock() instead!");
    }
}
