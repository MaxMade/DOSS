//! Pointer type that owns a heap allocation.

use core::alloc::Layout;
use core::ffi::c_void;
use core::fmt::Debug;
use core::fmt::Display;
use core::ptr::NonNull;

/// Pointer type that owns a heap allocation.
#[derive(Debug)]
pub struct Buffer {
    start: NonNull<c_void>,
    size: usize,
    alignment: usize,
    position: usize,
}

impl Display for Buffer {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let start = self.get_start();
        let size = self.get_size();
        let end = unsafe { start.byte_add(size) };
        write!(f, "[{:p}:{:p}]", start, end)
    }
}

impl Buffer {
    /// Create a new [`Buffer`].
    pub fn new(size: usize, alignment: usize) -> Self {
        let layout = Layout::from_size_align(size, alignment).unwrap();
        let start: *mut c_void = unsafe { alloc::alloc::alloc(layout).cast() };
        if start.is_null() {
            alloc::alloc::handle_alloc_error(layout);
        }
        let start = NonNull::new(start).unwrap();
        Self {
            start,
            size,
            alignment,
            position: 0,
        }
    }

    /// Create a new [`Buffer`] from `value`.
    pub fn from<T: Sized>(value: T) -> Self {
        // Allocate memory
        let layout = Layout::for_value(&value);
        let size = layout.size();
        let alignment = layout.align();
        let start: *mut T = unsafe { alloc::alloc::alloc(layout).cast() };
        if start.is_null() {
            alloc::alloc::handle_alloc_error(layout);
        }

        // Intialize memory
        unsafe { start.write(value) };

        // Return buffer
        let start = NonNull::new(start.cast()).unwrap();
        Self {
            start,
            size,
            alignment,
            position: 0,
        }
    }

    /// Get start (logical) address of [`Buffer`].
    pub fn get_start(&self) -> NonNull<c_void> {
        self.start
    }

    /// Get size (in bytes) of [`Buffer`].
    pub fn get_size(&self) -> usize {
        self.size
    }

    /// Get minimum requested alignment of [`Buffer`].
    pub fn get_alignment(&self) -> usize {
        self.alignment
    }

    /// Write bytes of `value` to [`Buffer`].
    ///
    /// # Panics
    /// If this operation overflow the [`Buffer`], this function will [`panic`].
    pub fn write<T: Sized>(&mut self, value: &T) {
        let slice = unsafe {
            core::slice::from_raw_parts((value as *const T) as *const u8, core::mem::size_of::<T>())
        };

        self.write_bytes(slice);
    }

    /// Append bytes to [`Buffer`].
    ///
    /// # Panics
    /// If `bytes` overflows the [`Buffer`], this function will [`panic`].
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
}

impl Drop for Buffer {
    fn drop(&mut self) {
        let layout = Layout::from_size_align(self.size, self.alignment).unwrap();
        unsafe { alloc::alloc::dealloc(self.start.as_ptr().cast(), layout) };
    }
}

/// A pointer type that uniquely owns a heap allocation of type `T`
pub struct TypedBuffer<T: Sized> {
    ptr: NonNull<T>,
}

impl<T: Sized> TypedBuffer<T> {
    /// Create a new [`TypedBuffer`] from `value`
    pub fn new(value: T) -> Self {
        // Allocate memory
        let layout = Layout::new::<T>();
        let start: *mut T = unsafe { alloc::alloc::alloc(layout).cast() };
        if start.is_null() {
            alloc::alloc::handle_alloc_error(layout);
        }

        // Intialize memory
        unsafe { start.write(value) };

        // Return typed buffer
        let ptr = NonNull::new(start).unwrap();
        Self { ptr }
    }

    /// Get start (logical) address of [`TypedBuffer`].
    pub fn get_start(&self) -> NonNull<T> {
        self.ptr
    }

    /// Get size (in bytes) of [`TypedBuffer`].
    pub fn get_size(&self) -> usize {
        core::mem::size_of::<T>()
    }

    /// Get minimum requested alignment of [`Buffer`].
    pub fn get_alignment(&self) -> usize {
        core::mem::align_of::<T>()
    }
}

impl<T: Display> Display for TypedBuffer<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let value = unsafe { self.ptr.as_ref() };
        write!(f, "{}", value)
    }
}

impl<T: Debug> Debug for TypedBuffer<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let value = unsafe { self.ptr.as_ref() };
        write!(f, "{:?}", value)
    }
}

impl<T: Sized> Drop for TypedBuffer<T> {
    fn drop(&mut self) {
        let layout = Layout::new::<T>();
        unsafe { alloc::alloc::dealloc(self.ptr.as_ptr().cast(), layout) };
    }
}
