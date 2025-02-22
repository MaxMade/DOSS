//! Global allocator for freestanding binaries/libraries.

use buddy_system_allocator::LockedHeap;

/// Global allocator for freestanding binaries/libraries.
#[global_allocator]
pub static HEAP: LockedHeap<32> = LockedHeap::<32>::new();
