use crate::bitcode::attribute;
use crate::bitcode::bitcode;
use crate::bitcode::local_variable;
use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::value;
use crate::error;

use std::os::raw::c_char;
use std::os::raw::c_int;

/// LLVM IR Interpreter
pub struct Interpreter {
    /// Parsed LLVM bitcode
    bitcode: bitcode::Bitcode,
}

impl Interpreter {
    /// Create a new LLVM IR interpreter.
    ///
    /// * `bitcode`: Parsed LLVM bitcode
    pub fn new(bitcode: bitcode::Bitcode) -> Self {
        Self { bitcode }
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
        if entry_fn.eq("main") {
            /* Prepare parameters of main */
            let _argc = Self::prepare_argc(args.len());
        }

        todo!(
            "TODO: Implement Interpreter::interpret(\"{}\", {})",
            entry_fn,
            args.join(" ")
        );
    }

    /// Prepare `argc` as `i32 noundef %0`.
    ///
    /// * `args_len`: Length of `args`.
    fn prepare_argc(args_len: usize) -> operand::Operand {
        /* Prepare type: i32 */
        let ty = ty::Type::Integer {
            width: c_int::BITS.try_into().unwrap(),
        };
        let ty = ty::TypeRef::new(ty);

        /* Prepare value */
        let value = args_len as isize;
        let value = value::Value::Integer {
            ty: ty.clone(),
            value: value as isize,
        };

        /* Prepare local variable */
        let mut argc = local_variable::LocalVariable::new(0, ty.clone()).unwrap();

        /* Set value of local variable */
        argc.value = value::ValueRef::new(value);

        /* Set attribute */
        argc.attributes.push(attribute::Attribute::NoUndef);

        /* Make operand out of local variable */
        let argc = local_variable::LocalVariableRef::new(argc);
        let argc = operand::Operand::LocalVariable(argc);

        argc
    }

    /// Prepare `argv` as `i8** noundef %1`.
    ///
    /// * `args`: Rusty `args`.
    fn prepare_argv(args: Vec<String>) -> Vec<operand::Operand> {
        /* Prepare type: i8** */
        let ty = ty::Type::Integer {
            width: c_char::BITS.try_into().unwrap(),
        };
        let ty = ty::TypeRef::new(ty);
        let ty = ty::Type::Pointer { ty, addr_space: 0 };
        let ty = ty::TypeRef::new(ty);
        let ty = ty::Type::Pointer { ty, addr_space: 0 };
        let ty = ty::TypeRef::new(ty);

        /* Prepare value */
        todo!()
    }
}
