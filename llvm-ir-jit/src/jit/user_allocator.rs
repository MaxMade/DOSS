//! Specialized Allocator JIT Compilers in Userspace.

use libc;

use core::alloc::Layout;
use core::ffi::c_void;
use core::ffi::CStr;
use core::fmt::Display;
use core::ptr;
use core::ptr::NonNull;

use crate::jit::allocator::Allocator;
use crate::jit::allocator::ExecutableBuffer;
use crate::jit::allocator::ReadOnlyBuffer;
use crate::jit::allocator::TargetBufferType;
use crate::jit::allocator::WritableBuffer;
use crate::jit::assembler::AssemblerError;
use crate::utils::buddy_allocator::BuddyAllocator;
use crate::utils::ticketlock::TicketLock;

#[derive(Debug, Clone, Copy)]
enum Protection {
    Executable = (libc::PROT_READ | libc::PROT_EXEC) as isize,
    ReadOnly = libc::PROT_READ as isize,
    ReadWrite = (libc::PROT_READ | libc::PROT_WRITE) as isize,
}

impl Display for Protection {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Protection::Executable => write!(f, "[r-x]"),
            Protection::ReadOnly => write!(f, "[r--]"),
            Protection::ReadWrite => write!(f, "[rw-]"),
        }
    }
}

/// Specialized Allocator JIT Compilers in Userspace.
pub struct UserspaceAllocator<
    const EXECUTABLE_BUFFER_PAGES: usize,
    const READONLY_BUFFER_PAGES: usize,
    const READWRITE_BUFFER_PAGES: usize,
    const ORDER: usize,
> {
    executable_buffer_allocator: TicketLock<BuddyAllocator<5, 16>>, /* Min. Size: 32 Bytes (2^5 Bytes), Max. Size: 65536 Bytes (2^16 Bytes) */
    read_only_buffer_allocator: TicketLock<BuddyAllocator<3, 16>>, /* Min. Size: 8 Bytes (2^3 Bytes), Max. Size: 65536 Bytes (2^16 Bytes) */
    read_write_buffer_allocator: TicketLock<BuddyAllocator<3, 16>>, /* Min. Size: 8 Bytes (2^3 Bytes), Max. Size: 65536 Bytes (2^16 Bytes) */
    page_size: usize,
    raw_mem: *mut c_void,
    raw_size: usize,
}

impl<
        const EXECUTABLE_BUFFER_PAGES: usize,
        const READONLY_BUFFER_PAGES: usize,
        const READWRITE_BUFFER_PAGES: usize,
        const ORDER: usize,
    >
    UserspaceAllocator<
        EXECUTABLE_BUFFER_PAGES,
        READONLY_BUFFER_PAGES,
        READWRITE_BUFFER_PAGES,
        ORDER,
    >
{
    /// Create a new [`UserspaceAllocator`].
    pub fn new() -> Result<Self, AssemblerError> {
        // Create an empty allocator
        let mut allocator = Self {
            executable_buffer_allocator: TicketLock::new(BuddyAllocator::new()),
            read_only_buffer_allocator: TicketLock::new(BuddyAllocator::new()),
            read_write_buffer_allocator: TicketLock::new(BuddyAllocator::new()),
            page_size: 0,
            raw_mem: ptr::null_mut(),
            raw_size: 0,
        };

        // Allocate the required memory and initialize allocator
        unsafe {
            // Calculate required allocation size
            let page_size = usize::try_from(libc::sysconf(libc::_SC_PAGESIZE)).unwrap();
            let total_executable_buffer_size = page_size * EXECUTABLE_BUFFER_PAGES;
            let total_read_only_buffer_size = page_size * READONLY_BUFFER_PAGES;
            let total_read_write_buffer_size = page_size * READWRITE_BUFFER_PAGES;
            let total_size = total_executable_buffer_size
                + total_read_only_buffer_size
                + total_read_write_buffer_size;

            // Allocate memory
            log::trace!(
                "Allocating {} * {} = {} bytes for executable buffers in UserspaceAllocator",
                page_size,
                EXECUTABLE_BUFFER_PAGES,
                total_executable_buffer_size
            );
            log::trace!(
                "Allocating {} * {} = {} bytes for read-only buffers in UserspaceAllocator",
                page_size,
                READONLY_BUFFER_PAGES,
                total_read_only_buffer_size
            );
            log::trace!(
                "Allocating {} * {} = {} bytes for read-/writable buffers in UserspaceAllocator",
                page_size,
                READWRITE_BUFFER_PAGES,
                total_read_write_buffer_size
            );
            let mem = libc::mmap(
                ptr::null_mut(),
                total_size,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_ANONYMOUS | libc::MAP_PRIVATE,
                -1,
                0,
            );
            if mem == libc::MAP_FAILED {
                log::error!("Unable to initialize allocator: {}", Self::errno());
                let error = AssemblerError::OutOfMemory;
                return Err(error);
            }
            allocator.raw_mem = mem;
            allocator.raw_size = total_size;
            allocator.page_size = page_size;
            log::trace!(
                "Allocated {} bytes in total for UserspaceAllocator: {:p}",
                total_size,
                mem
            );

            // Assign memory to heaps
            let mut ptr: NonNull<c_void> = NonNull::new(mem).unwrap().cast();
            allocator
                .executable_buffer_allocator
                .lock()
                .initialize(ptr, total_executable_buffer_size);
            ptr = ptr.byte_add(total_executable_buffer_size);

            allocator
                .read_only_buffer_allocator
                .lock()
                .initialize(ptr, total_read_only_buffer_size);
            ptr = ptr.byte_add(total_read_only_buffer_size);

            allocator
                .read_write_buffer_allocator
                .lock()
                .initialize(ptr, total_read_write_buffer_size);
        }

        Ok(allocator)
    }

    fn update_protection(&self, ptr: NonNull<c_void>, size: usize, protection: Protection) {
        let start_addr = ptr;
        let end_addr = unsafe { ptr.byte_add(size) };

        let page_offset = ptr.as_ptr() as usize % self.page_size;
        let ptr = unsafe { ptr.byte_sub(page_offset) };
        let size = size + page_offset;
        let prot = protection as i32;

        let ret = unsafe { libc::mprotect(ptr.as_ptr(), size, prot) };
        if ret != 0 {
            let start_addr = ptr;
            let end_addr = unsafe { ptr.byte_add(size) };

            panic!(
                "Unable to update protection of range {:p}:{:p}] to {} ({})",
                start_addr,
                end_addr,
                protection,
                Self::errno()
            );
        }

        log::trace!(
            "Updated protection of [{:p}:{:p}] to {}",
            start_addr,
            end_addr,
            protection
        );
    }

    fn errno() -> &'static str {
        unsafe {
            let errno = libc::__errno_location().read();
            let msg = libc::strerror(errno);
            CStr::from_ptr(msg).to_str().unwrap()
        }
    }
}

impl<
        const EXECUTABLE_BUFFER_PAGES: usize,
        const READONLY_BUFFER_PAGES: usize,
        const READWRITE_BUFFER_PAGES: usize,
        const ORDER: usize,
    > Drop
    for UserspaceAllocator<
        EXECUTABLE_BUFFER_PAGES,
        READONLY_BUFFER_PAGES,
        READWRITE_BUFFER_PAGES,
        ORDER,
    >
{
    fn drop(&mut self) {
        unsafe {
            let ret = libc::munmap(self.raw_mem, self.raw_size);
            if ret == -1 {
                panic!("Unable to drop UserspaceAllocator ({})", Self::errno())
            }
        }
    }
}

impl<
        const EXECUTABLE_BUFFER_PAGES: usize,
        const READONLY_BUFFER_PAGES: usize,
        const READWRITE_BUFFER_PAGES: usize,
        const ORDER: usize,
    > Allocator
    for UserspaceAllocator<
        EXECUTABLE_BUFFER_PAGES,
        READONLY_BUFFER_PAGES,
        READWRITE_BUFFER_PAGES,
        ORDER,
    >
{
    fn allocate_executable_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError> {
        match self.executable_buffer_allocator.lock().allocate(layout) {
            Ok(ptr) => {
                self.update_protection(ptr.cast(), layout.size(), Protection::ReadWrite);
                let buffer = unsafe {
                    WritableBuffer::new(
                        ptr.cast(),
                        layout.size(),
                        layout.align(),
                        Some(TargetBufferType::ExecutableBuffer),
                    )
                };
                log::trace!("Allocated {}", buffer);
                Ok(buffer)
            }
            Err(_) => {
                let error = AssemblerError::OutOfMemory;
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
            .deallocate(ptr.cast(), layout)
    }

    fn allocate_read_only_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError> {
        match self.read_only_buffer_allocator.lock().allocate(layout) {
            Ok(ptr) => {
                self.update_protection(ptr.cast(), layout.size(), Protection::ReadWrite);
                let buffer = unsafe {
                    WritableBuffer::new(
                        ptr.cast(),
                        layout.size(),
                        layout.align(),
                        Some(TargetBufferType::ReadOnlyBuffer),
                    )
                };
                log::trace!("Allocated {}", buffer);
                Ok(buffer)
            }
            Err(_) => {
                let error = AssemblerError::OutOfMemory;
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
            .deallocate(ptr.cast(), layout)
    }

    fn allocate_read_write_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError> {
        match self.read_write_buffer_allocator.lock().allocate(layout) {
            Ok(ptr) => {
                self.update_protection(ptr.cast(), layout.size(), Protection::ReadWrite);
                let buffer =
                    unsafe { WritableBuffer::new(ptr.cast(), layout.size(), layout.align(), None) };
                log::trace!("Allocated {}", buffer);
                Ok(buffer)
            }
            Err(_) => {
                let error = AssemblerError::OutOfMemory;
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
            .deallocate(ptr.cast(), layout)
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

        self.update_protection(
            buffer.get_start(),
            buffer.get_size(),
            Protection::Executable,
        );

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
        let (ptr, layout) = unsafe { buffer.destroy() };
        let buffer = unsafe { ReadOnlyBuffer::new(ptr, layout.size(), layout.align()) };

        self.update_protection(buffer.get_start(), buffer.get_size(), Protection::ReadOnly);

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
        self.update_protection(buffer.get_start(), buffer.get_size(), Protection::ReadWrite);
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
        self.update_protection(buffer.get_start(), buffer.get_size(), Protection::ReadWrite);
        log::trace!("Converted {}", buffer);

        buffer
    }
}

/// [`UserspaceAllocator`] with sane default configuration options.
pub type DefaultUserspaceAllocator = UserspaceAllocator<1024, 16, 1024, 32>;
