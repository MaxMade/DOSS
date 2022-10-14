use crate::bitcode::function;
use crate::bitcode::instruction::ProgramCounter;
use crate::bitcode::r#type::Typed;

use crate::bitcode::bitcode;
use crate::bitcode::r#type as ty;
use crate::bitcode::value;
use crate::error;

use std::os::raw::c_char;
use std::os::raw::c_int;

/// Poison pill programm counter.
///
/// The `POISON_PILL_PC` will mark the returning from the entry function.
const POISON_PILL_PC: usize = usize::MAX;

/// LLVM IR Interpreter
pub struct Interpreter {
    /// Parsed LLVM bitcode.
    bitcode: bitcode::Bitcode,

    /// Program counter.
    pc: usize,

    /// Interpretion stack.
    stack: Vec<value::ValueRef>,

    /// Unwinding (function) stack.
    unwindin_stack: Vec<function::FunctionRef>,
}

impl Interpreter {
    /// Create a new LLVM IR interpreter.
    ///
    /// * `bitcode`: Parsed LLVM bitcode
    pub fn new(bitcode: bitcode::Bitcode) -> Self {
        Self {
            bitcode,
            pc: 0,
            stack: Vec::new(),
            unwindin_stack: Vec::new(),
        }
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
            /* Prepare parameters of main */
            let argv = Self::prepare_argv(args.iter().cloned().collect());
            let argc = Self::prepare_argc(args.len());

            /* Sanity check: Signature should be i<n> main(i<n>, i<m>**) */
            let got_argc = match function.as_ref().parameters.get(0) {
                Some(argc) => argc.clone(),
                None => {
                    let error = error::JitError::InvalidEntryFunction;
                    log::error!("Unable to interpret main function: {}", error);
                    return Err(error);
                }
            };

            let got_argv = match function.as_ref().parameters.get(1) {
                Some(argv) => argv.clone(),
                None => {
                    let error = error::JitError::InvalidEntryFunction;
                    log::error!("Unable to interpret main function: {}", error);
                    return Err(error);
                }
            };

            if argc.as_ref().typed() != got_argc.typed()
                || argv.as_ref().typed() != got_argv.typed()
            {
                let error = error::JitError::InvalidEntryFunction;
                log::error!("Unable to interpret main function: {}", error);
                return Err(error);
            }

            self.stack.push(argv);
            self.stack.push(argc);
        } else {
            if function.as_ref().parameters.len() != 0 {
                let error = error::JitError::InvalidEntryFunction;
                log::error!("Unable to interpret {} function: {}", function, error);
                return Err(error);
            }
        }
        /* Push fake return address */
        self.stack.push(value::ValueRef::new(value::Value::PC {
            value: POISON_PILL_PC,
        }));

        /* Allocate stack initial stack frame */
        self.stack.extend(function.as_ref().parameters.iter().map(|e| value::ValueRef::new(value::Value::Uninitialized { ty: e.typed() })));

        /* Push function onto unwinding stack */
        self.unwindin_stack.push(function.clone());

        /* Prepare initial programm counter */
        self.pc = match function.as_ref().instructions.first() {
            Some(instr) => instr.get_pc(),
            None => {
                let error = error::JitError::InvalidEntryFunction;
                log::error!(
                    "Unable to fetch first instruction of entry function: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Start interpreting */
        while self.pc != POISON_PILL_PC {
            if let Err(error) = self.interpret_next_instruction() {
                if let Some(instr) = self.bitcode.instructions.get(self.pc) {
                    log::error!(
                        "Unable to interpret instruction \"{}\" (at logical PC: 0x{:064}): {}",
                        instr,
                        self.pc,
                        error
                    );
                    return Err(error);
                } else {
                    log::error!(
                        "Unable to interpret unknown instruction (at logical PC: 0x{:064}): {}",
                        self.pc,
                        error
                    );
                    return Err(error);
                }
            }
        }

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
            crate::bitcode::instruction::Instruction::Store(_) => todo!("TODO: Implement store instruction"),
            crate::bitcode::instruction::Instruction::Load(_) => todo!("TODO: Implement load instruction"),
            crate::bitcode::instruction::Instruction::Ret(_) => todo!("TODO: Implement ret instruction"),
            crate::bitcode::instruction::Instruction::Call(_) => todo!("TODO: Implement call instruction"),
        };

        /* Increment program counter */
        self.pc += 1;

        return Ok(());
    }

    /// Prepare `argc` as `i<n> noundef %0`.
    ///
    /// * `args_len`: Length of `args`.
    fn prepare_argc(args_len: usize) -> value::ValueRef {
        /* Prepare type: i<n> */
        let ty = ty::Type::Integer {
            width: c_int::BITS.try_into().unwrap(),
        };
        let ty = ty::TypeRef::new(ty);

        /* Prepare value */
        let argc = value::Value::Integer {
            ty: ty.clone(),
            value: args_len as isize,
        };

        value::ValueRef::new(argc)
    }

    /// Prepare `argv` as `i<m>** noundef %1`.
    ///
    /// * `args`: Rusty `args`.
    fn prepare_argv(args: Vec<String>) -> value::ValueRef {
        /* Prepare static types */
        let ty_char = ty::Type::Integer {
            width: c_char::BITS as usize,
        };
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

        /* Prepare character arrays */
        let mut character_arrays = Vec::new();
        for arg in &args {
            let mut values = Vec::new();
            /* Create characters */
            for character in arg.chars() {
                let value = value::Value::Integer {
                    ty: ty_char.clone(),
                    value: character as isize,
                };
                values.push(value::ValueRef::new(value));
            }
            /* Append trailing '\0' */
            let value = value::Value::Integer {
                ty: ty_char.clone(),
                value: 0,
            };
            values.push(value::ValueRef::new(value));

            /* Create character array */
            let ty_character_array = ty::Type::Array {
                len: arg.len() + 1,
                ty: ty_char.clone(),
            };
            let ty_character_array = ty::TypeRef::new(ty_character_array);
            let character_array = value::Value::Array {
                ty: ty_character_array,
                values,
            };

            /* Append character_array to character_arrays */
            character_arrays.push(value::ValueRef::new(character_array));
        }

        /* Prepare array of pointers to character array */
        let ptr_array_ty = ty::Type::Array {
            len: character_arrays.len() + 1,
            ty: ty_char_ptr.clone(),
        };
        let ptr_array_ty = ty::TypeRef::new(ptr_array_ty);
        let mut pointers_array = Vec::new();
        for character_array in character_arrays.iter().cloned() {
            let pointer = value::Value::Pointer {
                ty: ty_char_ptr.clone(),
                value: Some(character_array),
            };
            pointers_array.push(value::ValueRef::new(pointer));
        }
        /* Append NULL pointer */
        let pointer = value::Value::Pointer {
            ty: ty_char_ptr.clone(),
            value: None,
        };
        pointers_array.push(value::ValueRef::new(pointer));
        let ptr_array = value::Value::Array {
            ty: ptr_array_ty,
            values: pointers_array,
        };
        let ptr_array = value::ValueRef::new(ptr_array);

        /* Prepare pointer to pointer of arrays */
        let argv = value::Value::Pointer {
            ty: ty_char_ptr_ptr.clone(),
            value: Some(ptr_array),
        };

        value::ValueRef::new(argv)
    }
}
