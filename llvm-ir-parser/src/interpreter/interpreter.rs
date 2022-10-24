#![allow(dead_code)]
#![allow(unused)]

use crate::bitcode::bitcode;
use crate::bitcode::constant;
// use crate::bitcode::function;
use crate::bitcode::function;
use crate::bitcode::global_variable;
use crate::bitcode::local_variable;
use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::error;
use crate::interpreter::value;

use std::alloc::alloc;
use std::alloc::dealloc;
use std::alloc::Layout;
use std::any::type_name;
use std::collections::HashMap;
use std::mem;
use std::mem::align_of;
use std::mem::size_of;

/// Poison pill programm counter.
///
/// The `POISON_PILL_PC` will mark the returning from the entry function.
const POISON_PILL_PC: usize = usize::MAX;

/// Required minimum stack alignment.
pub const STACK_ALIGNMENT: usize = if cfg!(target_arch = "x86") {
    16
} else if cfg!(target_arch = "x86_64") {
    16
} else if cfg!(target_arch = "mips") {
    8
} else if cfg!(target_arch = "powerpc") {
    8
} else if cfg!(target_arch = "powerpc64") {
    16
} else if cfg!(target_arch = "arm") {
    8
} else if cfg!(target_arch = "aarch64") {
    16
} else {
    16
};

/// LLVM IR Interpreter
///
/// TODO: Lookup of pointers using sorted list of values. Cleanup of local values will be trivial due to simply poping values of the list.
pub struct Interpreter {
    /// Parsed LLVM bitcode.
    bitcode: bitcode::Bitcode,

    /// Program counter.
    pc: usize,

    /// Stack pointer.
    sp: *mut u8,

    /// Frame pointer.
    fp: *mut u8,

    /// Stack memory.
    stack_mem: (*mut u8, Layout),

    /// Data memory.
    data_mem: (*mut u8, Layout),

    /// List of values for local variables
    local_var_values: Vec<value::Value>,

    /// List of values for local variables
    global_var_values: HashMap<global_variable::GlobalVariableRef, value::Value>,

    /// Unwinding (function) stack.
    unwinding_stack: Vec<function::FunctionRef>,
}

impl Interpreter {
    /// Create a new LLVM IR interpreter.
    ///
    /// * `bitcode`: Parsed LLVM bitcode
    pub fn new(bitcode: bitcode::Bitcode, stack_size: usize) -> Result<Self, error::JitError> {
        todo!("TODO: Implement me");
    }

    /// Interpret LLVM IR code.
    ///
    /// * `entry_fn`: Name of entry function
    /// * `args`: Command line arguments
    pub fn interpret(
        &mut self,
        entry_fn: String,
        args: Vec<String>,
    ) -> Result<u8, error::JitError> {
        todo!("TODO: Implement me");
    }

    /// Interpret next instruction.
    ///
    /// Interpret the next instruction as specified by the current `self.pc`.
    fn interpret_next_instruction(&mut self) -> Result<(), error::JitError> {
        todo!("TODO: Implement me");
    }

    /// Prepare `argc` as `i<n> noundef %0`.
    ///
    /// * `args_len`: Length of `args`.
    fn prepare_argc(&mut self, args_len: usize, ty: ty::TypeRef) -> Result<(), error::JitError> {
        todo!("TODO: Implement me");
    }

    /// Prepare `argv` as `i<m>** noundef %1`.
    ///
    /// * `args`: Rusty `args`.
    fn prepare_argv(&mut self, args: Vec<String>, ty: ty::TypeRef) -> Result<(), error::JitError> {
        todo!("TODO: Implement me");
    }

    /// Read raw value from data/stack memory.
    ///
    /// * `ptr`: Source pointer.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    fn read_raw_value<T>(&self, ptr: *const T) -> T {
        let size = size_of::<T>();
        let alignment = size_of::<T>();

        /* Check alignment */
        if ptr.align_offset(alignment) != 0 {
            log::warn!(
                "Potential unaligned memory access! Pointer: {:#018x}, Type: {}",
                ptr as usize,
                type_name::<T>()
            );
        }

        /* Check bounds */
        let start = ptr.cast::<u8>();
        let end = unsafe { ptr.cast::<u8>().add(size) };

        let stack_start = self.stack_mem.0 as *const u8;
        let stack_end = unsafe { stack_start.add(self.stack_mem.1.size()) };

        let data_start = self.data_mem.0 as *const u8;
        let data_end = unsafe { data_start.add(self.data_mem.1.size()).cast::<u8>() };

        if (stack_start <= start && start < stack_end) && (stack_start < end && end <= stack_end) {
            return unsafe { ptr.read_unaligned() };
        }

        if (data_start <= start && start < data_end) && (data_start < end && end <= data_end) {
            return unsafe { ptr.read_unaligned() };
        }

        panic!(
            "Potential out-of-bounds read:\nptr: {:#018x},\nstack: {:#018x} - {:#018x},\ndata: {:#018x} - {:#018x}",
            ptr as usize,
            stack_start as usize, stack_end as usize,
            data_start as usize, data_end as usize
        );
    }

    /// Read value from data/stack memory.
    ///
    /// * `value`: Value abstraction.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    fn read_value(&self, value: &mut value::Value) {
        match value {
            value::Value::FloatValue(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::DoubleValue(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::BoolValue(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::Int8Value(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::Int16Value(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::Int32Value(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::Int64Value(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::PointerValue(value) => value.val = self.read_raw_value(value.ptr.cast()),
            value::Value::ArrayValue(value) => {
                for val in value.vals.iter_mut() {
                    self.read_value(val);
                }
            }
            value::Value::StructValue(value) => {
                for val in value.vals.iter_mut() {
                    self.read_value(val);
                }
            }
        }
    }

    /// Write raw value to data/stack memory.
    ///
    /// * `t`: Source value.
    /// * `ptr`: Destination pointer.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    fn write_raw_value<T>(&self, t: T, ptr: *mut T) {
        let size = size_of::<T>();
        let alignment = size_of::<T>();

        /* Check alignment */
        if ptr.align_offset(alignment) != 0 {
            log::warn!(
                "Potential unaligned memory access! Pointer: {:#018x}, Type: {}",
                ptr as usize,
                type_name::<T>()
            );
        }

        /* Check bounds */
        let start = ptr.cast::<u8>();
        let end = unsafe { ptr.cast::<u8>().add(size) };

        let stack_start = self.stack_mem.0;
        let stack_end = unsafe { stack_start.add(self.stack_mem.1.size()) };

        let data_start = self.data_mem.0;
        let data_end = unsafe { data_start.add(self.data_mem.1.size()).cast::<u8>() };

        if (stack_start <= start && start < stack_end) && (stack_start < end && end <= stack_end) {
            unsafe { ptr.write_unaligned(t) };
        } else if (data_start <= start && start < data_end) && (data_start < end && end <= data_end)
        {
            unsafe { ptr.write_unaligned(t) };
        }

        panic!(
            "Potential out-of-bounds write:\nptr: {:#018x},\nstack: {:#018x} - {:#018x},\ndata: {:#018x} - {:#018x}",
            ptr as usize,
            stack_start as usize, stack_end as usize,
            data_start as usize, data_end as usize
        );
    }

    /// Write value to data/stack memory.
    ///
    /// * `value`: Value abstraction.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    fn write_value(&self, value: &value::Value) {
        match value {
            value::Value::FloatValue(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::DoubleValue(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::BoolValue(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::Int8Value(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::Int16Value(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::Int32Value(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::Int64Value(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::PointerValue(value) => self.write_raw_value(value.val, value.ptr.cast()),
            value::Value::ArrayValue(value) => {
                for value in value.vals.iter() {
                    self.write_value(value);
                }
            }
            value::Value::StructValue(value) => {
                for value in value.vals.iter() {
                    self.write_value(value);
                }
            }
        }
    }

    fn lookup_local_value(
        &self,
        _function: function::FunctionRef,
        _local_var: local_variable::LocalVariableRef,
    ) -> Result<value::Value, error::JitError> {
        todo!("TODO: Implement me");
    }

    fn lookup_global_value(
        &self,
        _global_var: global_variable::GlobalVariableRef,
    ) -> Result<value::Value, error::JitError> {
        todo!("TODO: Implement me");
    }
}

impl Drop for Interpreter {
    fn drop(&mut self) {
        unsafe {
            dealloc(self.stack_mem.0, self.stack_mem.1);
            dealloc(self.data_mem.0, self.data_mem.1);
        }
    }
}
