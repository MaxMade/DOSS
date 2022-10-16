#![allow(dead_code)]
#![allow(unused)]

// use crate::bitcode::instruction::ProgramCounter;
// use crate::bitcode::r#type::Typed;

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
use std::collections::HashMap;
use std::mem;
use std::mem::align_of;
use std::mem::size_of;

/// Poison pill programm counter.
///
/// The `POISON_PILL_PC` will mark the returning from the entry function.
const POISON_PILL_PC: usize = usize::MAX;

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
        /* Get required memory layout for stack */
        let stack_layout = Layout::from_size_align(stack_size, align_of::<*mut u8>()).unwrap();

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

        /* Get required memory layout for data */
        let mut data_size = 0usize;
        let mut data_alignment = 1usize;
        for (i, global_var) in bitcode.global_variables.iter().enumerate() {
            /* Get alignment and size of global variables */
            let global_var_size = global_var.as_ref().size();
            let global_var_alignment = global_var.as_ref().alignment();

            /* Consider alignment requirements */
            if i == 0 {
                data_alignment = global_var_alignment;
            } else {
                let rem = (data_alignment + data_size) % global_var_alignment;
                if rem != 0 {
                    data_size += global_var_alignment - rem;
                }
            }

            /* Allocate actual size */
            data_size += global_var_size;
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
        for global_var in bitcode.global_variables.iter() {
            /* Get alignment and size of global variables */
            let global_var_size = global_var.as_ref().size();
            let global_var_alignment = global_var.as_ref().alignment();

            /* Consider alignment requirements */
            let new_drag_data_ptr = {
                let rem = (drag_data_ptr as usize) % global_var_alignment;
                let count = match rem != 0 {
                    true => global_var_alignment - rem,
                    false => 0,
                };
                unsafe { drag_data_ptr.add(count) }
            };

            /* Calculate total size */
            let total_size = unsafe { new_drag_data_ptr.offset_from(drag_data_ptr) as usize };

            let global_var_value = value::Value {
                ptr: new_drag_data_ptr,
                size: total_size,
                ty: global_var.as_ref().ty.clone(),
            };
            global_var_values.insert(global_var.clone(), global_var_value);

            /* Allocate actual size */
            unsafe { drag_data_ptr = drag_data_ptr.add(global_var_size) };
            assert!(drag_data_ptr >= data_mem.0);
            assert!(drag_data_ptr < unsafe { data_mem.0.add(data_mem.1.size()) });
        }
        assert_eq!(drag_data_ptr, unsafe { data.add(data_size) });

        /* Initialize global variable */
        for global_var in &bitcode.global_variables {
            todo!("TODO: Initialize global variable: {}!", global_var);
        }

        Ok(Self {
            bitcode,
            pc: 0,
            sp,
            stack_mem,
            data_mem,
            local_var_values: Vec::new(),
            global_var_values,
            unwinding_stack: Vec::new(),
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

        if entry_fn.eq("main") {
            /* Get type of argc */
            let argc_operand = match function.as_ref().parameters.get(0) {
                Some(argc) => argc.clone(),
                None => {
                    let error = error::JitError::InvalidEntryFunction;
                    log::error!("Unable to interpret main function: {}", error);
                    return Err(error);
                }
            };
            let argc_type = argc_operand.as_ref().ty.clone();
            match *argc_type.as_ref() {
                ty::Type::Integer { width: _ } => { /* Nothing to do here */ }
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::warn!("Unable to prepare argc for main function: {}", error);
                    return Err(error);
                }
            }

            /* Get type of argv */
            let argv_operand = match function.as_ref().parameters.get(1) {
                Some(argv) => argv.clone(),
                None => {
                    let error = error::JitError::InvalidEntryFunction;
                    log::error!("Unable to interpret main function: {}", error);
                    return Err(error);
                }
            };
            let argv_type = argv_operand.as_ref().ty.clone();
            match &*argv_type.as_ref() {
                ty::Type::Pointer { ty, addr_space: _ } => {
                    match &*ty.as_ref() {
                        ty::Type::Pointer { ty, addr_space: _ } => {
                            match *ty.as_ref() {
                                ty::Type::Integer { width: _ } => { /* Nothing to do here */ }
                                _ => {
                                    let error = error::JitError::NonCompatibleType;
                                    log::warn!(
                                        "Unable to prepare argc for main function: {}",
                                        error
                                    );
                                    return Err(error);
                                }
                            }
                        }
                        _ => {
                            let error = error::JitError::NonCompatibleType;
                            log::warn!("Unable to prepare argv for main function: {}", error);
                            return Err(error);
                        }
                    }
                }
                _ => {
                    let error = error::JitError::NonCompatibleType;
                    log::warn!("Unable to prepare argv for main function: {}", error);
                    return Err(error);
                }
            }

            /* Prepare parameters of main */
            match self.prepare_argc(args.len(), argc_type) {
                Ok(_) => { /* Nothing to do here */ }
                Err(error) => {
                    log::error!("Unable to prepare argc for main function: {}", error);
                    return Err(error);
                }
            };
            match self.prepare_argv(args.iter().cloned().collect(), argv_type) {
                Ok(_) => { /* Nothing to do here */ }
                Err(error) => {
                    log::error!("Unable to prepare argc for main function: {}", error);
                    return Err(error);
                }
            };
        } else {
            if function.as_ref().parameters.len() != 0 {
                let error = error::JitError::InvalidEntryFunction;
                log::error!("Unable to interpret {} function: {}", function, error);
                return Err(error);
            }
        }
        // /* Push fake return address */
        // self.stack.push(value::ValueRef::new(value::Value::PC {
        //     value: POISON_PILL_PC,
        // }));

        // /* Allocate stack initial stack frame */
        // self.stack.extend(function.as_ref().parameters.iter().map(|e| value::ValueRef::new(value::Value::Uninitialized { ty: e.typed() })));

        // /* Push function onto unwinding stack */
        // self.unwindin_stack.push(function.clone());

        // /* Prepare initial programm counter */
        // self.pc = match function.as_ref().instructions.first() {
        //     Some(instr) => instr.get_pc(),
        //     None => {
        //         let error = error::JitError::InvalidEntryFunction;
        //         log::error!(
        //             "Unable to fetch first instruction of entry function: {}",
        //             error
        //         );
        //         return Err(error);
        //     }
        // };

        //         /* Start interpreting */
        //         while self.pc != POISON_PILL_PC {
        //             if let Err(error) = self.interpret_next_instruction() {
        //                 if let Some(instr) = self.bitcode.instructions.get(self.pc) {
        //                     log::error!(
        //                         "Unable to interpret instruction \"{}\" (at logical PC: 0x{:064}): {}",
        //                         instr,
        //                         self.pc,
        //                         error
        //                     );
        //                     return Err(error);
        //                 } else {
        //                     log::error!(
        //                         "Unable to interpret unknown instruction (at logical PC: 0x{:064}): {}",
        //                         self.pc,
        //                         error
        //                     );
        //                     return Err(error);
        //                 }
        //             }
        //         }

        todo!();
    }

    /// Interpret next instruction.
    ///
    /// Interpret the next instruction as specified by the current `self.pc`.
    fn interpret_next_instruction(&mut self) -> Result<(), error::JitError> {
        /* Fetch next instruction */
        let instr = match self.bitcode.instructions.get(self.pc) {
            Some(instr) => instr.clone(),
            None => {
                let error = error::JitError::InvalidPC;
                log::error!(
                    "Unable to fetch next instruction (at logical PC: 0x{:064}): {}",
                    self.pc,
                    error
                );
                return Err(error);
            }
        };

        /* Execute next instruction */
        match *instr.as_ref() {
            crate::bitcode::instruction::Instruction::Alloca(_) => {
                /* Due to optimizations, the complete stack frame is allocated at once. Therefore,
                 * the alloca instruction is implemented as a no-op */
            }
            crate::bitcode::instruction::Instruction::Store(_) => {
                todo!("TODO: Implement store instruction")
            }
            crate::bitcode::instruction::Instruction::Load(_) => {
                todo!("TODO: Implement load instruction")
            }
            crate::bitcode::instruction::Instruction::Ret(_) => {
                todo!("TODO: Implement ret instruction")
            }
            crate::bitcode::instruction::Instruction::Call(_) => {
                todo!("TODO: Implement call instruction")
            }
        };

        /* Increment program counter */
        self.pc += 1;

        return Ok(());
    }

    /// Prepare `argc` as `i<n> noundef %0`.
    ///
    /// * `args_len`: Length of `args`.
    fn prepare_argc(&mut self, args_len: usize, ty: ty::TypeRef) -> Result<(), error::JitError> {
        /* Prepare local variable */
        let argc = local_variable::LocalVariableRef::new(local_variable::LocalVariable {
            identifier: 0,
            ty: ty.clone(),
            attributes: vec![],
        });

        /* Allocate local variable on stack */
        let value = match self.allocate_local_value(argc) {
            Ok(value) => value,
            Err(error) => {
                log::warn!("Unable to allocate argc: {}", error);
                return Err(error);
            }
        };

        /* Prepare constant */
        let constant = constant::ConstantRef::new(constant::Constant::Integer {
            ty,
            value: args_len as isize,
        });

        /* Write constant to memory */
        if let Err(error) = Self::write_constant(self, constant, value) {
            log::warn!("Unable to write argc to memory: {}", error);
            return Err(error);
        }

        Ok(())
    }

    /// Prepare `argv` as `i<m>** noundef %1`.
    ///
    /// * `args`: Rusty `args`.
    fn prepare_argv(&mut self, args: Vec<String>, ty: ty::TypeRef) -> Result<(), error::JitError> {
        /* Get underlying integer type */
        let width = match &*ty.as_ref() {
            ty::Type::Pointer { ty, addr_space: _ } => match &*ty.as_ref() {
                ty::Type::Pointer { ty, addr_space: _ } => match *ty.as_ref() {
                    ty::Type::Integer { width } => width,
                    _ => panic!("argc must be of type `im**`"),
                },
                _ => panic!("argc must be of type `im**`"),
            },
            _ => panic!("argc must be of type `im**`"),
        };

        /* Prepare static types */
        let ty_char = ty::Type::Integer { width };
        let ty_char = ty::TypeRef::new(ty_char);

        let ty_char_ptr = ty::Type::Pointer {
            ty: ty_char.clone(),
            addr_space: 0,
        };
        let ty_char_ptr = ty::TypeRef::new(ty_char_ptr);

        let ty_char_ptr_ptr = ty::Type::Pointer {
            ty: ty_char_ptr.clone(),
            addr_space: 0,
        };
        let ty_char_ptr_ptr = ty::TypeRef::new(ty_char_ptr_ptr);

        /* Prepare strings */
        let mut string_values = Vec::new();
        for arg in args.iter() {
            /* Prepare type of string */
            let ty_char_array = ty::Type::Array {
                len: args.len() + 1,
                ty: ty_char.clone(),
            };
            let ty_char_array = ty::TypeRef::new(ty_char_array);

            /* Prepare string */
            let mut string_characters = Vec::new();
            for char in arg.chars() {
                let string_character = constant::Constant::Integer {
                    ty: ty_char.clone(),
                    value: char as isize,
                };
                let string_character = constant::ConstantRef::new(string_character);
                let string_character = operand::Operand::Constant(string_character);
                string_characters.push(string_character);
            }

            /* Append null byte */
            let string_character = constant::Constant::Integer {
                ty: ty_char.clone(),
                value: 0,
            };
            let string_character = constant::ConstantRef::new(string_character);
            let string_character = operand::Operand::Constant(string_character);
            string_characters.push(string_character);

            /* Prepare string as constant */
            let string = constant::Constant::Aggregate {
                ty: ty_char_array.clone(),
                values: string_characters,
            };
            let string = constant::ConstantRef::new(string);

            /* Create Pseudo-local variable */
            let local_variable = local_variable::LocalVariable::new(usize::MAX, ty_char_array);
            let local_variable = local_variable::LocalVariableRef::new(local_variable.unwrap());

            /* Allocate stack space for local variable */
            let value = match self.allocate_local_value(local_variable) {
                Ok(value) => value,
                Err(error) => {
                    log::error!(
                        "Unable to allocate stack space for command line argument: {}",
                        error
                    );
                    return Err(error);
                }
            };

            /* Write constant to memory */
            if let Err(error) = self.write_constant(string, value.clone()) {
                log::error!(
                    "Unable to write command line argument to allocated stack space: {}",
                    error
                );
                return Err(error);
            }

            string_values.push(value);
        }

        // /* Prepare character arrays */
        // let mut character_arrays = Vec::new();
        // for arg in &args {
        //     let mut values = Vec::new();
        //     /* Create characters */
        //     for character in arg.chars() {
        //         let value = value::Value::Integer {
        //             ty: ty_char.clone(),
        //             value: character as isize,
        //         };
        //         values.push(value::ValueRef::new(value));
        //     }
        //     /* Append trailing '\0' */
        //     let value = value::Value::Integer {
        //         ty: ty_char.clone(),
        //         value: 0,
        //     };
        //     values.push(value::ValueRef::new(value));

        //     /* Create character array */
        //     let ty_character_array = ty::Type::Array {
        //         len: arg.len() + 1,
        //         ty: ty_char.clone(),
        //     };
        //     let ty_character_array = ty::TypeRef::new(ty_character_array);
        //     let character_array = value::Value::Array {
        //         ty: ty_character_array,
        //         values,
        //     };

        //     /* Append character_array to character_arrays */
        //     character_arrays.push(value::ValueRef::new(character_array));
        // }

        // /* Prepare array of pointers to character array */
        // let ptr_array_ty = ty::Type::Array {
        //     len: character_arrays.len() + 1,
        //     ty: ty_char_ptr.clone(),
        // };
        // let ptr_array_ty = ty::TypeRef::new(ptr_array_ty);
        // let mut pointers_array = Vec::new();
        // for character_array in character_arrays.iter().cloned() {
        //     let pointer = value::Value::Pointer {
        //         ty: ty_char_ptr.clone(),
        //         value: Some(character_array),
        //     };
        //     pointers_array.push(value::ValueRef::new(pointer));
        // }
        // /* Append NULL pointer */
        // let pointer = value::Value::Pointer {
        //     ty: ty_char_ptr.clone(),
        //     value: None,
        // };
        // pointers_array.push(value::ValueRef::new(pointer));
        // let ptr_array = value::Value::Array {
        //     ty: ptr_array_ty,
        //     values: pointers_array,
        // };
        // let ptr_array = value::ValueRef::new(ptr_array);

        // /* Prepare pointer to pointer of arrays */
        // let argv = value::Value::Pointer {
        //     ty: ty_char_ptr_ptr.clone(),
        //     value: Some(ptr_array),
        // };

        // value::ValueRef::new(argv)
        todo!();
    }

    /// Read `bool` from `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn read_bool(value: &value::Value) -> Result<bool, error::JitError> {
        if mem::size_of::<bool>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == 1 {
                    let ptr = value.ptr as *const bool;
                    return unsafe { Ok(ptr.read()) };
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Read `u8` from `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn read_u8(value: &value::Value) -> Result<u8, error::JitError> {
        if mem::size_of::<u8>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == u8::BITS as usize {
                    let ptr = value.ptr as *const u8;
                    return unsafe { Ok(ptr.read()) };
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Read `u16` from `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn read_u16(value: &value::Value) -> Result<u16, error::JitError> {
        if mem::size_of::<u16>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == u16::BITS as usize {
                    let ptr = value.ptr as *const u16;
                    return unsafe { Ok(ptr.read()) };
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Read `u32` from `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn read_u32(value: &value::Value) -> Result<u32, error::JitError> {
        if mem::size_of::<u32>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == u32::BITS as usize {
                    let ptr = value.ptr as *const u32;
                    return unsafe { Ok(ptr.read()) };
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Read `i8` from `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn read_i8(value: &value::Value) -> Result<i8, error::JitError> {
        if mem::size_of::<i8>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == i8::BITS as usize {
                    let ptr = value.ptr as *const i8;
                    return unsafe { Ok(ptr.read()) };
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Read `i16` from `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn read_i16(value: &value::Value) -> Result<i16, error::JitError> {
        if mem::size_of::<i16>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == i16::BITS as usize {
                    let ptr = value.ptr as *const i16;
                    return unsafe { Ok(ptr.read()) };
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Read `i32` from `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn read_i32(value: &value::Value) -> Result<i32, error::JitError> {
        if mem::size_of::<i32>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == i32::BITS as usize {
                    let ptr = value.ptr as *const i32;
                    return unsafe { Ok(ptr.read()) };
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Read `i64` from `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn read_i64(value: &value::Value) -> Result<i64, error::JitError> {
        if mem::size_of::<i64>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == i64::BITS as usize {
                    let ptr = value.ptr as *const i64;
                    return unsafe { Ok(ptr.read()) };
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Write `bool` to `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn write_bool(value: &value::Value, b: bool) -> Result<(), error::JitError> {
        if mem::size_of::<bool>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == 1 {
                    let ptr = value.ptr as *mut bool;
                    unsafe {
                        ptr.write(b);
                    }
                    return Ok(());
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Write `u8` to `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn write_u8(value: &value::Value, b: u8) -> Result<(), error::JitError> {
        if mem::size_of::<u8>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == u8::BITS as usize {
                    let ptr = value.ptr as *mut u8;
                    unsafe {
                        ptr.write(b);
                    }
                    return Ok(());
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Write `u16` to `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn write_u16(value: &value::Value, b: u16) -> Result<(), error::JitError> {
        if mem::size_of::<u16>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == u16::BITS as usize {
                    let ptr = value.ptr as *mut u16;
                    unsafe {
                        ptr.write(b);
                    }
                    return Ok(());
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Write `u32` to `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn write_u32(value: &value::Value, b: u32) -> Result<(), error::JitError> {
        if mem::size_of::<u32>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == u32::BITS as usize {
                    let ptr = value.ptr as *mut u32;
                    unsafe {
                        ptr.write(b);
                    }
                    return Ok(());
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Write `u64` to `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn write_u64(value: &value::Value, b: u64) -> Result<(), error::JitError> {
        if mem::size_of::<u64>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == u64::BITS as usize {
                    let ptr = value.ptr as *mut u64;
                    unsafe {
                        ptr.write(b);
                    }
                    return Ok(());
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Write `i8` to `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn write_i8(value: &value::Value, b: i8) -> Result<(), error::JitError> {
        if mem::size_of::<i8>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == i8::BITS as usize {
                    let ptr = value.ptr as *mut i8;
                    unsafe {
                        ptr.write(b);
                    }
                    return Ok(());
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Write `i16` to `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn write_i16(value: &value::Value, b: i16) -> Result<(), error::JitError> {
        if mem::size_of::<i16>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == i16::BITS as usize {
                    let ptr = value.ptr as *mut i16;
                    unsafe {
                        ptr.write(b);
                    }
                    return Ok(());
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Write `i32` to `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn write_i32(value: &value::Value, b: i32) -> Result<(), error::JitError> {
        if mem::size_of::<i32>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == i32::BITS as usize {
                    let ptr = value.ptr as *mut i32;
                    unsafe {
                        ptr.write(b);
                    }
                    return Ok(());
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Write `i64` to `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn write_i64(value: &value::Value, b: i64) -> Result<(), error::JitError> {
        if mem::size_of::<i64>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == i64::BITS as usize {
                    let ptr = value.ptr as *mut i64;
                    unsafe {
                        ptr.write(b);
                    }
                    return Ok(());
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Read pointer from `value`
    ///
    /// This function is an *safe*-wrapper for dereferencing the underlying pointer of the `value`.
    /// Hereby, its `size` as well as the `type` will be checked.
    ///
    /// # Errors
    /// * `error::JitError::NonCompatibleType`
    fn read_pointer(value: &value::Value) -> Result<*const u8, error::JitError> {
        if mem::size_of::<*const u8>() <= value.size {
            if let ty::Type::Integer { width } = *value.ty.as_ref() {
                if width == size_of::<*const u8>() * 8 as usize {
                    let ptr = value.ptr as *const *const u8;
                    return unsafe { Ok(ptr.read()) };
                }
            }
        }

        return Err(error::JitError::NonCompatibleType);
    }

    /// Write constant to memory
    ///
    /// * `constant`: Input constant.
    /// * `value`: Destination memory value.
    ///
    /// # Panics
    /// This function will panic, if one of the following conditions is given:
    /// * `Constant::SetType` is given.
    /// * `Constant::Integer` with non-power-of-two bits is given.
    /// * `Constant::Integer` with non-integer type is given.
    fn write_constant(
        &mut self,
        constant: constant::ConstantRef,
        value: value::Value,
    ) -> Result<(), error::JitError> {
        let mem_value = value;
        match &*constant.as_ref() {
            constant::Constant::SetType { ty } => panic!("Unable to write SetType to memory!"),
            constant::Constant::Null { ty } => {
                todo!("TODO: Implement writing Constant::Null to memory")
            }
            constant::Constant::Integer { ty, value } => match &*ty.as_ref() {
                ty::Type::Integer { width } => match width {
                    1 => Self::write_bool(&mem_value, *value != 0),
                    8 => Self::write_i8(&mem_value, *value as i8),
                    16 => Self::write_i16(&mem_value, *value as i16),
                    32 => Self::write_i32(&mem_value, *value as i32),
                    64 => Self::write_i64(&mem_value, *value as i64),
                    _ => {
                        panic!("Found integer constant with {} bits!", width)
                    }
                },
                _ => panic!("Found integer constant with non-integer type!"),
            },
            constant::Constant::Float { ty, value } => {
                todo!("TODO: Implement writing Constant::Float to memory")
            }
            constant::Constant::Aggregate { ty, values } => {
                match &*ty.as_ref() {
                    ty::Type::Array { len, ty } => {
                        todo!("TODO: Implement me");
                    }
                    ty::Type::Struct { name, packed, tys } => {
                        todo!("TODO: Implement writing Constant::Aggregate (struct)!")
                    }
                    _ => panic!(
                        "Found aggregate with is neither a struct nor an array ({})",
                        ty
                    ),
                };
            }
            constant::Constant::CString { ty, value } => {
                todo!("TODO: Implement writing Constant::CString to memory")
            }
            constant::Constant::CeCast {
                opcode,
                ty,
                operand,
            } => todo!("TODO: Implement writing Constant::CeCast to memory"),
        }
    }

    fn lookup_ptr(&self, _ptr: *mut u8) -> Result<value::Value, error::JitError> {
        todo!();
    }

    fn allocate_local_value(
        &mut self,
        local_var: local_variable::LocalVariableRef,
    ) -> Result<value::Value, error::JitError> {
        let size = local_var.as_ref().size();
        let alignment = local_var.as_ref().alignment();

        /* Allocate new frame */
        let mut new_sp = unsafe { self.sp.sub(size) };
        let reminder = (new_sp as usize) % alignment;
        new_sp = unsafe { new_sp.sub(reminder) };

        /* Check resulting pointer */
        if new_sp < self.stack_mem.0
            || new_sp >= unsafe { self.stack_mem.0.add(self.stack_mem.1.size()) }
        {
            let error = error::JitError::StackOverflow;
            log::error!("Unable to allocate local value: {}", error);
            return Err(error);
        }

        /* Update stack pointer */
        let total_size = unsafe { self.sp.offset_from(new_sp) as usize };

        /* Create associated value */
        let value = value::Value {
            ptr: new_sp,
            size: total_size,
            ty: local_var.as_ref().ty.clone(),
        };

        /* Add value to values list */
        self.local_var_values.push(value.clone());

        /* Update stack pointer */
        self.sp = new_sp;

        return Ok(value);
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
