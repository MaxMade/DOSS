//! JIT GDB Debugging Interface
//!
//! See [JIT Interface (Debugging with GDB)](https://sourceware.org/gdb/current/onlinedocs/gdb.html/JIT-Interface.html) for more information.

use core::cell::UnsafeCell;
use core::ffi::c_char;
use core::ffi::c_void;
use core::ptr;
use core::ptr::NonNull;

use alloc::vec::Vec;

use crate::debug::elf::ELF;
use crate::utils::buffer::Buffer;
use crate::utils::buffer::TypedBuffer;

#[allow(dead_code)]
#[derive(Debug)]
#[repr(C)]
enum JITAction {
    NoAction = 0,
    RegisterFn = 1,
    UnregisterFn = 2,
}

#[derive(Debug)]
#[repr(C)]
struct JITCodeEntry {
    next_entry: *const JITCodeEntry,
    prev_entry: *const JITCodeEntry,
    symfile_addr: *const c_char,
    symfile_size: u64,
}

#[derive(Debug)]
#[repr(C)]
struct JITDescriptor {
    version: u32,
    action_flag: u32,
    relevant_entry: *mut JITCodeEntry,
    first_entry: *mut JITCodeEntry,
}

/// Raw callback to (un)register symbol/debugging information.
#[no_mangle]
pub unsafe extern "C" fn __jit_debug_register_code() {}

/// Raw global variable to share symbol/debugging information with GDB.
///
/// # Important
#[no_mangle]
#[allow(private_interfaces)]
#[allow(non_upper_case_globals)]
pub static mut __jit_debug_descriptor: UnsafeCell<JITDescriptor> = UnsafeCell::new(JITDescriptor {
    version: 1,
    action_flag: 0,
    relevant_entry: ptr::null_mut(),
    first_entry: ptr::null_mut(),
});

/// GDB Interface for JIT compilers.
#[derive(Debug)]
pub struct GDBInterface {
    elfs: Vec<Buffer>,
    code_entries: Vec<TypedBuffer<JITCodeEntry>>,
}

impl GDBInterface {
    /// Create a new [`GDBInterface`].
    pub fn new() -> Self {
        Self {
            elfs: Vec::new(),
            code_entries: Vec::new(),
        }
    }

    /// Register new global variable.
    pub fn register_global_symbol(
        &mut self,
        identifier: &str,
        is_global: bool,
        is_constant: bool,
        addr: NonNull<c_void>,
        size: usize,
    ) {
        let mut elf = ELF::new();
        elf.add_global_symbol(identifier, is_global, is_constant, addr, size, false);
        let buffer = elf.serialize();

        // Create code entry
        let code_entry = JITCodeEntry {
            next_entry: ptr::null(),
            prev_entry: ptr::null(),
            symfile_addr: buffer.get_start().as_ptr() as _,
            symfile_size: buffer.get_size() as _,
        };
        let code_entry = TypedBuffer::new(code_entry);
        let mut new_head = code_entry.get_start();

        unsafe {
            let debug_descriptor = &mut *__jit_debug_descriptor.get();
            new_head.as_mut().next_entry = debug_descriptor.first_entry;

            if let Some(old_head) = debug_descriptor.first_entry.as_mut() {
                old_head.prev_entry = new_head.as_ptr().cast();
            }

            debug_descriptor.first_entry = new_head.as_ptr().cast();
            debug_descriptor.relevant_entry = new_head.as_ptr().cast();
            debug_descriptor.action_flag = JITAction::RegisterFn as _;
        }

        // Notify debugger
        unsafe {
            __jit_debug_register_code();
        }

        self.elfs.push(buffer);
        self.code_entries.push(code_entry);
    }

    /// Register new global variable.
    pub fn register_function(
        &mut self,
        identifier: &str,
        is_global: bool,
        addr: NonNull<c_void>,
        size: usize,
    ) {
        let mut elf = ELF::new();
        elf.add_function(identifier, is_global, addr, size, false);
        let buffer = elf.serialize();

        // Create code entry
        let code_entry = JITCodeEntry {
            next_entry: ptr::null(),
            prev_entry: ptr::null(),
            symfile_addr: buffer.get_start().as_ptr() as _,
            symfile_size: buffer.get_size() as _,
        };
        let code_entry = TypedBuffer::new(code_entry);
        let mut new_head = code_entry.get_start();

        unsafe {
            let debug_descriptor = &mut *__jit_debug_descriptor.get();
            new_head.as_mut().next_entry = debug_descriptor.first_entry;

            if let Some(old_head) = debug_descriptor.first_entry.as_mut() {
                old_head.prev_entry = new_head.as_ptr().cast();
            }

            debug_descriptor.first_entry = new_head.as_ptr().cast();
            debug_descriptor.relevant_entry = new_head.as_ptr().cast();
            debug_descriptor.action_flag = JITAction::RegisterFn as _;
        }

        // Notify debugger
        unsafe {
            __jit_debug_register_code();
        }

        self.elfs.push(buffer);
        self.code_entries.push(code_entry);
    }
}
