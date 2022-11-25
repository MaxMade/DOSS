use crate::bitcode::bitcode;
use crate::bitcode::blocks::constant;
use crate::bitcode::blocks::function;
use crate::bitcode::blocks::global_variable;
use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::blocks::r#type::Typed;
use crate::bitcode::instructions::instruction as bitcode_instruction;
use crate::bitcode::program_counter::ProgramCounter;
use crate::error;
use crate::interpreter::stack_frame;
use crate::interpreter::values::array_value;
use crate::interpreter::values::pointer_value;
use crate::interpreter::values::value;
use crate::interpreter::values::value::AsPtr;

use core::any::type_name;
use core::mem::size_of;
use std::alloc::alloc;
use std::alloc::dealloc;
use std::alloc::Layout;
use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::ptr::copy;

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

#[macro_export]
macro_rules! stringify_address {
    ($value:expr) => {
        if core::mem::size_of::<*mut u8>() == 2 {
            format!("{:#06x}", $value as usize)
        } else if core::mem::size_of::<*mut u8>() == 4 {
            format!("{:#010x}", $value as usize)
        } else if core::mem::size_of::<*mut u8>() == 8 {
            format!("{:#018x}", $value as usize)
        } else if core::mem::size_of::<*mut u8>() == 16 {
            format!("{:#034x}", $value as usize)
        } else {
            panic!(
                "Unsupported pointer width: {} bits",
                core::mem::size_of::<*mut u8>()
            );
        }
    };
}

/// LLVM IR Interpreter
pub struct Interpreter {
    /// Parsed LLVM bitcode.
    bitcode: bitcode::Bitcode,

    /// Program counter.
    pub(in crate::interpreter) pc: usize,

    /// Stack pointer.
    pub(in crate::interpreter) sp: *mut u8,

    /// Frame pointer.
    pub(in crate::interpreter) fp: *mut u8,

    /// Stack memory.
    stack_mem: (*mut u8, Layout),

    /// Data memory.
    data_mem: (*mut u8, Layout),

    /// Map of precalculated stack frame layouts.
    pub(in crate::interpreter) stack_frames:
        HashMap<function::FunctionRef, stack_frame::StackFrame>,

    /// List of values for local variables
    pub(in crate::interpreter) global_var_values:
        HashMap<global_variable::GlobalVariableRef, value::Value>,

    /// Lookup table: Logical address to function reference.
    functions: Vec<function::FunctionRef>,
}

impl Interpreter {
    /// Create a new LLVM IR interpreter.
    ///
    /// * `bitcode`: Parsed LLVM bitcode
    pub fn new(bitcode: bitcode::Bitcode, stack_size: usize) -> Result<Self, error::JitError> {
        /* Get required memory layout for stack */
        let stack_layout = Layout::from_size_align(stack_size, STACK_ALIGNMENT).unwrap();

        /* Allocate stack */
        let stack = unsafe {
            let stack = alloc(stack_layout);
            if stack.is_null() {
                let error = error::JitError::OutOfMemory;
                log::warn!("Unable to allcote stack memory: {}", error);
                return Err(error);
            }

            stack
        };
        let stack_mem = (stack, stack_layout);

        /* Prepare stack pointer */
        let sp = unsafe { stack.add(stack_size) };

        /* Pre-calculate stack frame layout of each function */
        let mut stack_frames = HashMap::new();
        for function in &bitcode.functions {
            /* Ignore LLVM debugging fuctions */
            if function.as_ref().identifier.starts_with("llvm.dbg") {
                continue;
            }
            let stack_frame = stack_frame::StackFrame::new(function.clone());
            stack_frames.insert(function.clone(), stack_frame);
        }

        /* Get required alignment of data memory */
        let data_alignment = bitcode
            .global_variables
            .iter()
            .map(|e| e.as_ref().alignment())
            .max()
            .unwrap_or(STACK_ALIGNMENT);

        /* Get required memory layout for data */
        let mut data_size = 0usize;
        for i in 0..bitcode.global_variables.len() {
            let global_var = &bitcode.global_variables[i];
            let global_var_size = global_var.as_ref().size();

            /* Allocate actual size */
            data_size += global_var_size;

            /* Consider alignment of next global variable */
            if let Some(next_global_var) = bitcode.global_variables.get(i + 1) {
                let next_global_var_alignment = next_global_var.as_ref().alignment();
                let reminder = data_size % next_global_var_alignment;
                if reminder != 0 {
                    data_size += next_global_var_alignment - reminder;
                }
            }
        }
        let data_layout = Layout::from_size_align(data_size, data_alignment).unwrap();

        /* Allocate data */
        let data = unsafe {
            let data = alloc(data_layout);
            if data.is_null() {
                let error = error::JitError::OutOfMemory;
                log::warn!("Unable to allcote data memory: {}", error);
                return Err(error);
            }

            data
        };
        let data_mem = (data, data_layout);

        /* Allocate global variables */
        let mut drag_data_ptr = data;
        let mut global_var_values = HashMap::new();
        for i in 0..bitcode.global_variables.len() {
            assert!(drag_data_ptr >= data_mem.0);
            assert!(drag_data_ptr < unsafe { data_mem.0.add(data_mem.1.size()) });

            let global_var = &bitcode.global_variables[i];
            let global_var_size = global_var.as_ref().size();

            /* Create value */
            let value = value::Value::new(drag_data_ptr, global_var.as_ref().ty.clone());
            global_var_values.insert(global_var.clone(), value);

            /* Allocate size of global variables */
            drag_data_ptr = unsafe { drag_data_ptr.add(global_var_size) };

            /* Consider alignment of next global variable */
            if let Some(next_global_var) = bitcode.global_variables.get(i + 1) {
                let next_global_var_alignment = next_global_var.as_ref().alignment();
                let reminder = (drag_data_ptr as usize) % next_global_var_alignment;
                if reminder != 0 {
                    drag_data_ptr =
                        unsafe { drag_data_ptr.add((drag_data_ptr as usize) - reminder) };
                }
            }
        }
        assert_eq!(drag_data_ptr, unsafe { data.add(data_size) });

        /* Create lookup table for functions */
        let mut functions = Vec::new();
        for function in &bitcode.functions {
            /* Ignore LLVM debugging fuctions */
            if function.as_ref().identifier.starts_with("llvm.dbg") {
                continue;
            }
            functions.push(function.clone());
        }
        functions.sort_by_key(|f| f.as_ref().instructions.first().unwrap().as_ref().get_pc());

        Ok(Self {
            bitcode,
            pc: POISON_PILL_PC,
            sp,
            fp: sp,
            stack_mem,
            data_mem,
            stack_frames,
            global_var_values,
            functions,
        })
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
        /* Search associated function definition */
        let function = match self
            .bitcode
            .functions
            .iter()
            .find(|e| e.as_ref().identifier == entry_fn)
        {
            Some(function) => function,
            None => {
                let error = error::JitError::UnknownFunction;
                log::error!("Unable to find entry function: {}", error);
                return Err(error);
            }
        };

        /*
         * Step 0: Initialize global variable
         */
        let mut global_var_work_list =
            VecDeque::from_iter(self.bitcode.global_variables.iter().cloned());
        let mut processed_global_vars = HashSet::new();
        while !global_var_work_list.is_empty() {
            let global_var = global_var_work_list.pop_front().unwrap();
            let mut dst_value = self.global_var_values.get(&global_var).unwrap().clone();

            assert!(global_var.as_ref().initializer.is_some());
            let initializer = match &global_var.as_ref().initializer {
                Some(initializer) => initializer.clone(),
                None => todo!("TODO: Add suitiable error abstraction (Every global variable must have an initializer value)"),
            };

            match initializer {
                crate::bitcode::operand::Operand::Constant(dst) => {
                    /* Check type */
                    if global_var.as_ref().typed() != dst.as_ref().typed() {
                        let error = error::JitError::NonCompatibleType;
                        log::error!("Unable to initialize global variable: {}", error);
                        return Err(error);
                    }

                    /* Update value */
                    let src_value = value::Value::from(dst.clone());
                    value::Value::assign_val(&mut dst_value, &src_value);
                    self.write_value(&dst_value);

                    /* Update processed list */
                    processed_global_vars.insert(global_var);
                }
                crate::bitcode::operand::Operand::Function(_) => todo!("TODO: Implement me!"),
                crate::bitcode::operand::Operand::GlobalVariable(_) => todo!("TODO: Implement me!"),
                crate::bitcode::operand::Operand::LocalVariable(_) => {
                    panic!("Unable to initialize global variable from local variable!")
                }
            }
        }

        /*
         * Step 1: Check entry function
         */
        if entry_fn.eq("main") {
            /*
             * Step 2: Check type of argc/argv/return value
             */

            /* Step 2.1: Get type of argc */
            let argc_operand = match function.as_ref().parameters.get(0) {
                Some(argc) => argc.clone(),
                None => {
                    let error = error::JitError::InvalidEntryFunction;
                    log::error!("Unable to interpret main function: {}", error);
                    return Err(error);
                }
            };
            let argc_ty = argc_operand.as_ref().ty.clone();

            /* Step 2.2: Check type of argc */
            match *argc_ty.as_ref() {
                ty::Type::Integer { width } => {
                    if width != 32 {
                        todo!("TODO: Currently the argv must be i32!");
                    }
                }
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::warn!("Unable to prepare argc for main function: {}", error);
                    return Err(error);
                }
            }

            /* Step 2.3: Get type of argv */
            let argv_operand = match function.as_ref().parameters.get(1) {
                Some(argv) => argv.clone(),
                None => {
                    let error = error::JitError::InvalidEntryFunction;
                    log::error!("Unable to interpret main function: {}", error);
                    return Err(error);
                }
            };
            let argv_ty = argv_operand.as_ref().ty.clone();

            /* Step 2.4: Check type argv */
            match &*argv_ty.as_ref() {
                ty::Type::Pointer { ty, addr_space: _ } => match &*ty.as_ref() {
                    ty::Type::Pointer { ty, addr_space: _ } => match *ty.as_ref() {
                        ty::Type::Integer { width } => {
                            if width != 8 {
                                todo!("TODO: Currently the argv must be a pointer to a pointer to i8!");
                            }
                        }
                        _ => {
                            let error = error::JitError::NonCompatibleType;
                            log::warn!("Unable to prepare argc for main function: {}", error);
                            return Err(error);
                        }
                    },
                    _ => {
                        let error = error::JitError::NonCompatibleType;
                        log::warn!("Unable to prepare argv for main function: {}", error);
                        return Err(error);
                    }
                },
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::warn!("Unable to prepare argv for main function: {}", error);
                    return Err(error);
                }
            };

            /* Step 2.5: Get type of return value */
            let ret_ty = function.as_ref().ret_ty.clone();

            /* Step 2.6: Check type of return value */
            match &*ret_ty.as_ref() {
                ty::Type::Integer { width: _ } => { /* Nothing to do here */ }
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::warn!("Unable to prepare argc for main function: {}", error);
                    return Err(error);
                }
            }

            /*
             * Step 3: Push args onto stack
             */
            let mut args_pointer = Vec::new();
            for arg in &args {
                /* Step 3.1: Prepare type */
                let ty = ty::Type::Integer { width: 8 };
                let ty = ty::TypeRef::new(ty);
                let ty = ty::Type::Array {
                    len: arg.len() + 1,
                    ty,
                };
                let ty = ty::TypeRef::new(ty);

                /* Step 3.2: Allocate stack memory */
                self.sp = unsafe { self.sp.sub(ty.as_ref().size()) };

                /* Align stack pointer */
                let alignment = usize::max(ty.as_ref().alignment(), STACK_ALIGNMENT);
                let reminder = (self.sp as usize) % alignment;
                self.sp = unsafe { self.sp.sub(reminder) };

                /* Save pointer */
                args_pointer.push(self.sp);

                /* Step 3.3 Create value */
                let mut array_value = array_value::ArrayValue::new(self.sp, ty);

                for (i, char) in arg.chars().enumerate() {
                    let char_value = &mut array_value.vals[i];
                    match char_value {
                        value::Value::Int8Value(char_value) => char_value.val = char as i8,
                        _ => panic!("Unexpected value type!"),
                    };
                }
                let value = value::Value::ArrayValue(array_value);

                /* Step 3.4: Write value to memory */
                self.write_value(&value);
            }

            /*
             * Step 4: Push array of pointers onto stack
             */
            args_pointer.push(std::ptr::null_mut());

            /* Step 4.1: Prepare type of array of pointers */
            let args_ptr_array_ty = ty::Type::Integer { width: 8 };
            let args_ptr_array_ty = ty::TypeRef::new(args_ptr_array_ty);
            let args_ptr_array_ty = ty::Type::Pointer {
                ty: args_ptr_array_ty,
                addr_space: 0,
            };
            let args_ptr_array_ty = ty::TypeRef::new(args_ptr_array_ty);
            let args_ptr_array_ty = ty::Type::Array {
                len: args_pointer.len(),
                ty: args_ptr_array_ty,
            };
            let args_ptr_array_ty = ty::TypeRef::new(args_ptr_array_ty);

            /* Step 4.2: Allocate stack memory */
            self.sp = unsafe { self.sp.sub(args_ptr_array_ty.as_ref().size()) };

            /* Align stack pointer */
            let alignment = usize::max(args_ptr_array_ty.as_ref().alignment(), STACK_ALIGNMENT);
            let reminder = (self.sp as usize) % alignment;
            self.sp = unsafe { self.sp.sub(reminder) };

            /* Step 4.3 Create value */
            let mut array_value = array_value::ArrayValue::new(self.sp, args_ptr_array_ty);

            for (i, ptr) in args_pointer.iter().enumerate() {
                let element_value = &mut array_value.vals[i];
                match element_value {
                    value::Value::PointerValue(pointer_value) => pointer_value.val = *ptr,
                    _ => panic!("Unexpected value type!"),
                };
            }
            let array_value = value::Value::ArrayValue(array_value);

            /* Step 4.4: Write value to memory */
            self.write_value(&array_value);

            /*
             * Step 5: Allocate placeholder for return value
             */

            /* Step 5.1: Allocate stack memory */
            self.sp = unsafe { self.sp.sub(ret_ty.as_ref().size()) };

            /* Step 5.2: Align stack pointer */
            let alignment = STACK_ALIGNMENT;
            let reminder = (self.sp as usize) % alignment;
            self.sp = unsafe { self.sp.sub(reminder) };
            log::trace!(
                "Address of return value of main: {}",
                stringify_address!(self.sp)
            );

            /* Step 5.3: Save return value */
            let mut ret_value = value::Value::new(self.sp, ret_ty);

            /*
             * Step 6: Push pointer to placeholder of return value
             */

            /* Step 6.1: Allocate stack memory */
            self.sp = unsafe { self.sp.sub(size_of::<*mut u8>()) };

            /* Step 6.2: Align stack pointer */
            let alignment = STACK_ALIGNMENT;
            let reminder = (self.sp as usize) % alignment;
            self.sp = unsafe { self.sp.sub(reminder) };

            /* Step 6.3: Push pointer to placeholder for return value */
            self.write_raw_value(ret_value.as_ptr(), self.sp.cast());

            /*
             * Step 7: Push argv onto stack
             */

            /* Step 7.1: Allocate stack memory */
            self.sp = unsafe { self.sp.sub(argv_ty.as_ref().size()) };

            /* Step 7.2: Align stack pointer */
            let alignment = STACK_ALIGNMENT;
            let reminder = (self.sp as usize) % alignment;
            self.sp = unsafe { self.sp.sub(reminder) };
            log::trace!("Address of argv of main: {}", stringify_address!(self.sp));

            /* Step 7.3: Write argv pointer */
            let mut argv_value = pointer_value::PointerValue::new(self.sp, argv_ty.clone());
            argv_value.val = array_value.as_ptr() as *mut u8;
            self.write_value(&value::Value::PointerValue(argv_value));

            /*
             * Step 8: Push argc onto stack
             */

            /* Step 8.1: Allocate stack memory */
            self.sp = unsafe { self.sp.sub(argc_ty.as_ref().size()) };

            /* Step 8.2: Align stack pointer */
            let alignment = STACK_ALIGNMENT;
            let reminder = (self.sp as usize) % alignment;
            self.sp = unsafe { self.sp.sub(reminder) };
            log::trace!("Address of argc of main: {}", stringify_address!(self.sp));

            /* Step 8.3: Save pointer to argc */
            let argc_ptr = self.sp;

            /* Step 8.4: Write argc */
            let argc_constant = constant::Constant::Integer {
                ty: argc_ty.clone(),
                value: args.len() as isize,
            };
            let argc_constant = constant::ConstantRef::new(argc_constant);
            let mut argc_value = value::Value::from(argc_constant);
            match &mut argc_value {
                value::Value::Int8Value(value) => value.ptr = argc_ptr.cast(),
                value::Value::Int16Value(value) => value.ptr = argc_ptr.cast(),
                value::Value::Int32Value(value) => value.ptr = argc_ptr.cast(),
                value::Value::Int64Value(value) => value.ptr = argc_ptr.cast(),
                _ => panic!("Unexpected non-integer value for argc!"),
            };
            self.write_value(&argc_value);

            /*
             * Step 9: Push return address
             */

            /* Step 9.1: Allocate stack memory */
            self.sp = unsafe { self.sp.sub(size_of::<*mut u8>()) };

            /* Step 9.2: Align stack pointer */
            let alignment = STACK_ALIGNMENT;
            let reminder = (self.sp as usize) % alignment;
            self.sp = unsafe { self.sp.sub(reminder) };

            /* Step 9.3: Write return address */
            self.write_raw_value(self.pc as *mut u8, self.sp.cast());
            log::trace!(
                "Return address of main function: {}",
                stringify_address!(self.sp)
            );

            /*
             * Step 10: Push and update frame pointer address
             */

            /* Step 10.1: Allocate stack memory */
            self.sp = unsafe { self.sp.sub(size_of::<*mut u8>()) };

            /* Step 10.2: Align stack pointer */
            let alignment = STACK_ALIGNMENT;
            let reminder = (self.sp as usize) % alignment;
            self.sp = unsafe { self.sp.sub(reminder) };

            /* Step 10.3: Write frame pointer */
            self.write_raw_value(self.fp as *mut u8, self.sp.cast());

            /* Step 10.4: Update frame pointer */
            self.fp = self.sp;
            log::trace!(
                "Frame pointer of main function: {}",
                stringify_address!(self.fp)
            );

            /*
             * Step 11: Align current stack pointer
             */
            let stack_frame = self.stack_frames.get(&function).unwrap();
            let alignment = stack_frame.alignment();
            let reminder = (self.sp as usize) % alignment;
            self.sp = unsafe { self.sp.sub(reminder) };

            /*
             * Step 12: Allocate new stack frame
             */
            self.sp = unsafe { self.sp.sub(stack_frame.size()) };

            /*
             * Step 13: Jump to main function
             */
            self.pc = function.as_ref().instructions.first().unwrap().get_pc();
            while self.pc != POISON_PILL_PC {
                if let Err(error) = self.interpret_next_instruction() {
                    log::error!(
                        "Unable to execute next instruction (PC: {}): {}",
                        stringify_address!(self.pc),
                        error
                    );
                    return Err(error);
                };
            }

            /*
             * Step 14: Get return value
             */
            self.read_value(&mut ret_value);
            match ret_value {
                value::Value::Int8Value(value) => return Ok(value.val as u8),
                value::Value::Int16Value(value) => return Ok(value.val as u8),
                value::Value::Int32Value(value) => return Ok(value.val as u8),
                value::Value::Int64Value(value) => return Ok(value.val as u8),
                _ => panic!("Return type of main must be a integer value!"),
            }
        } else {
            todo!("TODO: Implement handeling of non-standard main entry-function!");
        }
    }

    /// Interpret next instruction.
    ///
    /// Interpret the next instruction as specified by the current `self.pc`.
    fn interpret_next_instruction(&mut self) -> Result<(), error::JitError> {
        /* Step 1: Fetch next instruction */
        let instruction = match self.bitcode.instructions.get(self.pc) {
            Some(instruction) => instruction.clone(),
            None => {
                let error = error::JitError::InvalidPC;
                log::error!(
                    "Unable to fetch next instruction (PC: {}): {}",
                    stringify_address!(self.pc),
                    error
                );
                return Err(error);
            }
        };

        log::info!("Executing: {}", instruction);

        /* Step 2: Execute instruction */
        let result = match &*instruction.as_ref() {
            bitcode_instruction::Instruction::Alloca(instr) => self.interpret_alloca(instr),
            bitcode_instruction::Instruction::Store(instr) => self.interpret_store(instr),
            bitcode_instruction::Instruction::Load(instr) => self.interpret_load(instr),
            bitcode_instruction::Instruction::Ret(instr) => self.interpret_ret(instr),
            bitcode_instruction::Instruction::Call(instr) => self.interpret_call(instr),
            bitcode_instruction::Instruction::DebugLoc(instr) => self.interpret_debug_loc(instr),
            bitcode_instruction::Instruction::ICmp(instr) => self.interpret_icmp(instr),
            bitcode_instruction::Instruction::Br(instr) => self.interpret_br(instr),
            bitcode_instruction::Instruction::BinOp(instr) => self.interpret_bin_op(instr),
            bitcode_instruction::Instruction::CastOp(instr) => self.interpret_cast_op(instr),
            bitcode_instruction::Instruction::Gep(instr) => {
                todo!("TODO: interpret_gep({})", instr)
            }
        };

        return result;
    }

    /// Lookup function for given program counter
    ///
    /// * `pc`: Program counter
    pub(in crate::interpreter) fn lookup_function(
        &self,
        pc: usize,
    ) -> Option<function::FunctionRef> {
        match self
            .functions
            .binary_search_by(|f| f.as_ref().instructions.first().unwrap().get_pc().cmp(&pc))
        {
            Ok(idx) => Some(self.functions[idx].clone()),
            Err(idx) => {
                /* No suitable function found */
                if idx == 0 {
                    return None;
                }

                /* Look up PC referes to another instruction of the function */
                let function_candidate = &self.functions[idx - 1];
                if idx
                    < function_candidate
                        .as_ref()
                        .instructions
                        .first()
                        .unwrap()
                        .get_pc()
                        + function_candidate.as_ref().instructions.len()
                {
                    return Some(function_candidate.clone());
                }

                /* No matching function found */
                return None;
            }
        }
    }

    /// Read raw value from data/stack memory.
    ///
    /// * `ptr`: Source pointer.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    pub(in crate::interpreter) fn read_raw_value<T>(&self, ptr: *const T) -> T {
        let size = size_of::<T>();
        let alignment = size_of::<T>();

        /* Check alignment */
        if ptr.align_offset(alignment) != 0 {
            log::warn!(
                "Potential unaligned memory access! Pointer: {}, Type: {}",
                stringify_address! {ptr},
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
            "Potential out-of-bounds read:\nptr: {},\nstack: {} - {},\ndata: {} - {}",
            stringify_address!(ptr),
            stringify_address!(stack_start),
            stringify_address!(stack_end),
            stringify_address!(data_start),
            stringify_address!(data_end)
        );
    }

    /// Read value from data/stack memory.
    ///
    /// * `value`: Value abstraction.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    pub(in crate::interpreter) fn read_value(&self, value: &mut value::Value) {
        log::trace!("Reading {}", stringify_address!(value.as_ptr()));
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
    pub(in crate::interpreter) fn write_raw_value<T>(&self, t: T, ptr: *mut T) {
        let size = size_of::<T>();
        let alignment = size_of::<T>();

        /* Check alignment */
        if ptr.align_offset(alignment) != 0 {
            log::warn!(
                "Potential unaligned memory access! Pointer: {}, Type: {}",
                stringify_address!(ptr),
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
        } else {
            panic!(
                "Potential out-of-bounds write:\nptr: {},\nstack: {} - {},\ndata: {} - {}",
                stringify_address!(ptr),
                stringify_address!(stack_start),
                stringify_address!(stack_end),
                stringify_address!(data_start),
                stringify_address!(data_end)
            );
        }
    }

    /// Write value to data/stack memory.
    ///
    /// * `value`: Value abstraction.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    pub(in crate::interpreter) fn write_value(&self, value: &value::Value) {
        log::trace!("Writing {}", value);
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

    /// Write raw value to data/stack memory.
    ///
    /// * `t`: Source value.
    /// * `ptr`: Destination pointer.
    ///
    /// # Panics
    /// If the access is performed out-of-bounds (outside stack/data memory), this function will
    /// panic!
    pub(in crate::interpreter) fn memcpy(&self, dst: *mut u8, src: *const u8, size: usize) {
        /* Check bounds */
        let dst_start = dst;
        let dst_end = unsafe { dst_start.add(size) };

        let src_start: *mut u8 = src.cast_mut();
        let src_end = unsafe { src_start.add(size) };

        let stack_start = self.stack_mem.0;
        let stack_end = unsafe { stack_start.add(self.stack_mem.1.size()) };

        let data_start = self.data_mem.0;
        let data_end = unsafe { data_start.add(self.data_mem.1.size()).cast::<u8>() };

        let mut dst_valid = false;
        dst_valid |= stack_start <= dst_start
            && dst_start < stack_end
            && stack_start < dst_end
            && dst_end <= stack_end;
        dst_valid |= data_start <= dst_start
            && dst_start < data_end
            && data_start < dst_end
            && dst_end <= data_end;

        let mut src_valid = false;
        src_valid |= stack_start <= src_start
            && src_start < stack_end
            && stack_start < src_end
            && src_end <= stack_end;
        src_valid |= data_start <= src_start
            && src_start < data_end
            && data_start < src_end
            && src_end <= data_end;

        if !dst_valid {
            panic!(
                "Potential out-of-bounds read:\nptr-range: {} - {},\nstack: {} - {},\ndata: {} - {}",
                stringify_address!(src_start),
                stringify_address!(src_end),
                stringify_address!(stack_start),
                stringify_address!(stack_end),
                stringify_address!(data_start),
                stringify_address!(data_end)
            );
        }

        if !src_valid {
            panic!(
                "Potential out-of-bounds read:\nptr-range: {} - {},\nstack: {} - {},\ndata: {} - {}",
                stringify_address!(src_start),
                stringify_address!(src_end),
                stringify_address!(stack_start),
                stringify_address!(stack_end),
                stringify_address!(data_start),
                stringify_address!(data_end)
            );
        }

        unsafe { copy(src, dst, size) };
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
