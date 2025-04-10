//! Simple bump allocator.

use core::alloc::Allocator;
use core::alloc::Layout;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr;
use core::ptr::NonNull;
use core::sync::atomic::AtomicU8;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::alloc::AllocError;

use crate::jit::callbacks::Callbacks;

const STATE_UNUSED: u8 = 0;
const STATE_PREEMPTABLE_PENDING: u8 = 1 << 0;
const STATE_NON_PREEMPTABLE_PENDING: u8 = 1 << 1;

/// Simple bump allocator.
#[derive(Debug)]
pub struct BumpAllocator<'a> {
    start: *mut c_void,
    remaining: &'a AtomicUsize,
    saved: usize,

    preemptable: bool,
    state: &'a AtomicU8,
}

unsafe impl<'a> Allocator for BumpAllocator<'a> {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let size = layout.size();
        let align = layout.align();

        let mut remaining = self.remaining.load(AtomicOrdering::Relaxed);
        let ptr = loop {
            if remaining < size {
                return Err(AllocError);
            }

            let new = remaining - size;
            match self.remaining.compare_exchange(
                remaining,
                new,
                AtomicOrdering::Relaxed,
                AtomicOrdering::Relaxed,
            ) {
                Ok(_) => break unsafe { self.start.byte_add(new) },
                Err(updated) => remaining = updated,
            };
        };

        // Check required alignment
        if ptr.align_offset(align) != 0 {
            panic!(
                "Unable to satisfy alignment requirements of allocation: {:#x}",
                align
            );
        }

        Ok(NonNull::slice_from_raw_parts(
            NonNull::new(ptr.cast()).unwrap(),
            size,
        ))
    }

    unsafe fn deallocate(&self, _: NonNull<u8>, _: Layout) {
        // Nothing to do here!
    }
}

unsafe impl<'a> Sync for BumpAllocator<'a> {}

impl<'a> Drop for BumpAllocator<'a> {
    fn drop(&mut self) {
        self.remaining.store(self.saved, AtomicOrdering::Relaxed);

        if self.preemptable {
            self.state
                .fetch_add(!STATE_PREEMPTABLE_PENDING, AtomicOrdering::Relaxed);
        } else {
            self.state
                .fetch_add(!STATE_NON_PREEMPTABLE_PENDING, AtomicOrdering::Relaxed);
        }
    }
}

/// Factory to produce [`BumpAllocator`]s.
#[derive(Debug)]
pub struct BumpAllocatorFactory<CBs: Callbacks> {
    start: *mut c_void,
    remaining: AtomicUsize,
    state: AtomicU8,
    phantom: PhantomData<CBs>,
}

impl<CBs: Callbacks> BumpAllocatorFactory<CBs> {
    /// Create an new [`BumpAllocatorFactory`] instance.
    pub const fn new() -> Self {
        Self {
            start: ptr::null_mut(),
            remaining: AtomicUsize::new(0),
            state: AtomicU8::new(STATE_UNUSED),
            phantom: PhantomData,
        }
    }

    /// Initialize underlying allocator.
    pub fn initialize(&mut self, mem: *mut c_void, size: usize) {
        if !self.start.is_null() {
            panic!("Unable to re-initialize allocator!");
        }

        self.start = mem;
        *self.remaining.get_mut() = size;
    }

    /// Get size of allocatable memory in bytes.
    pub fn remaining(&self) -> usize {
        self.remaining.load(AtomicOrdering::Relaxed)
    }

    /// Try to produce new [`BumpAllocator`].
    pub fn produce(&self) -> Option<BumpAllocator> {
        // Check if produce was used more than once if the current context
        let preemptable = CBs::preemptable();
        let success = match preemptable {
            true => {
                self.state
                    .fetch_or(STATE_PREEMPTABLE_PENDING, AtomicOrdering::Relaxed)
                    & STATE_PREEMPTABLE_PENDING
                    == 0
            }
            false => {
                self.state
                    .fetch_or(STATE_NON_PREEMPTABLE_PENDING, AtomicOrdering::Relaxed)
                    & STATE_NON_PREEMPTABLE_PENDING
                    == 0
            }
        };
        if !success {
            panic!("Unexpected use of bump allocator");
        }

        // Get remaining memory
        let saved = self.remaining.load(AtomicOrdering::Relaxed);

        // Create new bump allocator
        let allocator = BumpAllocator {
            start: self.start,
            remaining: &self.remaining,
            state: &self.state,
            preemptable,
            saved,
        };

        Some(allocator)
    }
}

unsafe impl<CBs: Callbacks> Sync for BumpAllocatorFactory<CBs> {}
