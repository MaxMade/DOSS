//! Safe RAII Ticketlock Implementation

use core::cell::UnsafeCell;
use core::ops::Deref;
use core::ops::DerefMut;
use core::sync::atomic::AtomicU64;
use core::sync::atomic::Ordering as AtomicOrdering;

const TICKET_MASK: u64 = 0xFF_FF_FF_00_00_00_00_00;
const READER_MASK: u64 = 0x00_00_00_FF_FF_F0_00_00;
const WRITER_MASK: u64 = 0x00_00_00_00_00_0F_FF_FF;

const TICKET_SHIFT: u64 = 40;
const READER_SHIFT: u64 = 20;
const WRITER_SHIFT: u64 = 0;

/// Ticketlock
pub struct RWTicketLock<T> {
    serving: AtomicU64,
    ticket: AtomicU64,
    data: UnsafeCell<T>,
}

/// Reader guard for implicit unlocking of [`RWTicketLock`]
pub struct RTicketLockGuard<'a, T: 'a> {
    serving: &'a AtomicU64,
    data: &'a T,
}

/// Writer guard for implicit unlocking of [`RWTicketLock`]
pub struct RWTicketLockGuard<'a, T: 'a> {
    serving: &'a AtomicU64,
    data: &'a mut T,
}
impl<T> RWTicketLock<T> {
    /// Create a new [`RWTicketLock`] instance.
    pub const fn new(value: T) -> Self {
        Self {
            serving: AtomicU64::new(0),
            ticket: AtomicU64::new(0),
            data: UnsafeCell::new(value),
        }
    }

    /// Returns a mutable reference to the underlying data.
    ///
    /// Since this call borrows the [`RWTicketLock`] mutably, no actual locking needs to take place –
    /// the mutable borrow statically guarantees no locks exist.
    pub fn get_mut(&mut self) -> &mut T {
        self.data.get_mut()
    }

    /// Lock [`RWTicketLock`] instance exclusively and get readable/writable [`RWTicketLockGuard`].
    pub fn lock_exclusive(&self) -> RWTicketLockGuard<'_, T> {
        let mut ticket = self.ticket.load(AtomicOrdering::Relaxed);
        loop {
            // Increment ticket count
            let mut new_ticket = ticket & TICKET_MASK;
            new_ticket = new_ticket.overflowing_add(1 << TICKET_SHIFT).0;
            new_ticket = new_ticket & TICKET_MASK;

            // Copy number of requesting readers
            let new_readers = ticket & READER_MASK;

            // Register a new requesting writer
            let mut new_writers = ticket & WRITER_MASK;
            new_writers = new_writers.overflowing_add(1 << WRITER_SHIFT).0;
            new_writers = new_writers & WRITER_MASK;

            let new = new_ticket | new_readers | new_writers;

            match self.ticket.compare_exchange(
                ticket,
                new,
                AtomicOrdering::Acquire,
                AtomicOrdering::Relaxed,
            ) {
                Ok(_) => break,
                Err(value) => {
                    ticket = value;
                    core::hint::spin_loop();
                }
            }
        }

        // Wait for ticket
        while self.serving.load(AtomicOrdering::Acquire) & TICKET_MASK != ticket & TICKET_MASK {
            core::hint::spin_loop();
        }

        // Return ticketlock guard
        unsafe {
            RWTicketLockGuard {
                serving: &self.serving,
                data: &mut *self.data.get(),
            }
        }
    }

    /// Lock [`RWTicketLock`] instance shared and get readable [`RTicketLockGuard`].
    pub fn lock_shared(&self) -> RTicketLockGuard<'_, T> {
        let mut ticket = self.ticket.load(AtomicOrdering::Relaxed);
        loop {
            // Increment ticket count
            let mut new_ticket = ticket & TICKET_MASK;
            new_ticket = new_ticket.overflowing_add(1 << TICKET_SHIFT).0;
            new_ticket = new_ticket & TICKET_MASK;

            // Register a new requesting reader
            let mut new_readers = ticket & READER_MASK;
            new_readers = new_readers.overflowing_add(1 << READER_SHIFT).0;
            new_readers = new_readers & READER_MASK;

            // Copy number of requesting writers
            let new_writers = ticket & WRITER_MASK;

            let new = new_ticket | new_readers | new_writers;

            match self.ticket.compare_exchange(
                ticket,
                new,
                AtomicOrdering::Acquire,
                AtomicOrdering::Relaxed,
            ) {
                Ok(_) => break,
                Err(value) => {
                    ticket = value;
                    core::hint::spin_loop();
                }
            }
        }

        // Wait for writers
        while self.serving.load(AtomicOrdering::Acquire) & WRITER_MASK != ticket & WRITER_MASK {
            core::hint::spin_loop();
        }

        // Return ticketlock guard
        unsafe {
            RTicketLockGuard {
                serving: &self.serving,
                data: &*self.data.get(),
            }
        }
    }
}

unsafe impl<T: Send> Send for RWTicketLock<T> {}
unsafe impl<T: Send> Sync for RWTicketLock<T> {}

impl<'a, T> Deref for RTicketLockGuard<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.data
    }
}

impl<'a, T> Drop for RTicketLockGuard<'a, T> {
    fn drop(&mut self) {
        let mut serving = self.serving.load(AtomicOrdering::Relaxed);

        loop {
            // Increment ticket count
            let mut new_ticket = serving & TICKET_MASK;
            new_ticket = new_ticket.overflowing_add(1 << TICKET_SHIFT).0;
            new_ticket = new_ticket & TICKET_MASK;

            // Signal finished reader
            let mut new_readers = serving & READER_MASK;
            new_readers = new_readers.overflowing_add(1 << READER_SHIFT).0;
            new_readers = new_readers & READER_MASK;

            // Copy writer count
            let new_writer = serving & WRITER_MASK;

            let new = new_ticket | new_readers | new_writer;

            match self.serving.compare_exchange(
                serving,
                new,
                AtomicOrdering::Release,
                AtomicOrdering::Relaxed,
            ) {
                Ok(_) => break,
                Err(value) => {
                    serving = value;
                    core::hint::spin_loop();
                }
            }
        }
    }
}

impl<'a, T> Deref for RWTicketLockGuard<'a, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.data
    }
}

impl<'a, T> DerefMut for RWTicketLockGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.data
    }
}

impl<'a, T> Drop for RWTicketLockGuard<'a, T> {
    fn drop(&mut self) {
        let mut serving = self.serving.load(AtomicOrdering::Relaxed);

        loop {
            // Increment ticket count
            let mut new_ticket = serving & TICKET_MASK;
            new_ticket = new_ticket.overflowing_add(1 << TICKET_SHIFT).0;
            new_ticket = new_ticket & TICKET_MASK;

            // Copy reader count
            let new_readers = serving & READER_MASK;

            // Signal finished writer
            let mut new_writer = serving & WRITER_MASK;
            new_writer = new_writer.overflowing_add(1 << WRITER_SHIFT).0;
            new_writer = new_writer & WRITER_MASK;

            let new = new_ticket | new_readers | new_writer;

            match self.serving.compare_exchange(
                serving,
                new,
                AtomicOrdering::Release,
                AtomicOrdering::Relaxed,
            ) {
                Ok(_) => break,
                Err(value) => {
                    serving = value;
                    core::hint::spin_loop();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    extern crate std;

    fn get_iteration_count() -> usize {
        match std::env::var("ITERATION_COUNT") {
            Ok(value) => match str::parse::<usize>(value.as_str()) {
                Ok(count) => count,
                Err(_) => panic!(
                    "Unable to convert environment variable \"ITERATION_COUNT= {}\" to an interger value",
                    value
                ),
            },
            _ => 1_000_000,
        }
    }

    fn get_num_threads() -> usize {
        match std::env::var("THREAD_COUNT") {
            Ok(value) => match str::parse::<usize>(value.as_str()) {
                Ok(count) => count,
                Err(_) => panic!(
                    "Unable to convert environment variable \"THREAD_COUNT = {}\" to an interger value",
                    value
                ),
            },
            _ => 4,
        }
    }

    fn get_ratio() -> usize {
        match std::env::var("RATIO") {
            Ok(value) => match str::parse::<usize>(value.as_str()) {
                Ok(count) => count,
                Err(_) => panic!(
                    "Unable to convert environment variable \"RATIO = {}\" to an interger value",
                    value
                ),
            },
            _ => 3,
        }
    }

    #[test]
    fn lock_exclusive() {
        // Get test configuration
        let iteration_count = get_iteration_count();
        let num_threads = get_num_threads();

        // Spawn threads
        let lock = std::sync::Arc::new(RWTicketLock::new(0));
        let mut threads = std::vec::Vec::with_capacity(num_threads);
        for _ in 0..num_threads {
            let lock = lock.clone();
            let thread = std::thread::spawn(move || {
                for _ in 0..iteration_count {
                    let mut guard = lock.lock_exclusive();
                    *guard += 1;
                }
            });
            threads.push(thread);
        }

        // Check results
        for thread in threads {
            thread.join().expect("Unable to join thread");
        }

        let mut lock = std::sync::Arc::into_inner(lock).unwrap();
        assert!(*lock.get_mut() == num_threads * iteration_count);
    }

    #[test]
    fn lock_shared_exclusive() {
        // Get test configuration
        const NUM_ELEMENTS: usize = 2000;

        let iteration_count = get_iteration_count();
        let num_threads = get_num_threads();
        let ratio = get_ratio();
        let num_readers = ratio * (num_threads / (ratio + 1));
        let num_writers = num_threads / (ratio + 1);

        // Prepare elements
        let lock = std::sync::Arc::new(RWTicketLock::new(std::array::from_fn::<
            usize,
            NUM_ELEMENTS,
            _,
        >(|i| i + 1)));

        // Spawn writers
        let mut writers = std::vec::Vec::with_capacity(num_writers);
        for _ in 0..num_writers {
            let lock = lock.clone();
            let thread = std::thread::spawn(move || {
                for _ in 0..iteration_count {
                    let mut guard = lock.lock_exclusive();

                    for i in (0..NUM_ELEMENTS).rev() {
                        guard[i] += 1;
                    }
                }
            });
            writers.push(thread);
        }

        // Spawn readers
        let mut readers = std::vec::Vec::with_capacity(num_readers);
        for _ in 0..num_readers {
            let lock = lock.clone();
            let thread = std::thread::spawn(move || {
                for _ in 0..iteration_count {
                    let guard = lock.lock_exclusive();

                    let mut iter = guard.iter().peekable();
                    while let Some(curr) = iter.next() {
                        if let Some(next) = iter.peek() {
                            assert!(*curr + 1 == **next);
                        }
                    }
                }
            });
            readers.push(thread);
        }
    }
}
