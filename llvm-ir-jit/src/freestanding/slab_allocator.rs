//! Concurrent lock-free Slab allocator.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr::{null_mut, NonNull};
use core::slice;

use core::alloc::Allocator;

use crate::utils::stack::{Stack, StackNode};
/// Concurrent lock-free Slab allocator.
pub struct SlabAllocator {
    stacks: [Stack; 27],
}

impl SlabAllocator {
    const MIN_ALLOC_SIZE_LOG: usize = 0x4;
    const MIN_ALLOC_SIZE: usize = 1 << Self::MIN_ALLOC_SIZE_LOG;

    const MAX_ALLOC_SIZE_LOG: usize = 0x1e;
    const MAX_ALLOC_SIZE: usize = 1 << Self::MAX_ALLOC_SIZE_LOG;

    const NUM_STACKS: usize = Self::MAX_ALLOC_SIZE_LOG - Self::MIN_ALLOC_SIZE_LOG + 1;

    /// Create an empty [`SlabAllocator`].
    pub const fn new() -> Self {
        // XXX: Very, very ugly code... Make it a better place someday...
        Self {
            stacks: [
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
                Stack::new(),
            ],
        }
    }

    /// Initialize [`SlabAllocator`] with static memory pool.
    pub unsafe fn initialize(&self, mem: &'static [u8]) {
        // Align start of mem to minimal allocation size
        let ptr = mem.as_ptr();
        let reminder = ptr.align_offset(Self::MIN_ALLOC_SIZE);

        // Early out: mem is too small
        if reminder >= mem.len() {
            return;
        }
        let mem = &mem[reminder..];

        // Round size of mem down to next power of two
        let len = 1 << (usize::BITS - mem.len().leading_zeros() - 1);

        // Early out: mem is too small
        if len < Self::MIN_ALLOC_SIZE {
            return;
        }
        let mem = &mem[0..len];

        // Split memory if necessary
        if len > Self::MAX_ALLOC_SIZE {
            todo!();
        }

        // Calculate index based on size
        let index = Self::size_to_index(len);

        // Push element
        let node = StackNode::from_mem(mem);
        self.stacks[index].push(node);
    }

    /// Attempt to allocate a block of memory.
    ///
    /// On success, returns a `NonNull<[u8]>` meeting the size and alignment guarantees of `layout`.
    pub fn allocate(&self, layout: Layout) -> Option<NonNull<[u8]>> {
        // Perform alignment requirement check
        if layout.align() > Self::MIN_ALLOC_SIZE {
            panic!("Maximum supported alignmnt: {}", Self::MIN_ALLOC_SIZE);
        }

        // Perform size requirement check
        if layout.size() > Self::MAX_ALLOC_SIZE {
            panic!("Maximum supported size: {}", Self::MAX_ALLOC_SIZE);
        }

        let index = Self::size_to_index(layout.size());
        for i in index..Self::NUM_STACKS {
            // Try to allocate region
            if let Some(tmp) = self.stacks[i].pop() {
                let mut mem = StackNode::to_mem(tmp);

                // Split region till fitting size is found
                for j in (index + 1..=i).rev() {
                    let (left, right) = mem.split_at(mem.len() / 2);
                    let node = StackNode::from_mem(right);
                    self.stacks[j - 1].push(node);

                    mem = left;
                }

                return Some(mem.into());
            }
        }

        None
    }

    /// Deallocates the memory referenced by ptr.
    ///
    /// # Safety
    /// - `ptr` must denote a block of memory currently allocated via this [`SlabAllocator`]
    /// - `layout` must fit that block of memory.

    pub unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        let size = usize::max(Self::round_up(layout.size()), Self::MIN_ALLOC_SIZE);

        let mem = unsafe { slice::from_raw_parts(ptr.as_ptr(), size) };
        let node = StackNode::from_mem(mem);

        let index = Self::size_to_index(size);
        self.stacks[index].push(node);
    }

    /// Round up to the next power of `2` greater or equal to `value`.
    fn round_up(value: usize) -> usize {
        value.next_power_of_two()
    }

    /// Calculate index based on given [`size`].
    fn size_to_index(size: usize) -> usize {
        // Round up to the next power of two.
        let size = Self::round_up(size);

        let size_log = size.ilog2() as usize;
        let index = size_log.saturating_sub(Self::MIN_ALLOC_SIZE_LOG);
        assert!(index <= Self::NUM_STACKS);

        index
    }
}

unsafe impl Allocator for SlabAllocator {
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, core::alloc::AllocError> {
        match self.allocate(layout) {
            Some(mem) => Ok(mem),
            None => Err(core::alloc::AllocError {}),
        }
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        unsafe { self.deallocate(ptr, layout) }
    }
}

unsafe impl GlobalAlloc for SlabAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        match self.allocate(layout) {
            Some(mem) => mem.as_ptr().cast(),
            None => null_mut(),
        }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if let Some(ptr) = NonNull::new(ptr) {
            unsafe { self.deallocate(ptr, layout) };
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    extern crate std;

    use std::alloc::alloc;
    use std::alloc::dealloc;
    use std::alloc::Layout;

    #[test]
    fn round_up_zero() {
        assert!(SlabAllocator::round_up(0) == 1);
    }

    #[test]
    fn round_up_power_of_two() {
        assert!(SlabAllocator::round_up(2) == 2);
    }

    #[test]
    fn round_up_non_power_of_two() {
        assert!(SlabAllocator::round_up(3) == 4);
    }

    #[test]
    fn size_to_index_zero() {
        assert!(SlabAllocator::size_to_index(0) == 0);
    }

    #[test]
    fn size_to_index_min() {
        assert!(SlabAllocator::size_to_index(SlabAllocator::MIN_ALLOC_SIZE) == 0);
    }

    #[test]
    fn size_to_index_min_plus_one() {
        assert!(SlabAllocator::size_to_index(SlabAllocator::MIN_ALLOC_SIZE + 1) == 1);
    }

    #[test]
    fn size_to_index_min_times_two() {
        assert!(SlabAllocator::size_to_index(SlabAllocator::MIN_ALLOC_SIZE * 2) == 1);
    }

    #[test]
    fn size_to_index_min_times_two_plus_one() {
        assert!(SlabAllocator::size_to_index(SlabAllocator::MIN_ALLOC_SIZE * 2 + 1) == 2);
    }

    #[test]
    fn size_to_index_min_times_3() {
        assert!(SlabAllocator::size_to_index(SlabAllocator::MIN_ALLOC_SIZE * 3) == 2);
    }

    #[test]
    fn size_to_index_min_times_3_plus_one() {
        assert!(SlabAllocator::size_to_index(SlabAllocator::MIN_ALLOC_SIZE * 3 + 1) == 2);
    }

    #[test]
    fn size_to_index_min_times_4() {
        assert!(SlabAllocator::size_to_index(SlabAllocator::MIN_ALLOC_SIZE * 4) == 2);
    }

    #[test]
    fn size_to_index_min_times_4_plus_one() {
        assert!(SlabAllocator::size_to_index(SlabAllocator::MIN_ALLOC_SIZE * 4 + 1) == 3);
    }

    #[test]
    fn size_to_index_max() {
        assert!(
            SlabAllocator::size_to_index(SlabAllocator::MAX_ALLOC_SIZE)
                == SlabAllocator::NUM_STACKS - 1
        );
    }

    #[test]
    fn initialize_invalid_len() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let layout =
            Layout::from_size_align(SlabAllocator::MIN_ALLOC_SIZE, SlabAllocator::MIN_ALLOC_SIZE)
                .unwrap();
        let buffer = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; SlabAllocator::MIN_ALLOC_SIZE]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[0..SlabAllocator::MIN_ALLOC_SIZE / 2];
        unsafe { allocator.initialize(mem) };

        for i in 0..SlabAllocator::NUM_STACKS {
            assert!(allocator.stacks[i].is_empty());
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn initialize_invalid_alignment() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let layout = Layout::from_size_align(
            SlabAllocator::MIN_ALLOC_SIZE + 1,
            SlabAllocator::MIN_ALLOC_SIZE,
        )
        .unwrap();
        let buffer = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; SlabAllocator::MIN_ALLOC_SIZE + 1]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[1..];
        unsafe { allocator.initialize(mem) };

        for i in 0..SlabAllocator::NUM_STACKS {
            assert!(allocator.stacks[i].is_empty());
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn initialize_min_size() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let layout =
            Layout::from_size_align(SlabAllocator::MIN_ALLOC_SIZE, SlabAllocator::MIN_ALLOC_SIZE)
                .unwrap();
        let buffer = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; SlabAllocator::MIN_ALLOC_SIZE]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[..];
        unsafe { allocator.initialize(mem) };

        for i in 0..SlabAllocator::NUM_STACKS {
            if i == 0 {
                assert!(!allocator.stacks[i].is_empty());
            } else {
                assert!(allocator.stacks[i].is_empty());
            }
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn initialize_min_size_times_two() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let layout = Layout::from_size_align(
            SlabAllocator::MIN_ALLOC_SIZE * 2,
            SlabAllocator::MIN_ALLOC_SIZE,
        )
        .unwrap();
        let buffer = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; SlabAllocator::MIN_ALLOC_SIZE * 2]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[..];
        unsafe { allocator.initialize(mem) };

        for i in 0..SlabAllocator::NUM_STACKS {
            if i == 1 {
                assert!(!allocator.stacks[i].is_empty());
            } else {
                assert!(allocator.stacks[i].is_empty());
            }
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn initialize_min_size_times_two_plus_one() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let layout = Layout::from_size_align(
            SlabAllocator::MIN_ALLOC_SIZE * 2 + 1,
            SlabAllocator::MIN_ALLOC_SIZE,
        )
        .unwrap();
        let buffer = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; SlabAllocator::MIN_ALLOC_SIZE * 2 + 1]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[..];
        unsafe { allocator.initialize(mem) };

        for i in 0..SlabAllocator::NUM_STACKS {
            if i == 1 {
                assert!(!allocator.stacks[i].is_empty());
            } else {
                assert!(allocator.stacks[i].is_empty());
            }
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn initialize_min_size_times_three() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let layout = Layout::from_size_align(
            SlabAllocator::MIN_ALLOC_SIZE * 3,
            SlabAllocator::MIN_ALLOC_SIZE,
        )
        .unwrap();
        let buffer = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; SlabAllocator::MIN_ALLOC_SIZE * 3]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[..];
        unsafe { allocator.initialize(mem) };

        for i in 0..SlabAllocator::NUM_STACKS {
            if i == 1 {
                assert!(!allocator.stacks[i].is_empty());
            } else {
                assert!(allocator.stacks[i].is_empty());
            }
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn initialize_min_size_times_three_plus_one() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let layout = Layout::from_size_align(
            SlabAllocator::MIN_ALLOC_SIZE * 3 + 1,
            SlabAllocator::MIN_ALLOC_SIZE,
        )
        .unwrap();
        let buffer = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; SlabAllocator::MIN_ALLOC_SIZE * 3 + 1]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[..];
        unsafe { allocator.initialize(mem) };

        for i in 0..SlabAllocator::NUM_STACKS {
            if i == 1 {
                assert!(!allocator.stacks[i].is_empty());
            } else {
                assert!(allocator.stacks[i].is_empty());
            }
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn initialize_min_size_times_four() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let layout = Layout::from_size_align(
            SlabAllocator::MIN_ALLOC_SIZE * 4,
            SlabAllocator::MIN_ALLOC_SIZE,
        )
        .unwrap();
        let buffer = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; SlabAllocator::MIN_ALLOC_SIZE * 4]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[..];
        unsafe { allocator.initialize(mem) };

        for i in 0..SlabAllocator::NUM_STACKS {
            if i == 2 {
                assert!(!allocator.stacks[i].is_empty());
            } else {
                assert!(allocator.stacks[i].is_empty());
            }
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn initialize_min_size_times_four_plus_one() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let layout = Layout::from_size_align(
            SlabAllocator::MIN_ALLOC_SIZE * 4 + 1,
            SlabAllocator::MIN_ALLOC_SIZE,
        )
        .unwrap();
        let buffer = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; SlabAllocator::MIN_ALLOC_SIZE * 4 + 1]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[..];
        unsafe { allocator.initialize(mem) };

        for i in 0..SlabAllocator::NUM_STACKS {
            if i == 2 {
                assert!(!allocator.stacks[i].is_empty());
            } else {
                assert!(allocator.stacks[i].is_empty());
            }
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn allocate_deallocate_min_size() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let layout =
            Layout::from_size_align(SlabAllocator::MIN_ALLOC_SIZE, SlabAllocator::MIN_ALLOC_SIZE)
                .unwrap();
        let buffer = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; SlabAllocator::MIN_ALLOC_SIZE]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[..];
        unsafe { allocator.initialize(mem) };

        let result = allocator.allocate(layout).unwrap();
        assert!(result.as_ptr() as *const u8 == mem.as_ptr() as *const u8);

        for i in 0..SlabAllocator::NUM_STACKS {
            assert!(allocator.stacks[i].is_empty());
        }

        let ptr = result.as_ptr();
        unsafe { allocator.deallocate(NonNull::new(ptr.cast()).unwrap(), layout) };

        for i in 0..SlabAllocator::NUM_STACKS {
            if i == 0 {
                assert!(!allocator.stacks[i].is_empty());
            } else {
                assert!(allocator.stacks[i].is_empty());
            }
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn allocate_deallocate_splitting() {
        let allocator = SlabAllocator::new();

        // Allocate memory
        let allocator_layout = Layout::from_size_align(
            4 * SlabAllocator::MIN_ALLOC_SIZE,
            SlabAllocator::MIN_ALLOC_SIZE,
        )
        .unwrap();
        let buffer = unsafe {
            let ptr = alloc(allocator_layout);
            ptr.cast::<[u8; 4 * SlabAllocator::MIN_ALLOC_SIZE]>()
                .as_ref()
                .unwrap()
        };

        let mem = &buffer[..];
        unsafe { allocator.initialize(mem) };

        let allocation_layout =
            Layout::from_size_align(SlabAllocator::MIN_ALLOC_SIZE, SlabAllocator::MIN_ALLOC_SIZE)
                .unwrap();

        let result_0 = allocator.allocate(allocation_layout).unwrap();
        assert!(result_0.as_ptr() as *const u8 == mem[0..].as_ptr() as *const u8);

        let result_1 = allocator.allocate(allocation_layout).unwrap();
        assert!(
            result_1.as_ptr() as *const u8
                == mem[SlabAllocator::MIN_ALLOC_SIZE..].as_ptr() as *const u8
        );

        let result_2 = allocator.allocate(allocation_layout).unwrap();
        assert!(
            result_2.as_ptr() as *const u8
                == mem[2 * SlabAllocator::MIN_ALLOC_SIZE..].as_ptr() as *const u8
        );

        let result_3 = allocator.allocate(allocation_layout).unwrap();
        assert!(
            result_3.as_ptr() as *const u8
                == mem[3 * SlabAllocator::MIN_ALLOC_SIZE..].as_ptr() as *const u8
        );

        for i in 0..SlabAllocator::NUM_STACKS {
            assert!(allocator.stacks[i].is_empty());
        }

        let ptr_0 = result_0.as_ptr();
        unsafe { allocator.deallocate(NonNull::new(ptr_0.cast()).unwrap(), allocation_layout) };

        let ptr_1 = result_1.as_ptr();
        unsafe { allocator.deallocate(NonNull::new(ptr_1.cast()).unwrap(), allocation_layout) };

        let ptr_2 = result_2.as_ptr();
        unsafe { allocator.deallocate(NonNull::new(ptr_2.cast()).unwrap(), allocation_layout) };

        let ptr_3 = result_3.as_ptr();
        unsafe { allocator.deallocate(NonNull::new(ptr_3.cast()).unwrap(), allocation_layout) };

        for i in 0..SlabAllocator::NUM_STACKS {
            if i == 0 {
                assert!(!allocator.stacks[i].is_empty());
            } else {
                assert!(allocator.stacks[i].is_empty());
            }
        }

        let result_3 = allocator.allocate(allocation_layout).unwrap();
        assert!(
            result_3.as_ptr() as *const u8
                == mem[3 * SlabAllocator::MIN_ALLOC_SIZE..].as_ptr() as *const u8
        );

        let result_2 = allocator.allocate(allocation_layout).unwrap();
        assert!(
            result_2.as_ptr() as *const u8
                == mem[2 * SlabAllocator::MIN_ALLOC_SIZE..].as_ptr() as *const u8
        );

        let result_1 = allocator.allocate(allocation_layout).unwrap();
        assert!(
            result_1.as_ptr() as *const u8
                == mem[SlabAllocator::MIN_ALLOC_SIZE..].as_ptr() as *const u8
        );

        let result_0 = allocator.allocate(allocation_layout).unwrap();
        assert!(result_0.as_ptr() as *const u8 == mem[0..].as_ptr() as *const u8);

        for i in 0..SlabAllocator::NUM_STACKS {
            assert!(allocator.stacks[i].is_empty());
        }

        let ptr_3 = result_1.as_ptr();
        unsafe { allocator.deallocate(NonNull::new(ptr_3.cast()).unwrap(), allocation_layout) };

        let ptr_2 = result_1.as_ptr();
        unsafe { allocator.deallocate(NonNull::new(ptr_2.cast()).unwrap(), allocation_layout) };

        let ptr_1 = result_1.as_ptr();
        unsafe { allocator.deallocate(NonNull::new(ptr_1.cast()).unwrap(), allocation_layout) };

        let ptr_0 = result_0.as_ptr();
        unsafe { allocator.deallocate(NonNull::new(ptr_0.cast()).unwrap(), allocation_layout) };

        for i in 0..SlabAllocator::NUM_STACKS {
            if i == 0 {
                assert!(!allocator.stacks[i].is_empty());
            } else {
                assert!(allocator.stacks[i].is_empty());
            }
        }

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), allocator_layout) };
    }

    #[test]
    fn vector() {
        use std::vec::Vec;

        const MEM_SIZE: usize = 4096;

        let allocator = SlabAllocator::new();

        // Allocate memory
        let allocator_layout =
            Layout::from_size_align(MEM_SIZE, SlabAllocator::MIN_ALLOC_SIZE).unwrap();
        let buffer = unsafe {
            let ptr = alloc(allocator_layout);
            ptr.cast::<[u8; MEM_SIZE]>().as_ref().unwrap()
        };

        let mem = &buffer[..];
        unsafe { allocator.initialize(mem) };

        // Create vector
        let mut vector: Vec<u8, SlabAllocator> = Vec::new_in(allocator);

        vector.push(0);
        vector.push(1);
        vector.push(2);
        vector.push(3);

        assert!(vector[0] == 0);
        assert!(vector[1] == 1);
        assert!(vector[2] == 2);
        assert!(vector[3] == 3);

        drop(vector);

        // Free memory
        unsafe { dealloc(buffer.as_ptr().cast_mut(), allocator_layout) };
    }
}
