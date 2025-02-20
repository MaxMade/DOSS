//! JIT GDB Debugging Interface
//!
//! See [JIT Interface (Debugging with GDB)](https://sourceware.org/gdb/current/onlinedocs/gdb.html/JIT-Interface.html) for more information.

use alloc::boxed::Box;
use core::cell::UnsafeCell;
use core::ffi::c_char;
use core::ffi::c_void;
use core::ptr;
use core::ptr::NonNull;

use alloc::vec::Vec;

use crate::compiler::elf::Section;
use crate::compiler::elf::ELF;
use crate::utils::buffer::Buffer;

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
    next_entry: *mut JITCodeEntry,
    prev_entry: *mut JITCodeEntry,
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
    code_entries: Vec<Box<JITCodeEntry>>,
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
    #[allow(static_mut_refs)]
    pub fn register_global_symbol(
        &mut self,
        identifier: &str,
        is_global: bool,
        section: Section,
        addr: NonNull<c_void>,
        size: usize,
    ) {
        let mut elf = ELF::new();
        elf.add_global_symbol(identifier, is_global, section, addr.as_ptr(), size);
        let buffer = elf.serialize();

        // Create code entry
        let code_entry = JITCodeEntry {
            next_entry: ptr::null_mut(),
            prev_entry: ptr::null_mut(),
            symfile_addr: buffer.get_start().as_ptr() as _,
            symfile_size: buffer.get_size() as _,
        };
        let new_head = Box::into_raw(Box::new(code_entry));

        // Update link list
        unsafe {
            let old_head = __jit_debug_descriptor.get_mut().first_entry;

            new_head.as_mut().unwrap().next_entry = old_head;
            if let Some(old_head) = old_head.as_mut() {
                old_head.prev_entry = new_head;
            }
        }

        // Update debug descriptor
        unsafe {
            let debug_descriptor = __jit_debug_descriptor.get().as_mut().unwrap();
            debug_descriptor.relevant_entry = new_head;
            debug_descriptor.action_flag = JITAction::RegisterFn as _;
        }

        // Notify debugger
        unsafe {
            __jit_debug_register_code();
        }

        self.elfs.push(buffer);
        self.code_entries.push(unsafe { Box::from_raw(new_head) });
    }

    /// Register new global variable.
    #[allow(static_mut_refs)]
    pub fn register_function(
        &mut self,
        identifier: &str,
        is_global: bool,
        addr: NonNull<c_void>,
        size: usize,
    ) {
        let mut elf = ELF::new();
        elf.add_function(identifier, is_global, addr.as_ptr(), size);
        let buffer = elf.serialize();

        // Create code entry
        let code_entry = JITCodeEntry {
            next_entry: ptr::null_mut(),
            prev_entry: ptr::null_mut(),
            symfile_addr: buffer.get_start().as_ptr() as _,
            symfile_size: buffer.get_size() as _,
        };
        let new_head = Box::into_raw(Box::new(code_entry));

        // Update link list
        unsafe {
            let old_head = __jit_debug_descriptor.get_mut().first_entry;

            new_head.as_mut().unwrap().next_entry = old_head;
            if let Some(old_head) = old_head.as_mut() {
                old_head.prev_entry = new_head;
            }
        }

        // Update debug descriptor
        unsafe {
            let debug_descriptor = __jit_debug_descriptor.get().as_mut().unwrap();
            debug_descriptor.relevant_entry = new_head;
            debug_descriptor.action_flag = JITAction::RegisterFn as _;
        }

        // Notify debugger
        unsafe {
            __jit_debug_register_code();
        }

        self.elfs.push(buffer);
        self.code_entries.push(unsafe { Box::from_raw(new_head) });
    }
}

unsafe impl Send for GDBInterface {}
unsafe impl Sync for GDBInterface {}
