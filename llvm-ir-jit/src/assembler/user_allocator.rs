//! Specialized Allocator JIT Compilers in Userspace.

use buddy_system_allocator::Heap;
use libc;

use core::alloc::Layout;
use core::ffi::c_void;
use core::fmt::Display;
use core::ptr;
use core::ptr::NonNull;

use crate::assembler::allocator::Allocator;
use crate::assembler::allocator::ExecutableBuffer;
use crate::assembler::allocator::ReadOnlyBuffer;
use crate::assembler::allocator::TargetBufferType;
use crate::assembler::allocator::WritableBuffer;
use crate::assembler::assembler::AssemblerError;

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
#[derive(Debug)]
pub struct UserspaceAllocator<
    const EXECUTABLE_BUFFER_PAGES: usize,
    const READONLY_BUFFER_PAGES: usize,
    const READWRITE_BUFFER_PAGES: usize,
    const ORDER: usize,
> {
    executable_buffer_allocator: Heap<ORDER>,
    read_only_buffer_allocator: Heap<ORDER>,
    read_write_buffer_allocator: Heap<ORDER>,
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
            executable_buffer_allocator: Heap::new(),
            read_only_buffer_allocator: Heap::new(),
            read_write_buffer_allocator: Heap::new(),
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
                let error = AssemblerError::OutOfMemory;
                log::error!("Unable to initialize allocator: {}", error);
                return Err(error);
            }
            allocator.raw_mem = mem;
            allocator.raw_size = total_size;
            log::trace!(
                "Allocated {} bytes in total for UserspaceAllocator: {:p}",
                total_size,
                mem
            );

            // Assign memory to heaps
            let mut offset = 0;
            allocator
                .executable_buffer_allocator
                .init(mem as usize + offset, total_executable_buffer_size);
            offset += total_executable_buffer_size;

            allocator
                .read_only_buffer_allocator
                .init(mem as usize + offset, total_read_only_buffer_size);
            offset += total_read_only_buffer_size;

            allocator
                .read_write_buffer_allocator
                .init(mem as usize + offset, total_read_write_buffer_size);
        }

        Ok(allocator)
    }

    fn update_protection(ptr: NonNull<c_void>, size: usize, protection: Protection) {
        let start_addr = ptr.as_ptr();
        let end_addr = unsafe { ptr.byte_add(size) };
        let prot = protection as i32;

        let ret = unsafe { libc::mprotect(start_addr.cast(), size, prot) };
        if ret != 0 {
            panic!(
                "Unable to update protection of range [{:p}:{:p}] to {}",
                start_addr, end_addr, protection
            );
        }

        log::trace!(
            "Updated protection of [{:p}:{:p}] to {}",
            start_addr,
            end_addr,
            protection
        );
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
                panic!("Unable to drop UserspaceAllocator")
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
    fn allocate_executable_buffer(
        &mut self,
        layout: Layout,
    ) -> Result<WritableBuffer, AssemblerError> {
        match self.executable_buffer_allocator.alloc(layout) {
            Ok(ptr) => {
                Self::update_protection(ptr.cast(), layout.size(), Protection::ReadWrite);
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

    fn deallocate_executable_buffer(&mut self, buffer: ExecutableBuffer) {
        log::trace!("Freeing {}", buffer);
        self.executable_buffer_allocator.dealloc(
            buffer.get_start().cast(),
            Layout::from_size_align(buffer.get_size(), buffer.get_alignment()).unwrap(),
        )
    }

    fn allocate_read_only_buffer(
        &mut self,
        layout: Layout,
    ) -> Result<WritableBuffer, AssemblerError> {
        match self.read_only_buffer_allocator.alloc(layout) {
            Ok(ptr) => {
                Self::update_protection(ptr.cast(), layout.size(), Protection::ReadWrite);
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

    fn deallocate_read_only_buffer(&mut self, buffer: ExecutableBuffer) {
        log::trace!("Freeing {}", buffer);
        self.read_only_buffer_allocator.dealloc(
            buffer.get_start().cast(),
            Layout::from_size_align(buffer.get_size(), buffer.get_alignment()).unwrap(),
        )
    }

    fn allocate_read_write_buffer(
        &mut self,
        layout: Layout,
    ) -> Result<WritableBuffer, AssemblerError> {
        match self.read_write_buffer_allocator.alloc(layout) {
            Ok(ptr) => {
                Self::update_protection(ptr.cast(), layout.size(), Protection::ReadWrite);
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

    fn deallocate_read_write_buffer(&mut self, buffer: ExecutableBuffer) {
        log::trace!("Freeing {}", buffer);
        self.read_write_buffer_allocator.dealloc(
            buffer.get_start().cast(),
            Layout::from_size_align(buffer.get_size(), buffer.get_alignment()).unwrap(),
        )
    }

    fn make_executable(&mut self, buffer: WritableBuffer) -> ExecutableBuffer {
        if !matches!(
            buffer.get_target_buffer_type(),
            Some(TargetBufferType::ExecutableBuffer)
        ) {
            panic!("Unable to convert {} to executable buffer", buffer);
        }

        log::trace!("Converting {}", buffer);
        let buffer = unsafe {
            ExecutableBuffer::new(
                buffer.get_start(),
                buffer.get_size(),
                buffer.get_alignment(),
            )
        };

        Self::update_protection(
            buffer.get_start(),
            buffer.get_size(),
            Protection::Executable,
        );

        return buffer;
    }

    fn make_read_only(&mut self, buffer: WritableBuffer) -> ReadOnlyBuffer {
        if !matches!(
            buffer.get_target_buffer_type(),
            Some(TargetBufferType::ReadOnlyBuffer)
        ) {
            panic!("Unable to convert {} to read-only buffer", buffer);
        }

        log::trace!("Converting {}", buffer);
        let buffer = unsafe {
            ReadOnlyBuffer::new(
                buffer.get_start(),
                buffer.get_size(),
                buffer.get_alignment(),
            )
        };

        Self::update_protection(buffer.get_start(), buffer.get_size(), Protection::ReadOnly);

        return buffer;
    }
}

/// [`UserspaceAllocator`] with sane default configuration options.
pub type DefaultUserspaceAllocator = UserspaceAllocator<1024, 16, 1014, 32>;
