//! Non-blocking Stack based on [Treiber Stack](https://en.wikipedia.org/wiki/Treiber_stack).

use core::any::type_name;
use core::mem::size_of;
use core::slice;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

#[cfg(not(target_arch = "x86_64"))]
compile_error!("Non-blocking Stack is currently only supported on x86_64");

/// Node for [`Stack`]
#[repr(C)]
#[derive(Debug)]
pub struct StackNode {
    next: AtomicUsize,
    size: AtomicUsize,
}

impl StackNode {
    /// Create a new [`StackNode`].
    pub const fn new() -> Self {
        Self {
            next: AtomicUsize::new(0),
            size: AtomicUsize::new(0),
        }
    }

    /// Create [`StackNode`] from raw memory slice.
    pub fn from_mem(mem: &'static [u8]) -> &'static StackNode {
        if size_of::<Self>() > mem.len() {
            panic!(
                "Unable to construct {} from &[u8] of length {}",
                type_name::<Self>(),
                mem.len(),
            );
        }

        let ptr: *const u8 = mem.as_ptr();
        if ptr.align_offset(align_of::<Self>()) != 0 {
            panic!(
                "Unable to construct {} from misaligne &[u8] of length {}",
                type_name::<Self>(),
                mem.len()
            );
        }

        let node = unsafe { ptr.cast::<Self>().as_ref().unwrap() };
        node.next.store(0, AtomicOrdering::Relaxed);
        node.size.store(mem.len(), AtomicOrdering::Relaxed);

        node
    }

    /// Convert [`StackNode`] back to raw memory slice.
    pub fn to_mem(node: &'static StackNode) -> &'static [u8] {
        let len = node.size.load(AtomicOrdering::Relaxed);
        let ptr: *const _ = node;

        unsafe { slice::from_raw_parts(ptr.cast::<u8>().cast_mut(), len) }
    }
}

/// Non-blocking Stack
pub struct Stack {
    head: StackNode,
}

impl Stack {
    const COUNTER_MASK: usize = 0xFF_FF_00_00_00_00_00_00;
    const COUNTER_SHIFT: usize = 48;

    /// Create [`Stack`] instance.
    pub const fn new() -> Self {
        Self {
            head: StackNode::new(),
        }
    }

    /// Push [`StackNode`] onto [`Stack`].
    pub fn push(&self, node: &'static StackNode) {
        let mut old_head = self.head.next.load(AtomicOrdering::Relaxed);
        loop {
            let next = match (old_head & (1 << (Self::COUNTER_SHIFT - 1))) != 0 {
                true => old_head | Self::COUNTER_MASK,
                false => old_head & !Self::COUNTER_MASK,
            };

            node.next.store(next, AtomicOrdering::Relaxed);

            let mut new_head =
                (old_head & Self::COUNTER_MASK) | (node as *const _ as usize & !Self::COUNTER_MASK);
            new_head = new_head.overflowing_add(1 << Self::COUNTER_SHIFT).0;

            match self.head.next.compare_exchange(
                old_head,
                new_head,
                AtomicOrdering::Relaxed,
                AtomicOrdering::Relaxed,
            ) {
                Ok(_) => {
                    return;
                }
                Err(new_old_head) => {
                    old_head = new_old_head;
                }
            };
        }
    }

    /// Try to pop [`StackNode`] from [`Stack`].
    pub fn pop(&self) -> Option<&'static StackNode> {
        let mut old_head = self.head.next.load(AtomicOrdering::Relaxed);
        loop {
            let head = match (old_head & (1 << (Self::COUNTER_SHIFT - 1))) != 0 {
                true => old_head | Self::COUNTER_MASK,
                false => old_head & !Self::COUNTER_MASK,
            };

            let head = match unsafe { (head as *const StackNode).as_ref() } {
                Some(head) => head,
                None => {
                    // Early out: no element available
                    return None;
                }
            };

            let next = head.next.load(AtomicOrdering::Relaxed);

            let mut new_head =
                (old_head & Self::COUNTER_MASK) | (next as usize & !Self::COUNTER_MASK);
            new_head = new_head.overflowing_add(1 << Self::COUNTER_SHIFT).0;

            match self.head.next.compare_exchange(
                old_head,
                new_head,
                AtomicOrdering::Relaxed,
                AtomicOrdering::Relaxed,
            ) {
                Ok(_) => {
                    return Some(head);
                }
                Err(new_old_head) => {
                    old_head = new_old_head;
                }
            }
        }
    }

    /// Check if [`Stack`] is empty.
    pub fn is_empty(&self) -> bool {
        let head = self.head.next.load(AtomicOrdering::Relaxed);
        head & !Self::COUNTER_MASK == 0
    }
}

#[cfg(test)]
mod test {
    use super::*;

    extern crate std;

    use std::alloc::alloc;
    use std::alloc::dealloc;
    use std::alloc::Layout;
    use std::sync::Arc;
    use std::thread::spawn;
    use std::vec::Vec;

    #[test]
    fn push_pop() {
        let layout = Layout::from_size_align(16, 8).unwrap();
        let buffer_0 = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; 16]>().as_ref().unwrap()
        };

        let buffer_1 = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; 16]>().as_ref().unwrap()
        };

        let node_0 = StackNode::from_mem(buffer_0);
        let node_1 = StackNode::from_mem(buffer_1);

        let stack = Stack::new();

        assert!(stack.pop().is_none());

        stack.push(node_0);
        stack.push(node_1);

        let ret_1 = stack.pop().unwrap();
        assert!(ret_1 as *const _ == node_1 as *const _);

        let ret_0 = stack.pop().unwrap();
        assert!(ret_0 as *const _ == node_0 as *const _);

        assert!(stack.pop().is_none());

        unsafe { dealloc(buffer_0.as_ptr().cast_mut(), layout) };
        unsafe { dealloc(buffer_1.as_ptr().cast_mut(), layout) };
    }

    #[test]
    fn push_pop_concurrent() {
        const NUM_BUFFERS: usize = 8;
        const NUM_THREADS: usize = 8;
        const NUM_ITERATIONS: usize = 1024 * 1024;

        // Allocate stack nodes
        let layout = Layout::from_size_align(16, 8).unwrap();

        let mut buffers = Vec::new();
        for _ in 0..NUM_BUFFERS {
            let buffer = unsafe {
                let ptr = alloc(layout);
                ptr.cast::<[u8; 16]>().as_ref().unwrap()
            };
            buffers.push(buffer);
        }

        let mut nodes = Vec::new();
        for i in 0..NUM_BUFFERS {
            let node = StackNode::from_mem(buffers[i]);
            nodes.push(node);
        }

        // Prepare stack
        let stack = Arc::new(Stack::new());
        for i in 0..NUM_BUFFERS {
            stack.push(&nodes[i]);
        }

        // Start threads
        let mut threads = Vec::new();
        for _ in 0..NUM_THREADS {
            let s = stack.clone();

            let thread = spawn(move || {
                for _ in 0..NUM_ITERATIONS {
                    // Pop node
                    let node = loop {
                        match s.pop() {
                            Some(node) => break node,
                            None => {
                                std::hint::spin_loop();
                            }
                        }
                    };

                    // Push node
                    s.push(node);
                }
            });

            threads.push(thread);
        }

        // Join threads
        for thread in threads {
            thread.join().unwrap();
        }

        // Check final stack
        let mut result = Vec::new();
        for _ in 0..NUM_BUFFERS {
            let node = stack.pop().unwrap();
            result.push(node);
        }

        'outer: for i in 0..NUM_BUFFERS {
            let needle = &nodes[i];
            for j in 0..NUM_BUFFERS {
                let haystack = &result[j];
                if *needle as *const StackNode == *haystack as *const StackNode {
                    continue 'outer;
                }
            }

            panic!("Unable to find stack node: {:p}", *needle as *const _);
        }

        // Free stack nodes
        for i in 0..NUM_BUFFERS {
            unsafe { dealloc(buffers[i].as_ptr().cast_mut(), layout) };
        }
    }

    #[test]
    fn is_empty() {
        let layout = Layout::from_size_align(16, 8).unwrap();
        let buffer_0 = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; 16]>().as_ref().unwrap()
        };

        let buffer_1 = unsafe {
            let ptr = alloc(layout);
            ptr.cast::<[u8; 16]>().as_ref().unwrap()
        };

        let node_0 = StackNode::from_mem(buffer_0);
        let node_1 = StackNode::from_mem(buffer_1);

        let stack = Stack::new();

        assert!(stack.is_empty());

        stack.push(node_0);
        assert!(!stack.is_empty());

        stack.push(node_1);
        assert!(!stack.is_empty());

        stack.pop().unwrap();
        assert!(!stack.is_empty());

        stack.pop().unwrap();
        assert!(stack.is_empty());

        unsafe { dealloc(buffer_0.as_ptr().cast_mut(), layout) };
        unsafe { dealloc(buffer_1.as_ptr().cast_mut(), layout) };
    }
}
