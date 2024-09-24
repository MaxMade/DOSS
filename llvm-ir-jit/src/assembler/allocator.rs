//! Specialized Allocator Trait for JIT Compilers (based on [`Allocator`](core::alloc::Allocator)).

use core::alloc::Layout;
use core::ffi::c_void;
use core::fmt::Display;
use core::hash::Hash;
use core::ptr::NonNull;

use crate::assembler::assembler::AssemblerError;

/// Executable (and read-only) buffer which can be used to execute instructions.
#[derive(Debug)]
pub struct ExecutableBuffer {
    start: NonNull<c_void>,
    size: usize,
    alignment: usize,
}

impl ExecutableBuffer {
    /// Create a new [`ExecutableBuffer`].
    ///
    /// # Unsafe
    ///
    /// This function is marked as `unsafe` due to being part of the buffer management und, thus,
    /// dealing with raw pointers. Only [`make_executable`](Allocator::make_executable) should
    /// invoke this function if no other object reference the underlying memory.
    pub unsafe fn new(start: NonNull<c_void>, size: usize, alignment: usize) -> Self {
        Self {
            start,
            size,
            alignment,
        }
    }

    /// Get start (logical) address of [`ExecutableBuffer`].
    pub fn get_start(&self) -> NonNull<c_void> {
        self.start
    }

    /// Get size (in bytes) of [`ExecutableBuffer`].
    pub fn get_size(&self) -> usize {
        self.size
    }

    /// Get minimum requested alignment of [`ExecutableBuffer`].
    pub fn get_alignment(&self) -> usize {
        self.alignment
    }
}

impl Display for ExecutableBuffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let start = self.get_start();
        let size = self.get_size();
        let end = unsafe { start.byte_add(size) };
        write!(f, "[{:p}:{:p}][r-x]", start, end)
    }
}

impl Eq for ExecutableBuffer {}

impl PartialEq for ExecutableBuffer {
    fn eq(&self, other: &Self) -> bool {
        if self.get_start() == other.get_start() {
            assert!(self.get_size() == other.get_size());
            return false;
        }

        return false;
    }
}

impl Ord for ExecutableBuffer {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        let result = self.get_start().cmp(&other.get_start());
        if result == core::cmp::Ordering::Equal {
            assert!(self.get_size() == other.get_size());
        }
        return result;
    }
}

impl PartialOrd for ExecutableBuffer {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        let result = self.get_start().partial_cmp(&other.get_start());
        if let Some(core::cmp::Ordering::Equal) = result {
            assert!(self.get_size() == other.get_size());
        }
        return result;
    }
}

impl Hash for ExecutableBuffer {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.get_start().hash(state)
    }
}

/// Read-only buffer which can be used to execute instructions.
#[derive(Debug)]
pub struct ReadOnlyBuffer {
    start: NonNull<c_void>,
    size: usize,
    alignment: usize,
}

impl ReadOnlyBuffer {
    /// Create a new [`ReadOnlyBuffer`].
    ///
    /// # Unsafe
    ///
    /// This function is marked as `unsafe` due to being part of the buffer management und, thus,
    /// dealing with raw pointers. Only [`make_read_only`](Allocator::make_read_only) should
    /// invoke this function if no other object reference the underlying memory.
    pub unsafe fn new(start: NonNull<c_void>, size: usize, alignment: usize) -> Self {
        Self {
            start,
            size,
            alignment,
        }
    }

    /// Get start (logical) address of [`ReadOnlyBuffer`].
    pub fn get_start(&self) -> NonNull<c_void> {
        self.start
    }

    /// Get size (in bytes) of [`ReadOnlyBuffer`].
    pub fn get_size(&self) -> usize {
        self.size
    }

    /// Get minimum requested alignment of [`ReadOnlyBuffer`].
    pub fn get_alignment(&self) -> usize {
        self.alignment
    }
}

impl Display for ReadOnlyBuffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let start = self.get_start();
        let size = self.get_size();
        let end = unsafe { start.byte_add(size) };
        write!(f, "[{:p}:{:p}][r--]", start, end)
    }
}

impl Eq for ReadOnlyBuffer {}

impl PartialEq for ReadOnlyBuffer {
    fn eq(&self, other: &Self) -> bool {
        if self.get_start() == other.get_start() {
            assert!(self.get_size() == other.get_size());
            return false;
        }

        return false;
    }
}

impl Ord for ReadOnlyBuffer {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        let result = self.get_start().cmp(&other.get_start());
        if result == core::cmp::Ordering::Equal {
            assert!(self.get_size() == other.get_size());
        }
        return result;
    }
}

impl PartialOrd for ReadOnlyBuffer {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        let result = self.get_start().partial_cmp(&other.get_start());
        if let Some(core::cmp::Ordering::Equal) = result {
            assert!(self.get_size() == other.get_size());
        }
        return result;
    }
}

impl Hash for ReadOnlyBuffer {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.get_start().hash(state)
    }
}

/// Target buffer type.
#[derive(Debug, Copy, Clone)]
pub enum TargetBufferType {
    /// Target buffer type corrosponds to [`ExecutableBuffer`].
    ExecutableBuffer,
    /// Target buffer type corrosponds to [`ReadOnlyBuffer`].
    ReadOnlyBuffer,
}

impl Display for TargetBufferType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            TargetBufferType::ExecutableBuffer => write!(f, "[r-x]"),
            TargetBufferType::ReadOnlyBuffer => write!(f, "[r--]"),
        }
    }
}

/// Writable (and readable/non-executable) version of [`WritableBuffer`] which can be used to emit instructions.
#[derive(Debug)]
pub struct WritableBuffer {
    start: NonNull<c_void>,
    size: usize,
    alignment: usize,
    target_buffer_type: Option<TargetBufferType>,
    position: usize,
}

impl WritableBuffer {
    /// Create a new [`WritableBuffer`].
    ///
    /// # Unsafe
    ///
    /// This function is marked as `unsafe` due to being part of the buffer management und, thus,
    /// dealing with raw pointers. Only
    /// [`allocate_executable_buffer`](Allocator::allocate_executable_buffer),
    /// [`allocate_read_only_buffer`](Allocator::allocate_read_only_buffer) or
    /// [`allocate_read_write_buffer`](Allocator::allocate_read_write_buffer) should invoke this
    /// function if no other object reference the underlying memory.
    pub unsafe fn new(
        start: NonNull<c_void>,
        size: usize,
        alignment: usize,
        target_buffer_type: Option<TargetBufferType>,
    ) -> Self {
        Self {
            start,
            size,
            alignment,
            target_buffer_type,
            position: 0,
        }
    }

    /// Get start (logical) address of [`WritableBuffer`].
    pub fn get_start(&self) -> NonNull<c_void> {
        self.start
    }

    /// Get size (in bytes) of [`WritableBuffer`].
    pub fn get_size(&self) -> usize {
        self.size
    }

    /// Get minimum requested alignment of [`WritableBuffer`].
    pub fn get_alignment(&self) -> usize {
        self.alignment
    }

    /// Get target buffer type (if any).
    pub fn get_target_buffer_type(&self) -> Option<TargetBufferType> {
        self.target_buffer_type.clone()
    }

    /// Get current (write) cursor position.
    pub fn get_cursor_position(&self) -> usize {
        self.position
    }

    /// Get current (write) cursor position as `NonNull<c_void>`.
    pub fn get_cursor_position_as_address(&self) -> NonNull<c_void> {
        unsafe { self.start.byte_add(self.position) }
    }

    /// Set current (write) cursor position.
    ///
    /// # Panics
    /// If `cursor` is outside of the addressible area of the [`WritableBuffer`] (`cursor >=
    /// self.get_size()`), this function will `panic`.
    pub fn set_cursor_position(&mut self, cursor: usize) {
        // Check bounds
        if cursor >= self.size {
            panic!(
                "Value of cursor exceeds bounds of buffer (expected: [0, {}), got: {})",
                self.size, cursor
            );
        }

        // Update cursor
        self.position = cursor;
    }
    /// Write bytes (typical machine code) to [`WritableBuffer`] at current cursor position.
    ///
    /// # Panics
    /// If `bytes` overflows the [`WritableBuffer`] starting at at current cursor position
    /// (`self.get_cursor_position() + bytes.len() >= self.get_size()`), this function will
    /// `panic`.
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        // Check bounds
        let num = bytes.len();
        if self.position + num > self.size {
            panic!(
                "Value of cursor will exceeds bounds of buffer (expected: [0, {}), got: {} + {})",
                self.size, self.position, num
            );
        }

        // Copy data
        let buffer: &mut [u8] =
            unsafe { core::slice::from_raw_parts_mut(self.start.as_ptr().cast(), self.size) };
        buffer[self.position..self.position + num].copy_from_slice(bytes);

        // Check bounds
        self.position += num;
    }

    /// Fill [`WritableBuffer`] with `pattern`.
    ///
    /// # Panics
    /// If `self.get_size()` is not an integer multiple of `pattern.len()`, this function will
    /// `panic`.
    pub fn fill(&mut self, pattern: &[u8]) {
        let num = self.get_size() / pattern.len();
        let rem = self.get_size() % pattern.len();

        if rem != 0 {
            panic!(
                "Length of buffer must be multiple of pattern length ({}/{}))",
                self.size,
                pattern.len()
            );
        }

        let buffer: &mut [u8] =
            unsafe { core::slice::from_raw_parts_mut(self.start.as_ptr().cast(), self.size) };
        for i in 0..num {
            let start = i * pattern.len();
            let end = start + pattern.len();
            buffer[start..end].copy_from_slice(pattern);
        }
    }
}

impl Display for WritableBuffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let start = self.get_start();
        let size = self.get_size();
        let end = unsafe { start.byte_add(size) };
        match self.target_buffer_type {
            Some(target_buffer_type) => write!(
                f,
                "[{:p}:{:p}][rw-] (target: {})",
                start, end, target_buffer_type
            ),
            None => write!(f, "[{:p}:{:p}][rw-]", start, end),
        }
    }
}

impl Eq for WritableBuffer {}

impl PartialEq for WritableBuffer {
    fn eq(&self, other: &Self) -> bool {
        if self.get_start() == other.get_start() {
            assert!(self.get_size() == other.get_size());
            return false;
        }

        return false;
    }
}

impl Ord for WritableBuffer {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        let result = self.get_start().cmp(&other.get_start());
        if result == core::cmp::Ordering::Equal {
            assert!(self.get_size() == other.get_size());
        }
        return result;
    }
}

impl PartialOrd for WritableBuffer {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        let result = self.get_start().partial_cmp(&other.get_start());
        if let Some(core::cmp::Ordering::Equal) = result {
            assert!(self.get_size() == other.get_size());
        }
        return result;
    }
}

impl Hash for WritableBuffer {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.get_start().hash(state)
    }
}

/// Specialized Allocator Trait for JIT Compilers.
pub trait Allocator {
    /// Allocate a new [`WritableBuffer`] which can be promoted to a [`ExecutableBuffer`] using
    /// [`make_executable`](Allocator::make_executable).
    ///
    /// If the underlying allocations suceeds `Some(buffer)` is returned, otherwise `None` is
    /// returned.
    fn allocate_executable_buffer(
        &mut self,
        layout: Layout,
    ) -> Result<WritableBuffer, AssemblerError>;

    /// Free the underlying memory of a [`ExecutableBuffer`].
    fn deallocate_executable_buffer(&mut self, buffer: ExecutableBuffer);

    /// Allocate a new [`WritableBuffer`] which can be promoted to a [`ReadOnlyBuffer`] using
    /// [`make_read_only`](Allocator::make_read_only).
    ///
    /// If the underlying allocations suceeds `Some(buffer)` is returned, otherwise `None` is
    /// returned.
    fn allocate_read_only_buffer(
        &mut self,
        layout: Layout,
    ) -> Result<WritableBuffer, AssemblerError>;

    /// Free the underlying memory of a [`ReadOnlyBuffer`].
    fn deallocate_read_only_buffer(&mut self, buffer: ExecutableBuffer);

    /// Allocate a new [`WritableBuffer`] (which can not be promoted).
    ///
    /// If the underlying allocations suceeds `Some(buffer)` is returned, otherwise `None` is
    /// returned.
    fn allocate_read_write_buffer(
        &mut self,
        layout: Layout,
    ) -> Result<WritableBuffer, AssemblerError>;

    /// Free the underlying memory of a [`ReadOnlyBuffer`].
    fn deallocate_read_write_buffer(&mut self, buffer: ExecutableBuffer);

    /// Convert a [`WritableBuffer`] to [`ExecutableBuffer`].
    ///
    /// # Panics
    /// If `buffer.get_target_buffer_type()` does not return
    /// [`ExecutableBuffer`](TargetBufferType::ExecutableBuffer), this function will panic.
    fn make_executable(&mut self, buffer: WritableBuffer) -> ExecutableBuffer;

    /// Convert a [`ReadOnlyBuffer`] to [`ExecutableBuffer`].
    ///
    /// # Panics
    /// If `buffer.get_target_buffer_type()` does not return
    /// [`ReadOnlyBuffer`](TargetBufferType::ReadOnlyBuffer), this function will panic.
    fn make_read_only(&mut self, buffer: WritableBuffer) -> ReadOnlyBuffer;
}
