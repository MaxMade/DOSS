//! Specialized Allocator JIT Compilers in freestanding environments.

use core::alloc::Layout;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr;

use crate::jit::allocator::Allocator;
use crate::jit::allocator::ExecutableBuffer;
use crate::jit::allocator::ReadOnlyBuffer;
use crate::jit::allocator::TargetBufferType;
use crate::jit::allocator::WritableBuffer;
use crate::jit::assembler::AssemblerError;
use crate::jit::callbacks::Callbacks;
use crate::jit::callbacks::{PROT_EXEC, PROT_READ, PROT_WRITE};
use crate::utils::addr::Address;
use crate::utils::buddy_allocator::BuddyAllocator;
use crate::utils::ticketlock::TicketLock;

struct Memory {
    executable_mem: Address<c_void>,
    read_only_mem: Address<c_void>,
    read_write_mem: Address<c_void>,

    size_executable_mem: usize,
    size_read_only_mem: usize,
    size_read_write_mem: usize,
}

impl Memory {
    const fn new() -> Self {
        Self {
            executable_mem: Address::new(ptr::null()),
            read_only_mem: Address::new(ptr::null()),
            read_write_mem: Address::new(ptr::null()),

            size_executable_mem: 0,
            size_read_only_mem: 0,
            size_read_write_mem: 0,
        }
    }
}

/// Specialized Allocator JIT Compilers in freestanding environments.
pub struct FreestandingAllocator<CBs: Callbacks + Send + Sync> {
    executable_buffer_allocator: TicketLock<BuddyAllocator<5, 16>>, /* Min. Size: 32 Bytes (2^5 Bytes), Max. Size: 65536 Bytes (2^16 Bytes) */
    read_only_buffer_allocator: TicketLock<BuddyAllocator<3, 16>>, /* Min. Size: 8 Bytes (2^3 Bytes), Max. Size: 65536 Bytes (2^16 Bytes) */
    read_write_buffer_allocator: TicketLock<BuddyAllocator<3, 16>>, /* Min. Size: 8 Bytes (2^3 Bytes), Max. Size: 65536 Bytes (2^16 Bytes) */

    memory: TicketLock<Memory>,

    phantom: PhantomData<CBs>,
}

impl<CBs: Callbacks + Send + Sync> FreestandingAllocator<CBs> {
    /// Create a new [`FreestandingAllocator`].
    pub fn new() -> Self {
        Self {
            executable_buffer_allocator: TicketLock::new(BuddyAllocator::new()),
            read_only_buffer_allocator: TicketLock::new(BuddyAllocator::new()),
            read_write_buffer_allocator: TicketLock::new(BuddyAllocator::new()),
            memory: TicketLock::new(Memory::new()),
            phantom: PhantomData,
        }
    }

    /// Initialize [`FreestandingAllocator`].
    pub fn initialize(&self, mem: Address<c_void>, len: usize) {
        // TODO:
        //
        // Make this allocator safer. Similarly to the UserspaceAllocator, the protection of each
        // buffer should correspond to its actual mode.
        CBs::mprotect(mem, len, PROT_READ | PROT_WRITE | PROT_EXEC)
            .expect("Unable to update protection of buffers");

        let size_executable_mem = len / 2;
        let size_read_only_mem = len / 4;
        let size_read_write_mem = len / 4;
        assert!(size_executable_mem + size_read_only_mem + size_read_write_mem <= len);

        let executable_mem = mem.byte_add(0);
        let read_only_mem = mem.byte_add(size_executable_mem);
        let read_write_mem = mem.byte_add(size_executable_mem + size_read_only_mem);

        self.memory.cs(|memory| {
            memory.size_executable_mem = size_executable_mem;
            memory.size_read_only_mem = size_read_only_mem;
            memory.size_read_write_mem = size_read_write_mem;

            memory.executable_mem = executable_mem;
            memory.read_only_mem = read_only_mem;
            memory.read_write_mem = read_write_mem;
        });

        self.executable_buffer_allocator.cs(|allocator| {
            unsafe {
                allocator.initialize(executable_mem.try_into().unwrap(), size_executable_mem)
            };
        });

        self.read_only_buffer_allocator.cs(|allocator| {
            unsafe { allocator.initialize(read_only_mem.try_into().unwrap(), size_read_only_mem) };
        });

        self.read_write_buffer_allocator.cs(|allocator| {
            unsafe {
                allocator.initialize(read_write_mem.try_into().unwrap(), size_read_write_mem)
            };
        });
    }
}

impl<CBs: Callbacks + Send + Sync> Drop for FreestandingAllocator<CBs> {
    fn drop(&mut self) {
        todo!();
    }
}

impl<CBs: Callbacks + Send + Sync> Allocator for FreestandingAllocator<CBs> {
    fn allocate_executable_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError> {
        match self
            .executable_buffer_allocator
            .cs(|allocator| allocator.allocate(layout))
        {
            Ok(ptr) => {
                let buffer = unsafe {
                    WritableBuffer::new_virt(
                        ptr.cast(),
                        ptr.cast(),
                        layout.size(),
                        layout.align(),
                        Some(TargetBufferType::ExecutableBuffer),
                    )
                };
                log::trace!("Allocated {}", buffer);
                Ok(buffer)
            }
            Err(error) => {
                log::error!("Unable to allocate executable buffer: {}", error);
                return Err(error);
            }
        }
    }

    fn deallocate_executable_buffer(&self, buffer: ExecutableBuffer) {
        log::trace!("Freeing {}", buffer);
        let (ptr, layout) = unsafe { buffer.destroy() };

        self.read_only_buffer_allocator
            .lock()
            .deallocate(ptr, layout)
    }

    fn allocate_read_only_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError> {
        match self
            .executable_buffer_allocator
            .cs(|allocator| allocator.allocate(layout))
        {
            Ok(ptr) => {
                let buffer = unsafe {
                    WritableBuffer::new_virt(
                        ptr.cast(),
                        ptr.cast(),
                        layout.size(),
                        layout.align(),
                        Some(TargetBufferType::ExecutableBuffer),
                    )
                };
                log::trace!("Allocated {}", buffer);
                Ok(buffer)
            }
            Err(error) => {
                log::error!("Unable to allocate read-only buffer: {}", error);
                return Err(error);
            }
        }
    }

    fn deallocate_read_only_buffer(&self, buffer: ReadOnlyBuffer) {
        log::trace!("Freeing {}", buffer);
        let (ptr, layout) = unsafe { buffer.destroy() };

        self.read_only_buffer_allocator
            .lock()
            .deallocate(ptr, layout)
    }

    fn allocate_read_write_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError> {
        match self
            .executable_buffer_allocator
            .cs(|allocator| allocator.allocate(layout))
        {
            Ok(ptr) => {
                let buffer = unsafe {
                    WritableBuffer::new_virt(
                        ptr.cast(),
                        ptr.cast(),
                        layout.size(),
                        layout.align(),
                        Some(TargetBufferType::ExecutableBuffer),
                    )
                };
                log::trace!("Allocated {}", buffer);
                Ok(buffer)
            }
            Err(error) => {
                log::error!("Unable to allocate read-/writable buffer: {}", error);
                return Err(error);
            }
        }
    }

    fn deallocate_writable_buffer(&self, buffer: WritableBuffer) {
        log::trace!("Freeing {}", buffer);
        let (ptr, layout) = unsafe { buffer.destroy() };

        self.read_write_buffer_allocator
            .lock()
            .deallocate(ptr, layout)
    }

    fn promote_executable(&self, buffer: WritableBuffer) -> ExecutableBuffer {
        if !matches!(
            buffer.get_target_buffer_type(),
            Some(TargetBufferType::ExecutableBuffer)
        ) {
            panic!("Unable to convert {} to executable buffer", buffer);
        }

        log::trace!("Converting {}", buffer);
        let (ptr, layout) = unsafe { buffer.destroy() };
        let buffer = unsafe { ExecutableBuffer::new(ptr, layout.size(), layout.align()) };

        return buffer;
    }

    fn promote_read_only(&self, buffer: WritableBuffer) -> ReadOnlyBuffer {
        if !matches!(
            buffer.get_target_buffer_type(),
            Some(TargetBufferType::ExecutableBuffer)
        ) {
            panic!("Unable to convert {} to read-only buffer", buffer);
        }

        log::trace!("Converting {}", buffer);
        let (ptr, layout) = unsafe { buffer.destroy() };
        let buffer = unsafe { ReadOnlyBuffer::new(ptr, layout.size(), layout.align()) };

        return buffer;
    }

    fn demote_from_executable(&self, buffer: ExecutableBuffer) -> WritableBuffer {
        let (ptr, layout) = unsafe { buffer.destroy() };

        let buffer = unsafe {
            WritableBuffer::new(
                ptr,
                layout.size(),
                layout.align(),
                Some(TargetBufferType::ExecutableBuffer),
            )
        };
        log::trace!("Converted {}", buffer);

        buffer
    }

    fn demote_from_read_only(&self, buffer: ReadOnlyBuffer) -> WritableBuffer {
        let (ptr, layout) = unsafe { buffer.destroy() };

        let buffer = unsafe {
            WritableBuffer::new(
                ptr,
                layout.size(),
                layout.align(),
                Some(TargetBufferType::ReadOnlyBuffer),
            )
        };
        log::trace!("Converted {}", buffer);

        buffer
    }
}
