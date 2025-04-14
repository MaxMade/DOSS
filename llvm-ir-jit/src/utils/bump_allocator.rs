//! Simple bump allocator.

use core::alloc::Allocator;
use core::alloc::Layout;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr;
use core::ptr::NonNull;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::alloc::AllocError;

use crate::jit::callbacks::Callbacks;

/// Simple bump allocator.
#[derive(Debug)]
pub struct BumpAllocator<'a> {
    start: *mut c_void,
    remaining: &'a AtomicUsize,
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

            // Allocate memory
            let mut new = remaining - size;

            // Align memory
            let ptr = unsafe { self.start.byte_add(new) };
            new -= (ptr as usize) % align;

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
    }
}

/// Factory to produce [`BumpAllocator`]s.
#[derive(Debug)]
pub struct BumpAllocatorFactory<CBs: Callbacks> {
    start: *mut c_void,
    remaining: AtomicUsize,
    phantom: PhantomData<CBs>,
}

impl<CBs: Callbacks> BumpAllocatorFactory<CBs> {
    /// Create an new [`BumpAllocatorFactory`] instance.
    pub const fn new() -> Self {
        Self {
            start: ptr::null_mut(),
            remaining: AtomicUsize::new(0),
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
    pub fn produce(&self, token: BumpAllocatorToken) -> Option<BumpAllocator> {
        // Invalidate token
        let _ = token;

        // Check if produce was used more than once if the current context
        let saved = self.remaining.load(AtomicOrdering::Relaxed);

        // Create new bump allocator
        let allocator = BumpAllocator {
            start: self.start,
            remaining: &self.remaining,
            saved,
        };

        Some(allocator)
    }
}

unsafe impl<CBs: Callbacks> Sync for BumpAllocatorFactory<CBs> {}

/// Token required by [`BumpAllocatorFactory::produce`].
#[derive(Debug)]
pub struct BumpAllocatorToken(PhantomData<()>);

impl BumpAllocatorToken {
    /// Create a new token required by [`BumpAllocatorFactory::produce`].
    ///
    /// # Safety
    /// Within a specific resource-constrained execution environment (e.g. non-preemtable context),
    /// only a single [`BumpAllocator`] must exists. Thus, the caller must ensure that only
    /// such a [`BumpAllocatorToken`] exists, otherwise [`BumpAllocatorFactory::produce`] may be
    /// used multiple times.
    pub const unsafe fn create() -> Self {
        BumpAllocatorToken(PhantomData)
    }
}
