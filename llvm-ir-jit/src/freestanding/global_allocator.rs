//! Global allocator for freestanding binaries/libraries.

use core::alloc::{GlobalAlloc, Layout};
use core::ffi::c_void;
use core::ptr::{self, NonNull};
use core::slice;
use core::sync::atomic::{AtomicPtr, AtomicUsize, Ordering as AtomicOrdering};

use crate::freestanding::slab_allocator::SlabAllocator;
use crate::jit::callbacks::Callbacks;
use crate::jit::freestanding_callbacks::FreestandingCallbacks;
use crate::utils::addr::Address;

/// Global allocator for freestanding binaries/libraries.
#[global_allocator]
pub static HEAP: Heap = Heap::new();

/// Global allocator for freestanding binaries/libraries.
pub struct Heap {
    internal: SlabAllocator,
    mem: AtomicPtr<c_void>,
    size: AtomicUsize,

    cur_consumption: AtomicUsize,
    max_consumption: AtomicUsize,
}

impl Heap {
    /// Create a new [`Heap`] instance.
    pub const fn new() -> Self {
        Self {
            internal: SlabAllocator::new(),
            mem: AtomicPtr::new(ptr::null_mut()),
            size: AtomicUsize::new(0),
            cur_consumption: AtomicUsize::new(0),
            max_consumption: AtomicUsize::new(0),
        }
    }

    /// Initialize [`Heap`] using memory range `[mem, mem + size[`
    pub fn initialize(&self, mem: NonNull<c_void>, size: usize) {
        unsafe {
            let slice = slice::from_raw_parts(mem.as_ptr().cast(), size);
            self.internal.initialize(slice)
        };

        self.mem.store(mem.as_ptr(), AtomicOrdering::Release);
        self.size.store(size, AtomicOrdering::Release);
    }

    /// Get current memory consumptions.
    pub fn current_mem_consumption(&self) -> usize {
        self.cur_consumption.load(AtomicOrdering::Relaxed)
    }

    /// Get maximum memory consumptions.
    pub fn maximum_mem_consumption(&self) -> usize {
        self.max_consumption.load(AtomicOrdering::Relaxed)
    }
}

unsafe impl GlobalAlloc for Heap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let consumption = self
            .cur_consumption
            .fetch_add(layout.size(), AtomicOrdering::Relaxed);
        self.max_consumption
            .fetch_max(consumption + layout.size(), AtomicOrdering::Relaxed);

        // Fast path: try to use internal allocator.
        let ptr = self.internal.alloc(layout);
        if !ptr.is_null() {
            return ptr;
        }

        // Slow path: use external allocator.
        let size = layout.size();
        let align = layout.align();
        match FreestandingCallbacks::malloc(size) {
            Some(ptr) => {
                let ptr = ptr.as_ptr();
                if ptr as usize % align != 0 {
                    panic!("Unaligned pointer");
                }

                ptr as _
            }
            None => ptr::null_mut(),
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        self.cur_consumption
            .fetch_sub(layout.size(), AtomicOrdering::Relaxed);

        let start = self.mem.load(AtomicOrdering::Relaxed) as *mut u8;
        let end = unsafe { start.byte_add(self.size.load(AtomicOrdering::Relaxed)) } as *mut u8;

        // Fast path: try to use internal allocator.
        if start <= ptr && ptr < end {
            self.internal.dealloc(ptr, layout);

        // Slow path: use external allocator.
        } else {
            FreestandingCallbacks::free(Address::new(ptr as _))
        }
    }
}
