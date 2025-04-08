//! Simple bump allocator.

use core::alloc::Allocator;
use core::alloc::Layout;
use core::ffi::c_void;
use core::ptr;
use core::ptr::NonNull;

use alloc::alloc::AllocError;

use crate::jit::callbacks::Callbacks;
use crate::utils::thread_local::ThreadLocalStorage;

/// Simple bump allocator.
#[derive(Debug)]
pub struct BumpAllocator {
    start: *mut u8,
    curr: *mut u8,
}

impl BumpAllocator {
    /// Create emtpy [`BumpAllocator`].
    pub const fn new() -> Self {
        Self {
            start: ptr::null_mut(),
            curr: ptr::null_mut(),
        }
    }

    /// Initialize [`BumpAllocator`].
    ///
    /// # Panic
    /// The [`BumpAllocator`] must only be initialized once; otherwise this function will
    /// [`panic`].
    pub fn initialize(&mut self, mem: *mut c_void, size: usize) {
        if !self.start.is_null() || !self.curr.is_null() {
            panic!("Unable to reinitialize BumpAllocator");
        }

        self.start = mem as _;
        self.curr = unsafe { mem.byte_add(size) } as _;
    }

    fn allocate(&mut self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let size = layout.size();
        let align = layout.align();

        // Check if sufficient memory is available
        let remaining = unsafe { usize::try_from(self.curr.offset_from(self.start)).unwrap() };
        if remaining < size {
            return Err(AllocError);
        }

        // Allocate memory
        self.curr = unsafe { self.curr.byte_sub(size) };

        // Turn allocated memory into region
        let region = NonNull::slice_from_raw_parts(NonNull::new(self.curr.cast()).unwrap(), size);

        // Check required alignment
        if self.curr.align_offset(align) != 0 {
            panic!(
                "Unable to satisfy alignment requirements of allocation: {:#x}",
                align
            );
        }

        Ok(region)
    }

    unsafe fn deallocate(&mut self, ptr: NonNull<u8>, layout: Layout) {
        if self.curr != ptr.as_ptr().cast() {
            panic!(
                "Unable to free non-adjecent memory! Expected: {:p}, Got: {:p}",
                self.curr, ptr
            );
        }

        self.curr = self.curr.byte_add(layout.size());
    }
}

/// Thread-local [`BumpAllocator`] implementation.
#[derive(Debug, Clone)]
pub struct BumpAllocators<'a, CBs: Callbacks>(&'a ThreadLocalStorage<BumpAllocator, CBs>);

impl<'a, CBs: Callbacks> BumpAllocators<'a, CBs> {
    /// Create an new [`BumpAllocators`] instance.
    pub const fn new(allocators: &'a ThreadLocalStorage<BumpAllocator, CBs>) -> Self {
        Self(allocators)
    }
}

unsafe impl<'a, CBs: Callbacks> Allocator for BumpAllocators<'a, CBs> {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, AllocError> {
        let allocator = self.0.get_mut();
        allocator.allocate(layout)
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        let allocator = self.0.get_mut();
        allocator.deallocate(ptr, layout)
    }
}

impl Clone for BumpAllocator {
    fn clone(&self) -> Self {
        panic!("Unable to clone BumpAllocator")
    }
}
