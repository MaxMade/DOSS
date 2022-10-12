use crate::bitcode::attribute;
use crate::bitcode::bitcode;
use crate::bitcode::local_variable;
use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::value;
use crate::error;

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
            let _argv = Self::prepare_argv(args.iter().cloned().collect());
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
    fn prepare_argv(args: Vec<String>) -> operand::Operand {
        /* Prepare static types */
        let ty_i8 = ty::Type::Integer { width: 8 };
        let ty_i8 = ty::TypeRef::new(ty_i8);

        let ty_i8_ptr = ty::Type::Pointer {
            ty: ty_i8.clone(),
            addr_space: 0,
        };
        let ty_i8_ptr = ty::TypeRef::new(ty_i8_ptr);

        let ty_i8_ptr_ptr = ty::Type::Pointer {
            ty: ty_i8_ptr.clone(),
            addr_space: 0,
        };
        let ty_i8_ptr_ptr = ty::TypeRef::new(ty_i8_ptr_ptr);

        /* Prepare character arrays */
        let mut character_arrays = Vec::new();
        for arg in &args {
            let mut values = Vec::new();
            /* Create characters */
            for character in arg.chars() {
                let value = value::Value::Integer {
                    ty: ty_i8.clone(),
                    value: character as isize,
                };
                values.push(value::ValueRef::new(value));
            }
            /* Append trailing '\0' */
            let value = value::Value::Integer {
                ty: ty_i8.clone(),
                value: 0,
            };
            values.push(value::ValueRef::new(value));

            /* Create character array */
            let ty_character_array = ty::Type::Array {
                len: arg.len() + 1,
                ty: ty_i8.clone(),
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
            ty: ty_i8_ptr.clone(),
        };
        let ptr_array_ty = ty::TypeRef::new(ptr_array_ty);
        let mut pointers_array = Vec::new();
        for character_array in character_arrays.iter().cloned() {
            let pointer = value::Value::Pointer {
                ty: ty_i8_ptr.clone(),
                value: Some(character_array),
            };
            pointers_array.push(value::ValueRef::new(pointer));
        }
        /* Append NULL pointer */
        let pointer = value::Value::Pointer {
            ty: ty_i8_ptr.clone(),
            value: None,
        };
        pointers_array.push(value::ValueRef::new(pointer));
        let ptr_array = value::Value::Array {
            ty: ptr_array_ty,
            values: pointers_array,
        };
        let ptr_array = value::ValueRef::new(ptr_array);

        /* Prepare pointer to pointer of arrays */
        let ptr_ptr_array = value::Value::Pointer {
            ty: ty_i8_ptr_ptr.clone(),
            value: Some(ptr_array),
        };

        /* Prepare local variable */
        let mut argv = local_variable::LocalVariable::new(1, ty_i8_ptr_ptr.clone()).unwrap();

        /* Set value of local variable */
        argv.value = value::ValueRef::new(ptr_ptr_array);

        /* Set attribute */
        argv.attributes.push(attribute::Attribute::NoUndef);

        /* Make operand out of local variable */
        let argv = local_variable::LocalVariableRef::new(argv);
        let argv = operand::Operand::LocalVariable(argv);

        argv
    }
}
