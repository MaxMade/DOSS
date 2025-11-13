//! Specialized Allocator JIT Compilers in freestanding environments.

use core::alloc::Layout;
use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr::NonNull;

use alloc::slice;

use crate::assembler::assembler::AssemblerError;
use crate::jit::allocator::Allocator;
use crate::jit::allocator::ExecutableBuffer;
use crate::jit::allocator::ReadOnlyBuffer;
use crate::jit::allocator::TargetBufferType;
use crate::jit::allocator::WritableBuffer;
use crate::jit::callbacks::Callbacks;
use crate::utils::buddy_allocator::BuddyAllocator;
use crate::utils::ticketlock::TicketLock;

/// Specialized Allocator JIT Compilers in freestanding environments.
pub struct FreestandingAllocator<CBs: Callbacks + Send + Sync> {
    executable_buffer_allocator: TicketLock<BuddyAllocator<5, 16>>, /* Min. Size: 32 Bytes (2^5 Bytes), Max. Size: 65536 Bytes (2^16 Bytes) */
    read_only_buffer_allocator: TicketLock<BuddyAllocator<3, 16>>, /* Min. Size: 8 Bytes (2^3 Bytes), Max. Size: 65536 Bytes (2^16 Bytes) */
    read_write_buffer_allocator: TicketLock<BuddyAllocator<3, 29>>, /* Min. Size: 8 Bytes (2^3 Bytes), Max. Size: 536870912 Bytes (2^16 Bytes) */

    phantom: PhantomData<CBs>,
}

impl<CBs: Callbacks + Send + Sync> FreestandingAllocator<CBs> {
    /// Create a new [`FreestandingAllocator`].
    pub fn new() -> Self {
        let mut executable_buffer_allocator = BuddyAllocator::new();
        unsafe {
            let (executable_mem, size_executable_mem) = CBs::initial_pool_read_execute();
            executable_buffer_allocator
                .initialize(executable_mem.try_into().unwrap(), size_executable_mem)
        };

        let mut read_only_buffer_allocator = BuddyAllocator::new();
        unsafe {
            let (read_only_mem, size_read_only_mem) = CBs::initial_pool_read_only();
            read_only_buffer_allocator
                .initialize(read_only_mem.try_into().unwrap(), size_read_only_mem)
        };

        let mut read_write_buffer_allocator = BuddyAllocator::new();
        unsafe {
            let (read_write_mem, size_read_write_mem) = CBs::initial_pool_read_write();
            read_write_buffer_allocator
                .initialize(read_write_mem.try_into().unwrap(), size_read_write_mem)
        };

        Self {
            executable_buffer_allocator: TicketLock::new(executable_buffer_allocator),
            read_only_buffer_allocator: TicketLock::new(read_only_buffer_allocator),
            read_write_buffer_allocator: TicketLock::new(read_write_buffer_allocator),

            phantom: PhantomData,
        }
    }

    /// Get current memory read-only consumptions.
    pub fn current_ro_mem_consumption(&self) -> usize {
        self.read_only_buffer_allocator
            .lock()
            .current_mem_consumption()
    }

    /// Get maximum memory read-only consumptions.
    pub fn maximum_ro_mem_consumption(&self) -> usize {
        self.read_only_buffer_allocator
            .lock()
            .maximum_mem_consumption()
    }

    /// Get current memory read-write consumptions.
    pub fn current_rw_mem_consumption(&self) -> usize {
        self.read_write_buffer_allocator
            .lock()
            .current_mem_consumption()
    }

    /// Get maximum memory read-write consumptions.
    pub fn maximum_rw_mem_consumption(&self) -> usize {
        self.read_write_buffer_allocator
            .lock()
            .maximum_mem_consumption()
    }

    /// Get current memory executable consumptions.
    pub fn current_rx_mem_consumption(&self) -> usize {
        self.executable_buffer_allocator
            .lock()
            .current_mem_consumption()
    }

    /// Get maximum memory executable consumptions.
    pub fn maximum_rx_mem_consumption(&self) -> usize {
        self.executable_buffer_allocator
            .lock()
            .maximum_mem_consumption()
    }
}

impl<CBs: Callbacks + Send + Sync> Drop for FreestandingAllocator<CBs> {
    fn drop(&mut self) {
        todo!();
    }
}

impl<CBs: Callbacks + Send + Sync> Allocator for FreestandingAllocator<CBs> {
    fn allocate_executable_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError> {
        // Allocate scratchpad
        let virt = unsafe {
            match NonNull::new(alloc::alloc::alloc(layout)) {
                Some(virt) => virt,
                None => return Err(AssemblerError::OutOfMemory),
            }
        };

        match self
            .executable_buffer_allocator
            .cs(|allocator| allocator.allocate(layout))
        {
            Ok(ptr) => {
                let buffer = unsafe {
                    WritableBuffer::new_virt(
                        ptr.cast(),
                        virt.cast(),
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

        self.executable_buffer_allocator
            .lock()
            .deallocate(ptr, layout)
    }

    fn allocate_read_only_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError> {
        // Allocate scratchpad
        let virt = unsafe {
            match NonNull::new(alloc::alloc::alloc(layout)) {
                Some(virt) => virt,
                None => return Err(AssemblerError::OutOfMemory),
            }
        };

        match self
            .read_only_buffer_allocator
            .cs(|allocator| allocator.allocate(layout))
        {
            Ok(ptr) => {
                let buffer = unsafe {
                    WritableBuffer::new_virt(
                        ptr.cast(),
                        virt.cast(),
                        layout.size(),
                        layout.align(),
                        Some(TargetBufferType::ReadOnlyBuffer),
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
            .read_write_buffer_allocator
            .cs(|allocator| allocator.allocate(layout))
        {
            Ok(ptr) => {
                let buffer = unsafe {
                    WritableBuffer::new_virt(
                        ptr.cast(),
                        ptr.cast(),
                        layout.size(),
                        layout.align(),
                        None,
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
        let virt = buffer.get_virt_start();
        let (ptr, layout) = unsafe { buffer.destroy() };

        // Copy data
        unsafe {
            let size = layout.size();
            let src: &[u8] = slice::from_raw_parts(virt.as_ptr().cast(), size);
            let dst: &mut [u8] = slice::from_raw_parts_mut(ptr.as_ptr().cast(), size);
            CBs::mmemcpy(dst, src);
        }

        let buffer = unsafe { ExecutableBuffer::new(ptr, layout.size(), layout.align()) };

        // Free scratchpad
        unsafe { alloc::alloc::dealloc(virt.as_ptr().cast(), layout) };

        return buffer;
    }

    fn promote_read_only(&self, buffer: WritableBuffer) -> ReadOnlyBuffer {
        if !matches!(
            buffer.get_target_buffer_type(),
            Some(TargetBufferType::ReadOnlyBuffer)
        ) {
            panic!("Unable to convert {} to read-only buffer", buffer);
        }

        log::trace!("Converting {}", buffer);
        let virt = buffer.get_virt_start();
        let (ptr, layout) = unsafe { buffer.destroy() };

        // Copy data
        unsafe {
            let size = layout.size();
            let src: &[u8] = slice::from_raw_parts(virt.as_ptr().cast(), size);
            let dst: &mut [u8] = slice::from_raw_parts_mut(ptr.as_ptr().cast(), size);
            CBs::mmemcpy(dst, src);
        }

        let buffer = unsafe { ReadOnlyBuffer::new(ptr, layout.size(), layout.align()) };

        // Free scratchpad
        unsafe { alloc::alloc::dealloc(virt.as_ptr().cast(), layout) };

        return buffer;
    }

    fn demote_from_executable(
        &self,
        buffer: ExecutableBuffer,
    ) -> Result<WritableBuffer, AssemblerError> {
        let (ptr, layout) = unsafe { buffer.destroy() };

        // Allocate scratchpad
        let virt: NonNull<c_void> = unsafe {
            match NonNull::new(alloc::alloc::alloc(layout)) {
                Some(virt) => virt.cast(),
                None => return Err(AssemblerError::OutOfMemory),
            }
        };

        // Copy data
        unsafe {
            let size = layout.size();
            let src: &[u8] = slice::from_raw_parts(ptr.as_ptr().cast(), size);
            let dst: &mut [u8] = slice::from_raw_parts_mut(virt.as_ptr().cast(), size);
            dst.copy_from_slice(src);
        }

        let buffer = unsafe {
            WritableBuffer::new_virt(
                ptr,
                virt,
                layout.size(),
                layout.align(),
                Some(TargetBufferType::ExecutableBuffer),
            )
        };
        log::trace!("Converted {}", buffer);

        Ok(buffer)
    }

    fn demote_from_read_only(
        &self,
        buffer: ReadOnlyBuffer,
    ) -> Result<WritableBuffer, AssemblerError> {
        let (ptr, layout) = unsafe { buffer.destroy() };

        // Allocate scratchpad
        let virt: NonNull<c_void> = unsafe {
            match NonNull::new(alloc::alloc::alloc(layout)) {
                Some(virt) => virt.cast(),
                None => return Err(AssemblerError::OutOfMemory),
            }
        };

        // Copy data
        unsafe {
            let size = layout.size();
            let src: &[u8] = slice::from_raw_parts(ptr.as_ptr().cast(), size);
            let dst: &mut [u8] = slice::from_raw_parts_mut(virt.as_ptr().cast(), size);
            dst.copy_from_slice(src);
        }

        let buffer = unsafe {
            WritableBuffer::new_virt(
                ptr,
                virt,
                layout.size(),
                layout.align(),
                Some(TargetBufferType::ReadOnlyBuffer),
            )
        };
        log::trace!("Converted {}", buffer);

        Ok(buffer)
    }
}
