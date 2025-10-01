//! Specialized Allocator Trait for JIT Compilers (based on [`Allocator`](core::alloc::Allocator)).

use core::alloc::Layout;
use core::borrow::{Borrow, BorrowMut};
use core::ffi::c_void;
use core::fmt::Debug;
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
    /// dealing with raw pointers. Only [`promote_executable`](Allocator::promote_executable) should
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

    /// Destory [`ExecutableBuffer`] and return raw pointer.
    ///
    /// The underlying memory of every [`ExecutableBuffer`] is solely managed by its [`Allocator`]
    /// implementation, thus, it must never be returned to an other allocator. As a consequence,
    /// the [`Allocator`] must use [`destory`](ExecutableBuffer::destroy) for its implementation of
    /// [`deallocate_executable_buffer`](Allocator::deallocate_executable_buffer), i.e.
    /// [`drop`]ping a buffer will [`panic`].
    #[must_use]
    pub unsafe fn destroy(self) -> (NonNull<c_void>, Layout) {
        let ret = (
            self.start,
            Layout::from_size_align(self.size, self.alignment).unwrap(),
        );

        // XXX: Prevent calling `drop`. See implementation of `Drop` trait below.
        core::mem::forget(self);

        ret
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

impl Borrow<NonNull<c_void>> for ExecutableBuffer {
    fn borrow(&self) -> &NonNull<c_void> {
        self.start.borrow()
    }
}

impl BorrowMut<NonNull<c_void>> for ExecutableBuffer {
    fn borrow_mut(&mut self) -> &mut NonNull<c_void> {
        self.start.borrow_mut()
    }
}

impl Drop for ExecutableBuffer {
    /// Drop [`ExecutableBuffer`] - not really.
    ///
    /// # Safety
    /// The [`Allocator`] trait assumes that every allocated [`ExecutableBuffer`] will be freed using
    /// [`deallocate_executable_buffer`](Allocator::deallocate_executable_buffer). Hereby, every
    /// implementation *must* use [`destroy`](ExecutableBuffer::destroy). Otherwise, [`drop`] will
    /// trigger [`panic`].
    fn drop(&mut self) {
        panic!(
            "ExecutableBuffers {} must never be droped! Use ExecutableBuffer::destroy instead!",
            self
        )
    }
}

unsafe impl Send for ExecutableBuffer {}
unsafe impl Sync for ExecutableBuffer {}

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
    /// dealing with raw pointers. Only [`promote_read_only`](Allocator::promote_read_only) should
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

    /// Destory [`ReadOnlyBuffer`] and return raw pointer.
    ///
    /// The underlying memory of every [`ReadOnlyBuffer`] is solely managed by its [`Allocator`]
    /// implementation, thus, it must never be returned to an other allocator. As a consequence,
    /// the [`Allocator`] must use [`destory`](ReadOnlyBuffer::destroy) for its implementation of
    /// [`deallocate_read_only_buffer`](Allocator::deallocate_read_only_buffer), i.e. [`drop`]ping
    /// a buffer will [`panic`].
    #[must_use]
    pub unsafe fn destroy(self) -> (NonNull<c_void>, Layout) {
        let ret = (
            self.start,
            Layout::from_size_align(self.size, self.alignment).unwrap(),
        );

        // XXX: Prevent calling `drop`. See implementation of `Drop` trait below.
        core::mem::forget(self);

        ret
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

impl Borrow<NonNull<c_void>> for ReadOnlyBuffer {
    fn borrow(&self) -> &NonNull<c_void> {
        self.start.borrow()
    }
}

impl BorrowMut<NonNull<c_void>> for ReadOnlyBuffer {
    fn borrow_mut(&mut self) -> &mut NonNull<c_void> {
        self.start.borrow_mut()
    }
}

impl Drop for ReadOnlyBuffer {
    /// Drop [`ReadOnlyBuffer`] - not really.
    ///
    /// # Safety
    /// The [`Allocator`] trait assumes that every allocated [`ReadOnlyBuffer`] will be freed using
    /// [`deallocate_read_only_buffer`](Allocator::deallocate_read_only_buffer). Hereby, every
    /// implementation *must* use [`destroy`](ReadOnlyBuffer::destroy). Otherwise, [`drop`] will
    /// trigger [`panic`].
    fn drop(&mut self) {
        panic!(
            "ReadOnlyBuffers {} must never be droped! Use ReadOnlyBuffer::destroy instead!",
            self
        )
    }
}

unsafe impl Send for ReadOnlyBuffer {}
unsafe impl Sync for ReadOnlyBuffer {}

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
    virt_start: NonNull<c_void>,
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
            virt_start: start,
            size,
            alignment,
            target_buffer_type,
            position: 0,
        }
    }

    /// Create a new [`WritableBuffer`] which is mapped twice of which at least one mapping is
    /// writable. The writable mapping starts at `virt_start`.
    ///
    /// # Unsafe
    ///
    /// This function is marked as `unsafe` due to being part of the buffer management und, thus,
    /// dealing with raw pointers. Only
    /// [`allocate_executable_buffer`](Allocator::allocate_executable_buffer),
    /// [`allocate_read_only_buffer`](Allocator::allocate_read_only_buffer) or
    /// [`allocate_read_write_buffer`](Allocator::allocate_read_write_buffer) should invoke this
    /// function if no other object reference the underlying memory.
    pub unsafe fn new_virt(
        start: NonNull<c_void>,
        virt_start: NonNull<c_void>,
        size: usize,
        alignment: usize,
        target_buffer_type: Option<TargetBufferType>,
    ) -> Self {
        Self {
            start,
            virt_start,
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

    /// Get start (logical) address of [`WritableBuffer`].
    pub fn get_virt_start(&self) -> NonNull<c_void> {
        self.virt_start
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

    /// Get current (write) cursor position as `NonNull<c_void>`.
    ///
    /// # Panics
    /// If `addr` lays outside of the addressible area of the [`WritableBuffer`], this function
    /// will `panic`.
    pub fn set_cursor_position_by_address(&mut self, addr: NonNull<c_void>) {
        let start = self.start;
        let end = unsafe { start.byte_add(self.size) };
        if addr < start || end <= addr {
            panic!(
                "Value of address exceeds bounds of buffer (expected: [{:p}, {:p}), got: {:p})",
                start, end, addr
            );
        }

        // Calculate offset
        let offset = unsafe { usize::try_from(addr.byte_offset_from(start)).unwrap() };

        // Update cursor
        self.position = offset;
    }

    /// Set current (write) cursor position.
    ///
    /// # Panics
    /// If `cursor` is outside of the addressible area of the [`WritableBuffer`] (`cursor >=
    /// self.get_size()`), this function will `panic`.
    pub fn set_cursor_position(&mut self, cursor: usize) {
        // Check bounds
        if cursor > self.size {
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
            unsafe { core::slice::from_raw_parts_mut(self.virt_start.as_ptr().cast(), self.size) };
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
            unsafe { core::slice::from_raw_parts_mut(self.virt_start.as_ptr().cast(), self.size) };
        for i in 0..num {
            let start = i * pattern.len();
            let end = start + pattern.len();
            buffer[start..end].copy_from_slice(pattern);
        }
    }

    /// Destory [`WritableBuffer`] and return raw pointer.
    ///
    /// The underlying memory of every [`WritableBuffer`] is solely managed by its [`Allocator`]
    /// implementation, thus, it must never be returned to an other allocator. As a consequence,
    /// the [`Allocator`] must use [`destory`](WritableBuffer::destroy) for its implementation of
    /// [`deallocate_writable_buffer`](Allocator::deallocate_writable_buffer), i.e.
    /// [`drop`]ping a buffer will [`panic`].
    #[must_use]
    pub unsafe fn destroy(self) -> (NonNull<c_void>, Layout) {
        let ret = (
            self.start,
            Layout::from_size_align(self.size, self.alignment).unwrap(),
        );

        // XXX: Prevent calling `drop`. See implementation of `Drop` trait below.
        core::mem::forget(self);

        ret
    }
}

impl Display for WritableBuffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let start = self.get_start();
        let size = self.get_size();
        let end = unsafe { start.byte_add(size) };

        write!(f, "[{:p}:{:p}]", start, end)?;
        write!(f, "[rw-]")?;

        if self.start != self.virt_start {
            let virt_start = self.virt_start;
            let virt_end = unsafe { start.byte_add(size) };
            write!(f, "[{:p}:{:p}]", virt_start, virt_end)?;
        }

        if let Some(target_buffer_type) = self.target_buffer_type {
            write!(f, " (target: {})", target_buffer_type)?;
        }

        Ok(())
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

impl Borrow<NonNull<c_void>> for WritableBuffer {
    fn borrow(&self) -> &NonNull<c_void> {
        self.start.borrow()
    }
}

impl BorrowMut<NonNull<c_void>> for WritableBuffer {
    fn borrow_mut(&mut self) -> &mut NonNull<c_void> {
        self.start.borrow_mut()
    }
}

impl Drop for WritableBuffer {
    /// Drop [`WritableBuffer`] - not really.
    ///
    /// # Safety
    /// The [`Allocator`] trait assumes that every allocated [`WritableBuffer`] will be freed using
    /// [`deallocate_writable_buffer`](Allocator::deallocate_writable_buffer). Hereby, every
    /// implementation *must* use [`destroy`](WritableBuffer::destroy). Otherwise, [`drop`] will
    /// trigger [`panic`].
    fn drop(&mut self) {
        panic!(
            "WritableBuffers {} must never be droped! Use WritableBuffer::destroy instead!",
            self
        )
    }
}

unsafe impl Send for WritableBuffer {}
unsafe impl Sync for WritableBuffer {}

/// Specialized Allocator Trait for JIT Compilers.
pub trait Allocator: Send + Sync {
    /// Allocate a new [`WritableBuffer`] which can be promoted to a [`ExecutableBuffer`] using
    /// [`promote_executable`](Allocator::promote_executable).
    ///
    /// If the underlying allocations succeeds `Some(buffer)` is returned, otherwise `None` is
    /// returned.
    fn allocate_executable_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError>;

    /// Free the underlying memory of a [`ExecutableBuffer`].
    fn deallocate_executable_buffer(&self, buffer: ExecutableBuffer);

    /// Allocate a new [`WritableBuffer`] which can be promoted to a [`ReadOnlyBuffer`] using
    /// [`promote_read_only`](Allocator::promote_read_only).
    ///
    /// If the underlying allocations succeeds `Some(buffer)` is returned, otherwise `None` is
    /// returned.
    fn allocate_read_only_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError>;

    /// Free the underlying memory of a [`ReadOnlyBuffer`].
    fn deallocate_read_only_buffer(&self, buffer: ReadOnlyBuffer);

    /// Allocate a new [`WritableBuffer`] (which can not be promoted).
    ///
    /// If the underlying allocations succeeds `Some(buffer)` is returned, otherwise `None` is
    /// returned.
    fn allocate_read_write_buffer(&self, layout: Layout) -> Result<WritableBuffer, AssemblerError>;

    /// Free the underlying memory of a [`WritableBuffer`].
    fn deallocate_writable_buffer(&self, buffer: WritableBuffer);

    /// Convert a [`WritableBuffer`] to [`ExecutableBuffer`].
    ///
    /// # Panics
    /// If `buffer.get_target_buffer_type()` does not return
    /// [`ExecutableBuffer`](TargetBufferType::ExecutableBuffer), this function will panic.
    fn promote_executable(&self, buffer: WritableBuffer) -> ExecutableBuffer;

    /// Convert a [`ExecutableBuffer`] back again to a [`WritableBuffer`].
    fn demote_from_executable(
        &self,
        buffer: ExecutableBuffer,
    ) -> Result<WritableBuffer, AssemblerError>;

    /// Convert a [`ReadOnlyBuffer`] to [`ExecutableBuffer`].
    ///
    /// # Panics
    /// If `buffer.get_target_buffer_type()` does not return
    /// [`ReadOnlyBuffer`](TargetBufferType::ReadOnlyBuffer), this function will panic.
    fn promote_read_only(&self, buffer: WritableBuffer) -> ReadOnlyBuffer;

    /// Convert a [`ReadOnlyBuffer`] back again to a [`WritableBuffer`].
    fn demote_from_read_only(
        &self,
        buffer: ReadOnlyBuffer,
    ) -> Result<WritableBuffer, AssemblerError>;
}
