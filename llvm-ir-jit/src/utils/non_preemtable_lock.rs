//! Non-preemmtable lock wrapper.

use core::marker::PhantomData;

use core::ops::Deref;
use core::ops::DerefMut;

use crate::jit::callbacks::Callbacks;

use crate::utils::rw_ticketlock::RTicketLockGuard;
use crate::utils::rw_ticketlock::RWTicketLock;
use crate::utils::rw_ticketlock::RWTicketLockGuard;

/// Non-preemmtable version of [`RWTicketLock`].
pub struct NonPreemptRWTicketLock<T, CBs: Callbacks> {
    lock: RWTicketLock<T>,
    phantom: PhantomData<CBs>,
}

/// Reader guard for implicit unlocking of [`NonPreemptRWTicketLock`]
pub struct NonPreemptRTicketLockGuard<'a, T: 'a, CBs: Callbacks> {
    guard: Option<RTicketLockGuard<'a, T>>,
    blocked: bool,
    phantom: PhantomData<CBs>,
}

/// Writer guard for implicit unlocking of [`NonPreemptRWTicketLock`]
pub struct NonPreemptRWTicketLockGuard<'a, T: 'a, CBs: Callbacks> {
    guard: Option<RWTicketLockGuard<'a, T>>,
    blocked: bool,
    phantom: PhantomData<CBs>,
}

impl<T, CBs: Callbacks> NonPreemptRWTicketLock<T, CBs> {
    /// Create a new [`NonPreemptRWTicketLock`] instance.
    pub const fn new(value: T) -> Self {
        Self {
            lock: RWTicketLock::new(value),
            phantom: PhantomData,
        }
    }

    /// Lock [`NonPreemptRWTicketLock`] instance exclusively and get readable/writable [`NonPreemptRWTicketLockGuard`].
    pub fn lock_exclusive(&self) -> NonPreemptRWTicketLockGuard<'_, T, CBs> {
        let blocked = CBs::mask_preemption(true);
        let guard = self.lock.lock_exclusive();

        NonPreemptRWTicketLockGuard {
            guard: Some(guard),
            blocked,
            phantom: PhantomData,
        }
    }

    /// Lock [`NonPreemptRWTicketLock`] instance shared and get readable [`NonPreemptRTicketLockGuard`].
    pub fn lock_shared(&self) -> NonPreemptRTicketLockGuard<'_, T, CBs> {
        let blocked = CBs::mask_preemption(true);
        let guard = self.lock.lock_shared();

        NonPreemptRTicketLockGuard {
            guard: Some(guard),
            blocked,
            phantom: PhantomData,
        }
    }
}

impl<'a, T, CBs: Callbacks> Deref for NonPreemptRTicketLockGuard<'a, T, CBs> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &*self.guard.as_ref().unwrap()
    }
}

impl<'a, T, CBs: Callbacks> Drop for NonPreemptRTicketLockGuard<'a, T, CBs> {
    fn drop(&mut self) {
        let guard = self.guard.take();
        drop(guard);

        CBs::mask_preemption(self.blocked);
    }
}

impl<'a, T, CBs: Callbacks> Deref for NonPreemptRWTicketLockGuard<'a, T, CBs> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &*self.guard.as_ref().unwrap()
    }
}

impl<'a, T, CBs: Callbacks> DerefMut for NonPreemptRWTicketLockGuard<'a, T, CBs> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut *self.guard.as_mut().unwrap()
    }
}

impl<'a, T, CBs: Callbacks> Drop for NonPreemptRWTicketLockGuard<'a, T, CBs> {
    fn drop(&mut self) {
        let guard = self.guard.take();
        drop(guard);

        CBs::mask_preemption(self.blocked);
    }
}
