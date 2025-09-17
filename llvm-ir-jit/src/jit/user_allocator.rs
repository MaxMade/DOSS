//! Specialized Allocator JIT Compilers in Userspace.

use libc;

use core::alloc::Layout;
use core::ffi::c_int;
use core::ffi::c_void;
use core::ffi::CStr;
use core::fmt::Display;
use core::ptr;
use core::ptr::NonNull;

use crate::assembler::assembler::AssemblerError;
use crate::jit::allocator::Allocator;
use crate::jit::allocator::ExecutableBuffer;
use crate::jit::allocator::ReadOnlyBuffer;
use crate::jit::allocator::TargetBufferType;
use crate::jit::allocator::WritableBuffer;
use crate::utils::addr::Address;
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

    fd_executable_mem: c_int,
    fd_read_only_mem: c_int,
    fd_read_write_mem: c_int,

    raw_executable_mem: Address<c_void>,
    raw_read_only_mem: Address<c_void>,
    raw_read_write_mem: Address<c_void>,

    raw_virt_executable_mem: Address<c_void>,
    raw_virt_read_only_mem: Address<c_void>,
    raw_virt_read_write_mem: Address<c_void>,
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
        // Create underlying allocators
        let mut executable_buffer_allocator = BuddyAllocator::new();
        let mut read_only_buffer_allocator = BuddyAllocator::new();
        let mut read_write_buffer_allocator = BuddyAllocator::new();

        // Determine page size
        let page_size = unsafe {
            match libc::sysconf(libc::_SC_PAGESIZE) {
                -1 => {
                    panic!("Unable to determine page size of system: {}", Self::errno());
                }
                page_size => usize::try_from(page_size).unwrap(),
            }
        };

        // Allocate the required memory and initialize allocator
        let executable_buffer_size = EXECUTABLE_BUFFER_PAGES * page_size;
        let (fd_executable_mem, raw_executable_mem, raw_virt_executable_mem) =
            Self::allocate_buffer(executable_buffer_size, Protection::Executable);

        let read_only_buffer_size = READONLY_BUFFER_PAGES * page_size;
        let (fd_read_only_mem, raw_read_only_mem, raw_virt_read_only_mem) =
            Self::allocate_buffer(read_only_buffer_size, Protection::ReadOnly);

        let read_write_buffer_size = READWRITE_BUFFER_PAGES * page_size;
        let (fd_read_write_mem, raw_read_write_mem, raw_virt_read_write_mem) =
            Self::allocate_buffer(read_write_buffer_size, Protection::ReadWrite);

        // Initialize underlying allocators
        unsafe {
            executable_buffer_allocator.initialize(
                NonNull::new(raw_virt_executable_mem).unwrap(),
                executable_buffer_size,
            );
            read_only_buffer_allocator.initialize(
                NonNull::new(raw_virt_read_only_mem).unwrap(),
                read_only_buffer_size,
            );
            read_write_buffer_allocator.initialize(
                NonNull::new(raw_virt_read_write_mem).unwrap(),
                read_write_buffer_size,
            );
        };

        // Create wrapper
        let allocator = Self {
            executable_buffer_allocator: TicketLock::new(executable_buffer_allocator),
            read_only_buffer_allocator: TicketLock::new(read_only_buffer_allocator),
            read_write_buffer_allocator: TicketLock::new(read_write_buffer_allocator),
            page_size,

            raw_executable_mem: Address::from(raw_executable_mem),
            raw_read_only_mem: Address::from(raw_read_only_mem),
            raw_read_write_mem: Address::from(raw_read_write_mem),

            raw_virt_executable_mem: Address::from(raw_virt_executable_mem),
            raw_virt_read_only_mem: Address::from(raw_virt_read_only_mem),
            raw_virt_read_write_mem: Address::from(raw_virt_read_write_mem),

            fd_executable_mem,
            fd_read_only_mem,
            fd_read_write_mem,
        };

        Ok(allocator)
    }

    fn allocate_buffer(size: usize, protection: Protection) -> (c_int, *mut c_void, *mut c_void) {
        let fd_mem = unsafe {
            match libc::memfd_create(c"doss".as_ptr(), libc::MFD_CLOEXEC) {
                -1 => {
                    panic!(
                        "Unable to create anonymous file descriptor: {}",
                        Self::errno()
                    );
                }
                fd => fd,
            }
        };

        unsafe {
            if libc::ftruncate(fd_mem, size.try_into().unwrap()) == -1 {
                panic!(
                    "Unable to fill anonymous file with zeros: {}",
                    Self::errno()
                );
            }
        };

        let raw_mem = unsafe {
            match libc::mmap(
                ptr::null_mut(),
                size,
                protection as c_int,
                libc::MAP_SHARED,
                fd_mem,
                0,
            ) {
                libc::MAP_FAILED => {
                    panic!(
                        "Unable to create anonymous file descriptor: {}",
                        Self::errno()
                    );
                }
                fd => fd,
            }
        };

        let raw_virt_mem = unsafe {
            match libc::mmap(
                ptr::null_mut(),
                size,
                Protection::ReadWrite as c_int,
                libc::MAP_SHARED,
                fd_mem,
                0,
            ) {
                libc::MAP_FAILED => {
                    panic!(
                        "Unable to create anonymous file descriptor: {}",
                        Self::errno()
                    );
                }
                fd => fd,
            }
        };

        (fd_mem, raw_mem, raw_virt_mem)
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
        let executable_buffer_size = EXECUTABLE_BUFFER_PAGES * self.page_size;
        let read_only_buffer_size = READONLY_BUFFER_PAGES * self.page_size;
        let read_write_buffer_size = READWRITE_BUFFER_PAGES * self.page_size;
        unsafe {
            libc::munmap(self.raw_executable_mem.into(), executable_buffer_size);
            libc::munmap(self.raw_virt_executable_mem.into(), executable_buffer_size);
            libc::close(self.fd_executable_mem.into());

            libc::munmap(self.raw_read_only_mem.into(), read_only_buffer_size);
            libc::munmap(self.raw_virt_read_only_mem.into(), read_only_buffer_size);
            libc::close(self.fd_read_only_mem.into());

            libc::munmap(self.raw_read_write_mem.into(), read_write_buffer_size);
            libc::munmap(self.raw_virt_read_write_mem.into(), read_write_buffer_size);
            libc::close(self.fd_read_write_mem);
        };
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
            Ok(virt_ptr) => {
                let ptr = unsafe {
                    let offset = self
                        .raw_executable_mem
                        .byte_offset_from(self.raw_virt_executable_mem);
                    virt_ptr.byte_offset(offset)
                };

                let buffer = unsafe {
                    WritableBuffer::new_virt(
                        ptr.cast(),
                        virt_ptr.cast(),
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

        let virt_ptr = unsafe {
            let offset = self
                .raw_virt_executable_mem
                .byte_offset_from(self.raw_executable_mem);
            ptr.byte_offset(offset)
        };

        self.executable_buffer_allocator
            .lock()
            .deallocate(virt_ptr.cast(), layout)
    }

    fn allocate_read_only_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError> {
        match self.read_only_buffer_allocator.lock().allocate(layout) {
            Ok(virt_ptr) => {
                let ptr = unsafe {
                    let offset = self
                        .raw_read_only_mem
                        .byte_offset_from(self.raw_virt_read_only_mem);
                    virt_ptr.byte_offset(offset)
                };

                let buffer = unsafe {
                    WritableBuffer::new_virt(
                        ptr.cast(),
                        virt_ptr.cast(),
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

        let virt_ptr = unsafe {
            let offset = self
                .raw_virt_read_only_mem
                .byte_offset_from(self.raw_read_only_mem);
            ptr.byte_offset(offset)
        };

        self.read_only_buffer_allocator
            .lock()
            .deallocate(virt_ptr.cast(), layout)
    }

    fn allocate_read_write_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError> {
        match self.read_write_buffer_allocator.lock().allocate(layout) {
            Ok(virt_ptr) => {
                let ptr = unsafe {
                    let offset = self
                        .raw_read_write_mem
                        .byte_offset_from(self.raw_virt_read_write_mem);
                    virt_ptr.byte_offset(offset)
                };

                let buffer = unsafe {
                    WritableBuffer::new_virt(
                        ptr.cast(),
                        virt_ptr.cast(),
                        layout.size(),
                        layout.align(),
                        None,
                    )
                };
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

        match buffer.get_target_buffer_type() {
            Some(TargetBufferType::ReadOnlyBuffer) => {
                let buffer = self.promote_read_only(buffer);
                self.deallocate_read_only_buffer(buffer);
            }
            Some(TargetBufferType::ExecutableBuffer) => {
                let buffer = self.promote_executable(buffer);
                self.deallocate_executable_buffer(buffer);
            }
            None => {
                let (ptr, layout) = unsafe { buffer.destroy() };

                let virt_ptr = unsafe {
                    let offset = self
                        .raw_virt_read_write_mem
                        .byte_offset_from(self.raw_read_write_mem);
                    ptr.byte_offset(offset)
                };

                self.read_write_buffer_allocator
                    .lock()
                    .deallocate(virt_ptr.cast(), layout)
            }
        };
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
            Some(TargetBufferType::ReadOnlyBuffer)
        ) {
            panic!("Unable to convert {} to read-only buffer", buffer);
        }

        log::trace!("Converting {}", buffer);
        let (ptr, layout) = unsafe { buffer.destroy() };
        let buffer = unsafe { ReadOnlyBuffer::new(ptr, layout.size(), layout.align()) };

        return buffer;
    }

    fn demote_from_executable(
        &self,
        buffer: ExecutableBuffer,
    ) -> Result<WritableBuffer, AssemblerError> {
        let (ptr, layout) = unsafe { buffer.destroy() };

        let virt_ptr = unsafe {
            let offset = self
                .raw_virt_executable_mem
                .byte_offset_from(self.raw_executable_mem);
            ptr.byte_offset(offset)
        };

        let buffer = unsafe {
            WritableBuffer::new_virt(
                ptr,
                virt_ptr,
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

        let virt_ptr = unsafe {
            let offset = self
                .raw_virt_read_only_mem
                .byte_offset_from(self.raw_read_only_mem);
            ptr.byte_offset(offset)
        };

        let buffer = unsafe {
            WritableBuffer::new_virt(
                ptr,
                virt_ptr,
                layout.size(),
                layout.align(),
                Some(TargetBufferType::ReadOnlyBuffer),
            )
        };
        log::trace!("Converted {}", buffer);

        Ok(buffer)
    }
}

/// [`UserspaceAllocator`] with sane default configuration options.
pub type DefaultUserspaceAllocator = UserspaceAllocator<1024, 16, 1024, 32>;
