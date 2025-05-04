//! Non-blocking Circular Ringbuffer

use core::marker::PhantomData;
use core::mem::MaybeUninit;
use core::sync::atomic::fence as atomic_fence;
use core::sync::atomic::AtomicBool;
use core::sync::atomic::AtomicI16;
use core::sync::atomic::AtomicI32;
use core::sync::atomic::AtomicI64;
use core::sync::atomic::AtomicI8;
use core::sync::atomic::AtomicIsize;
use core::sync::atomic::AtomicPtr;
use core::sync::atomic::AtomicU16;
use core::sync::atomic::AtomicU32;
use core::sync::atomic::AtomicU64;
use core::sync::atomic::AtomicU8;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

/// Common trait for atomic integer types.
pub trait Atomic<P> {
    /// Create atomic integer type from corresponding non-atomic typed value `p`.
    fn new(p: P) -> Self;

    /// Store a non-atomic typed value `p` to the atomic integer.
    fn store(&self, value: P, order: AtomicOrdering);

    /// Load a non-atomic typed value `p` from the atomic integer.
    fn load(&self, order: AtomicOrdering) -> P;

    /// Swap the value of an atomic integer with `p` an return its priour value.
    fn swap(&self, value: P, order: AtomicOrdering) -> P;
}

impl Atomic<bool> for AtomicBool {
    fn new(p: bool) -> Self {
        AtomicBool::new(p)
    }

    fn store(&self, value: bool, order: AtomicOrdering) {
        self.store(value, order);
    }

    fn load(&self, order: AtomicOrdering) -> bool {
        self.load(order)
    }

    fn swap(&self, value: bool, order: AtomicOrdering) -> bool {
        self.swap(value, order)
    }
}

impl<T> Atomic<*mut T> for AtomicPtr<T> {
    fn new(p: *mut T) -> Self {
        AtomicPtr::new(p)
    }

    fn store(&self, value: *mut T, order: AtomicOrdering) {
        self.store(value, order);
    }

    fn load(&self, order: AtomicOrdering) -> *mut T {
        self.load(order)
    }

    fn swap(&self, value: *mut T, order: AtomicOrdering) -> *mut T {
        self.swap(value, order)
    }
}

impl Atomic<u8> for AtomicU8 {
    fn new(p: u8) -> Self {
        AtomicU8::new(p)
    }

    fn store(&self, value: u8, order: AtomicOrdering) {
        self.store(value, order);
    }

    fn load(&self, order: AtomicOrdering) -> u8 {
        self.load(order)
    }

    fn swap(&self, value: u8, order: AtomicOrdering) -> u8 {
        self.swap(value, order)
    }
}

impl Atomic<u16> for AtomicU16 {
    fn new(p: u16) -> Self {
        AtomicU16::new(p)
    }

    fn store(&self, value: u16, order: AtomicOrdering) {
        self.store(value, order);
    }

    fn load(&self, order: AtomicOrdering) -> u16 {
        self.load(order)
    }

    fn swap(&self, value: u16, order: AtomicOrdering) -> u16 {
        self.swap(value, order)
    }
}

impl Atomic<u32> for AtomicU32 {
    fn new(p: u32) -> Self {
        AtomicU32::new(p)
    }

    fn store(&self, value: u32, order: AtomicOrdering) {
        self.store(value, order);
    }

    fn load(&self, order: AtomicOrdering) -> u32 {
        self.load(order)
    }

    fn swap(&self, value: u32, order: AtomicOrdering) -> u32 {
        self.swap(value, order)
    }
}

impl Atomic<u64> for AtomicU64 {
    fn new(p: u64) -> Self {
        AtomicU64::new(p)
    }

    fn store(&self, value: u64, order: AtomicOrdering) {
        self.store(value, order);
    }

    fn load(&self, order: AtomicOrdering) -> u64 {
        self.load(order)
    }

    fn swap(&self, value: u64, order: AtomicOrdering) -> u64 {
        self.swap(value, order)
    }
}

impl Atomic<usize> for AtomicUsize {
    fn new(p: usize) -> Self {
        AtomicUsize::new(p)
    }

    fn store(&self, value: usize, order: AtomicOrdering) {
        self.store(value, order);
    }

    fn load(&self, order: AtomicOrdering) -> usize {
        self.load(order)
    }

    fn swap(&self, value: usize, order: AtomicOrdering) -> usize {
        self.swap(value, order)
    }
}

impl Atomic<i8> for AtomicI8 {
    fn new(p: i8) -> Self {
        AtomicI8::new(p)
    }

    fn store(&self, valie: i8, order: AtomicOrdering) {
        self.store(valie, order);
    }

    fn load(&self, order: AtomicOrdering) -> i8 {
        self.load(order)
    }

    fn swap(&self, valie: i8, order: AtomicOrdering) -> i8 {
        self.swap(valie, order)
    }
}

impl Atomic<i16> for AtomicI16 {
    fn new(p: i16) -> Self {
        AtomicI16::new(p)
    }

    fn store(&self, valie: i16, order: AtomicOrdering) {
        self.store(valie, order);
    }

    fn load(&self, order: AtomicOrdering) -> i16 {
        self.load(order)
    }

    fn swap(&self, valie: i16, order: AtomicOrdering) -> i16 {
        self.swap(valie, order)
    }
}

impl Atomic<i32> for AtomicI32 {
    fn new(p: i32) -> Self {
        AtomicI32::new(p)
    }

    fn store(&self, valie: i32, order: AtomicOrdering) {
        self.store(valie, order);
    }

    fn load(&self, order: AtomicOrdering) -> i32 {
        self.load(order)
    }

    fn swap(&self, valie: i32, order: AtomicOrdering) -> i32 {
        self.swap(valie, order)
    }
}

impl Atomic<i64> for AtomicI64 {
    fn new(p: i64) -> Self {
        AtomicI64::new(p)
    }

    fn store(&self, valie: i64, order: AtomicOrdering) {
        self.store(valie, order);
    }

    fn load(&self, order: AtomicOrdering) -> i64 {
        self.load(order)
    }

    fn swap(&self, valie: i64, order: AtomicOrdering) -> i64 {
        self.swap(valie, order)
    }
}

impl Atomic<isize> for AtomicIsize {
    fn new(p: isize) -> Self {
        AtomicIsize::new(p)
    }

    fn store(&self, value: isize, order: AtomicOrdering) {
        self.store(value, order);
    }

    fn load(&self, order: AtomicOrdering) -> isize {
        self.load(order)
    }

    fn swap(&self, value: isize, order: AtomicOrdering) -> isize {
        self.swap(value, order)
    }
}

#[repr(align(64))]
struct Element<P, A: Atomic<P>> {
    element: A,
    available: AtomicBool,
    phantom: PhantomData<P>,
}

impl<P, A: Atomic<P>> Element<P, A> {
    fn write(&self, p: P) {
        self.element.store(p, AtomicOrdering::Relaxed);

        atomic_fence(AtomicOrdering::Release);

        let prev = self.available.swap(true, AtomicOrdering::Release);
        assert!(prev == false);
    }

    fn read(&self) -> P {
        let result = self.element.load(AtomicOrdering::Relaxed);

        atomic_fence(AtomicOrdering::Acquire);

        let prev = self.available.swap(false, AtomicOrdering::Relaxed);
        assert!(prev == true);

        result
    }
}

/// Generic circular ringbuffer with maximum `CAPACITY` for storing non-atomic integer types `P`.
pub struct GenericRingBuffer<P: Copy, A: Atomic<P>, const CAPACITY: usize> {
    elements: [Element<P, A>; CAPACITY],
    phantom: PhantomData<P>,
    descriptor: AtomicUsize,
}

impl<P: Copy, A: Atomic<P>, const CAPACITY: usize> GenericRingBuffer<P, A, CAPACITY> {
    const COUNTER_SHIFT: usize = 0; /* Lower 8 bit are always the counter */
    const PRODUCER_SHIFT: usize = 8;
    const CONSUMER_SHIFT: usize = (usize::BITS as usize) / 2 + 4;

    const COUNTER_MASK: usize = 0xFF; /* Lower 8 bit are always the counter */
    const CONSUMER_MASK: usize = usize::MAX << Self::CONSUMER_SHIFT;
    const PRODUCER_MASK: usize = !(Self::COUNTER_MASK | Self::CONSUMER_MASK);

    /// Create an empty `GenericRingBuffer`].
    pub const fn new() -> Self {
        Self {
            elements: unsafe { MaybeUninit::zeroed().assume_init() },
            phantom: PhantomData,
            descriptor: AtomicUsize::new(0),
        }
    }

    /// Try to push a new element to [`GenericRingBuffer`].
    ///
    /// On success, `Ok(p)` is returned; otherwise `Err(p)` is returned.
    pub fn push(&self, p: P) -> Result<P, P> {
        let mut descriptor = self.descriptor.load(AtomicOrdering::Relaxed);
        let index = loop {
            let produce_idx = (descriptor & Self::PRODUCER_MASK) >> Self::PRODUCER_SHIFT;
            let consume_idx = (descriptor & Self::CONSUMER_MASK) >> Self::CONSUMER_SHIFT;
            let counter = (descriptor & Self::COUNTER_MASK) >> Self::COUNTER_SHIFT;

            // Increment producer index
            let new_produce_idx = (produce_idx + 1) % CAPACITY;

            // Early out: no space left
            if new_produce_idx == consume_idx {
                return Err(p);
            } else if self.elements[produce_idx]
                .available
                .load(AtomicOrdering::Relaxed)
            {
                return Err(p);
            }

            // Increment counter
            let new_counter = counter + 1;

            // Combine indices and counter
            let next = ((new_produce_idx << Self::PRODUCER_SHIFT) & Self::PRODUCER_MASK)
                | ((consume_idx << Self::CONSUMER_SHIFT) & Self::CONSUMER_MASK)
                | ((new_counter << Self::COUNTER_SHIFT) & Self::COUNTER_MASK);

            match self.descriptor.compare_exchange(
                descriptor,
                next,
                AtomicOrdering::Relaxed,
                AtomicOrdering::Relaxed,
            ) {
                Ok(_) => break produce_idx,
                Err(curr) => {
                    descriptor = curr;
                }
            }
        };

        self.elements[index].write(p);

        Ok(p)
    }

    /// Try to pop the oldest element from [`GenericRingBuffer`].
    pub fn pop(&self) -> Option<P> {
        let mut descriptor = self.descriptor.load(AtomicOrdering::Relaxed);
        let index = loop {
            let produce_idx = (descriptor & Self::PRODUCER_MASK) >> Self::PRODUCER_SHIFT;
            let consume_idx = (descriptor & Self::CONSUMER_MASK) >> Self::CONSUMER_SHIFT;
            let counter = (descriptor & Self::COUNTER_MASK) >> Self::COUNTER_SHIFT;

            // Early out: no element available
            if consume_idx == produce_idx {
                return None;
            } else if !self.elements[consume_idx]
                .available
                .load(AtomicOrdering::Relaxed)
            {
                return None;
            }

            // Increment consumer index
            let new_consume_idx = (consume_idx + 1) % CAPACITY;

            // Increment counter
            let new_counter = counter + 1;

            // Combine indices and counter
            let next = ((produce_idx << Self::PRODUCER_SHIFT) & Self::PRODUCER_MASK)
                | ((new_consume_idx << Self::CONSUMER_SHIFT) & Self::CONSUMER_MASK)
                | ((new_counter << Self::COUNTER_SHIFT) & Self::COUNTER_MASK);

            match self.descriptor.compare_exchange(
                descriptor,
                next,
                AtomicOrdering::Relaxed,
                AtomicOrdering::Relaxed,
            ) {
                Ok(_) => break consume_idx,
                Err(curr) => {
                    descriptor = curr;
                }
            }
        };

        let p = self.elements[index].read();

        Some(p)
    }
}

/// Alias of [`GenericRingBuffer`] for [`bool`].
pub type RingBufferBool<const CAPACITY: usize> = GenericRingBuffer<bool, AtomicBool, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`bool`].
pub type RingBufferPtr<T, const CAPACITY: usize> =
    GenericRingBuffer<*mut T, AtomicPtr<T>, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`u8`].
pub type RingBufferU8<const CAPACITY: usize> = GenericRingBuffer<u8, AtomicU8, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`u16`].
pub type RingBufferU16<const CAPACITY: usize> = GenericRingBuffer<u16, AtomicU16, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`u32`].
pub type RingBufferU32<const CAPACITY: usize> = GenericRingBuffer<u32, AtomicU32, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`u64`].
pub type RingBufferU64<const CAPACITY: usize> = GenericRingBuffer<u64, AtomicU64, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`usize`].
pub type RingBufferUsize<const CAPACITY: usize> = GenericRingBuffer<usize, AtomicUsize, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`i8`].
pub type RingBufferI8<const CAPACITY: usize> = GenericRingBuffer<i8, AtomicI8, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`i16`].
pub type RingBufferI16<const CAPACITY: usize> = GenericRingBuffer<i16, AtomicI16, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`i32`].
pub type RingBufferI32<const CAPACITY: usize> = GenericRingBuffer<i32, AtomicI32, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`i64`].
pub type RingBufferI64<const CAPACITY: usize> = GenericRingBuffer<i64, AtomicI64, CAPACITY>;

/// Alias of [`GenericRingBuffer`] for [`isize`].
pub type RingBufferIsize<const CAPACITY: usize> = GenericRingBuffer<isize, AtomicIsize, CAPACITY>;

#[cfg(test)]
mod tests {
    use super::*;

    extern crate std;

    #[test]
    fn check_shifts() {
        if usize::BITS == 64 {
            assert!(RingBufferU8::<8>::COUNTER_SHIFT == 0);
            assert!(RingBufferU8::<8>::PRODUCER_SHIFT == 8);
            assert!(RingBufferU8::<8>::CONSUMER_SHIFT == 36);
        } else if usize::BITS == 32 {
            todo!();
        }
    }

    #[test]
    fn check_masks() {
        if usize::BITS == 64 {
            assert!(RingBufferU8::<8>::COUNTER_MASK == 0x00_00_00_00_00_00_00_FF);
            assert!(RingBufferU8::<8>::PRODUCER_MASK == 0x00_00_00_0F_FF_FF_FF_00);
            assert!(RingBufferU8::<8>::CONSUMER_MASK == 0xFF_FF_FF_F0_00_00_00_00);
        } else {
            todo!();
        }
    }

    #[test]
    fn push() {
        let buffer = RingBufferU8::<8>::new();

        let result = buffer.push(0);
        assert!(result.is_ok());

        let result = buffer.push(1);
        assert!(result.is_ok());

        let result = buffer.push(2);
        assert!(result.is_ok());

        let result = buffer.push(3);
        assert!(result.is_ok());

        let result = buffer.push(4);
        assert!(result.is_ok());

        let result = buffer.push(5);
        assert!(result.is_ok());

        let result = buffer.push(6);
        assert!(result.is_ok());

        let result = buffer.push(7);
        assert!(result.is_err());
    }

    #[test]
    fn pop() {
        let buffer = RingBufferU8::<8>::new();

        let result = buffer.push(0);
        assert!(result.is_ok());

        let result = buffer.push(1);
        assert!(result.is_ok());

        let result = buffer.push(2);
        assert!(result.is_ok());

        let result = buffer.push(3);
        assert!(result.is_ok());

        let result = buffer.push(4);
        assert!(result.is_ok());

        let result = buffer.push(5);
        assert!(result.is_ok());

        let result = buffer.push(6);
        assert!(result.is_ok());

        let result = buffer.push(7);
        assert!(result.is_err());

        let result = buffer.pop();
        assert!(result == Some(0));

        let result = buffer.pop();
        assert!(result == Some(1));

        let result = buffer.pop();
        assert!(result == Some(2));

        let result = buffer.pop();
        assert!(result == Some(3));

        let result = buffer.pop();
        assert!(result == Some(4));

        let result = buffer.pop();
        assert!(result == Some(5));

        let result = buffer.pop();
        assert!(result == Some(6));

        let result = buffer.pop();
        assert!(result == None);

        let result = buffer.pop();
        assert!(result == None);
    }

    #[test]
    fn producer_consumer() {
        // Determine test setting
        const NUM_PRODUCERS: usize = 4;
        const NUM_CONSUMERS: usize = 2;
        const SET_SIZE: usize = 32 * 1024;
        const NUM_ITERATIONS: usize = 1024;

        let input: [u16; SET_SIZE] = core::array::from_fn(|i| i as _);

        // Create ring buffer
        let buffer = std::sync::Arc::new(RingBufferU16::<16>::new());

        for _ in 0..NUM_ITERATIONS {
            // Spawn producer
            let producer_ids = std::sync::Arc::new(AtomicUsize::new(0));
            let mut producers = std::vec::Vec::with_capacity(NUM_PRODUCERS);
            for _ in 0..NUM_PRODUCERS {
                let buffer = buffer.clone();
                let producer_ids = producer_ids.clone();

                let thread = std::thread::spawn(move || {
                    let id = producer_ids.fetch_add(1, AtomicOrdering::Relaxed);

                    let mut idx = id;
                    while let Some(input) = input.get(idx) {
                        while buffer.push(*input).is_err() {}
                        idx += NUM_PRODUCERS;
                    }
                });
                producers.push(thread);
            }

            // Spawn consumers
            let mut consumers = std::vec::Vec::with_capacity(NUM_CONSUMERS);
            for _ in 0..NUM_CONSUMERS {
                let buffer = buffer.clone();

                let thread = std::thread::spawn(move || {
                    let mut output = [0; SET_SIZE / 2];

                    let mut idx = 0;
                    while let Some(output) = output.get_mut(idx) {
                        let element = loop {
                            if let Some(element) = buffer.pop() {
                                break element;
                            }
                        };

                        *output = element;

                        idx += 1;
                    }

                    output
                });
                consumers.push(thread);
            }

            // Join producers
            for producer in producers {
                producer.join().unwrap();
            }

            // Join consumers
            let mut output = std::vec::Vec::new();
            for consumer in consumers {
                let result = consumer.join().unwrap();
                output.extend(result.into_iter());
            }
            output.sort();

            // Check result
            for i in 0..SET_SIZE {
                assert!(output[i] == i as _);
            }
        }
    }
}
