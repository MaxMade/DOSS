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

/// Simple bump allocator.
#[derive(Debug)]
pub struct BumpAllocator<'a> {
    start: *mut c_void,
    remaining: &'a AtomicUsize,
    state: &'a AtomicU8,
    saved: usize,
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
        // TODO: Optimize me!
    }
}

unsafe impl<'a> Sync for BumpAllocator<'a> {}

impl<'a> Clone for BumpAllocator<'a> {
    fn clone(&self) -> Self {
        panic!("Unable to clone allocator!")
    }
}

impl<'a> Drop for BumpAllocator<'a> {
    fn drop(&mut self) {
        self.remaining.store(self.saved, AtomicOrdering::Relaxed);
        self.state.fetch_sub(1, AtomicOrdering::Relaxed);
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
            state: AtomicU8::new(0),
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

    /// Try to produce new [`BumpAllocator`].
    pub fn produce(&self) -> Option<BumpAllocator> {
        let prev_state = self.state.fetch_add(1, AtomicOrdering::Relaxed);
        if prev_state != 0 {
            // Check if preemptiv context
            let blocked = CBs::mask_preemption(true);
            CBs::mask_preemption(blocked);

            // If non-preemtive context and not unused: no allocator for you!
            if !blocked {
                return None;
            }

            // If preemtive context and already in used, no allocator for you!
            if prev_state > 1 {
                return None;
            }
        }

        let saved = self.remaining.load(AtomicOrdering::Relaxed);

        let allocator = BumpAllocator {
            start: self.start,
            remaining: &self.remaining,
            state: &self.state,
            saved,
        };

        Some(allocator)
    }
}

unsafe impl<CBs: Callbacks> Sync for BumpAllocatorFactory<CBs> {}
