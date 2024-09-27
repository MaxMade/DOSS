#![cfg(test)]

extern crate std;

use core::alloc::Allocator;
use core::alloc::Layout;
use core::ffi::c_void;
use core::ops::DerefMut;
use core::ptr::NonNull;

use alloc::vec::Vec;

use std::sync::Mutex;

use crate::assembler::buddy_allocator::BuddyAllocator;
use crate::tests::common;

#[derive(Debug)]
struct LockedBuddyAllocator<const MIN_LOG_SIZE: usize, const MAX_LOG_SIZE: usize>(
    Mutex<BuddyAllocator<MIN_LOG_SIZE, MAX_LOG_SIZE>>,
);

impl<const MIN_LOG_SIZE: usize, const MAX_LOG_SIZE: usize>
    LockedBuddyAllocator<MIN_LOG_SIZE, MAX_LOG_SIZE>
{
    fn new(ptr: NonNull<c_void>, size: usize) -> Self {
        let allocator = Self(Mutex::new(BuddyAllocator::new()));
        let mut locked_allocator = allocator.0.lock().unwrap();
        unsafe { locked_allocator.initialize(ptr, size) };
        drop(locked_allocator);
        allocator
    }
}

unsafe impl<const MIN_LOG_SIZE: usize, const MAX_LOG_SIZE: usize> Allocator
    for LockedBuddyAllocator<MIN_LOG_SIZE, MAX_LOG_SIZE>
{
    fn allocate(&self, layout: Layout) -> Result<NonNull<[u8]>, std::alloc::AllocError> {
        let mut allocator = self.0.lock().unwrap();
        match allocator.allocate(layout) {
            Ok(ptr) => Ok(NonNull::slice_from_raw_parts(ptr.cast(), layout.size())),
            Err(error) => panic!("Unable to perform allocation: {}", error),
        }
    }

    unsafe fn deallocate(&self, ptr: NonNull<u8>, layout: Layout) {
        let mut allocator = self.0.lock().unwrap();
        allocator.deallocate(ptr.cast(), layout);
    }
}

impl<const MIN_LOG_SIZE: usize, const MAX_LOG_SIZE: usize> Drop
    for LockedBuddyAllocator<MIN_LOG_SIZE, MAX_LOG_SIZE>
{
    fn drop(&mut self) {
        let mut allocator = self.0.lock().unwrap();
        let mut target: BuddyAllocator<MIN_LOG_SIZE, MAX_LOG_SIZE> = BuddyAllocator::new();

        core::mem::swap(allocator.deref_mut(), &mut target);

        let (ptr, size) = target.cleanup();
        deallocate_page(ptr, size);
    }
}

fn allocate_page() -> (NonNull<c_void>, usize) {
    let size = unsafe { usize::try_from(libc::sysconf(libc::_SC_PAGESIZE)).unwrap() };

    let mem = unsafe {
        libc::mmap(
            core::ptr::null_mut(),
            size,
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_ANONYMOUS | libc::MAP_PRIVATE,
            -1,
            0,
        )
    };
    if mem == libc::MAP_FAILED {
        panic!();
    }

    (NonNull::new(mem.cast()).unwrap(), size)
}

fn deallocate_page(ptr: NonNull<c_void>, size: usize) {
    unsafe {
        let ret = libc::munmap(ptr.as_ptr(), size);
        if ret == -1 {
            panic!()
        }
    }
}

#[test]
fn initialize_allocator() {
    common::init();

    let mut allocator = BuddyAllocator::<3, 9>::new();
    let (page, size) = allocate_page();
    unsafe { allocator.initialize(page, size) };

    let (page, size) = allocator.cleanup();
    deallocate_page(page, size);
}

#[test]
fn alloc_twice_dealloc_twice() {
    common::init();
    let mut allocator = BuddyAllocator::<3, 9>::new();
    let (page, size) = allocate_page();
    unsafe { allocator.initialize(page, size) };

    let layout = Layout::new::<usize>();
    let mut a_ptr: NonNull<usize> = allocator.allocate(layout).unwrap().cast();
    let a = unsafe { a_ptr.as_mut() };
    *a = usize::MAX;

    let mut b_ptr: NonNull<usize> = allocator.allocate(layout).unwrap().cast();
    let b = unsafe { b_ptr.as_mut() };
    *b = usize::MIN;

    assert!(*a == usize::MAX);
    assert!(*b == usize::MIN);

    allocator.deallocate(b_ptr.cast(), layout);
    assert!(*a == usize::MAX);
    allocator.deallocate(a_ptr.cast(), layout);

    let (page, size) = allocator.cleanup();
    deallocate_page(page, size);
}

#[test]
fn alloc_dealloc_twice() {
    common::init();

    let mut allocator = BuddyAllocator::<3, 9>::new();
    let (page, size) = allocate_page();
    unsafe { allocator.initialize(page, size) };

    let layout = Layout::new::<usize>();

    let a: NonNull<usize> = allocator.allocate(layout).unwrap().cast();
    allocator.deallocate(a.cast(), layout);

    let a: NonNull<usize> = allocator.allocate(layout).unwrap().cast();
    allocator.deallocate(a.cast(), layout);

    let (page, size) = allocator.cleanup();
    deallocate_page(page, size);
}

#[test]
fn alloc_max_dealloc_max() {
    common::init();

    let mut allocator = BuddyAllocator::<3, 9>::new();
    let (page, size) = allocate_page();
    unsafe { allocator.initialize(page, size) };

    let num_max_allocs = size / allocator.max_alloc_size();
    let layout = Layout::from_size_align(allocator.max_alloc_size(), 1).unwrap();

    let mut allocations = Vec::with_capacity(num_max_allocs);
    for _ in 0..num_max_allocs {
        allocations.push(allocator.allocate(layout).unwrap());
    }

    let allocation = allocator.allocate(Layout::new::<usize>());
    assert!(allocation.is_err());

    while let Some(allocation) = allocations.pop() {
        allocator.deallocate(allocation, layout);
    }

    let (page, size) = allocator.cleanup();
    deallocate_page(page, size);
}

#[test]
fn vec() {
    common::init();

    let (page, size) = allocate_page();
    let allocator = LockedBuddyAllocator::<3, 9>::new(page, size);

    let mut got_set = Vec::new_in(allocator);
    let mut expected_set = Vec::new();

    // Input values
    let values = [
        42, 30, 21, 55, 26, 62, 4, 5, 39, 54, 37, 59, 38, 41, 13, 31, 53, 36, 33, 6, 46, 56, 8, 47,
        60, 10, 44, 29, 24, 23, 61, 28,
    ];

    let positions = [3, 10, 15, 16, 18, 23, 28, 31];
    let mut drop_positions = &positions[..];

    for (i, value) in values.iter().enumerate() {
        if matches!(drop_positions.first(), Some(pos) if *pos == i) {
            let got_ret = got_set.pop();
            let expected_ret = expected_set.pop();
            assert!(got_ret == expected_ret);
            drop_positions = &drop_positions[1..];
        }

        let got_ret = got_set.push(value);
        let expected_ret = expected_set.push(value);
        assert!(got_ret == expected_ret);
    }

    assert!(got_set.len() == expected_set.len());

    for (got, expected) in expected_set.iter().zip(got_set.iter()) {
        assert!(got == expected);
    }
}
