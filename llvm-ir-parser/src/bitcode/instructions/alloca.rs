//! Alloca instruction.

use core::fmt::Display;

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::r#type::Typed;

use crate::bitcode::constant;
use crate::bitcode::operand;
use crate::bitcode::r#type as ty;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Alloca instruction.
///
/// The `alloca` instruction allocates memory on the stack frame of the current function, which will be automatically freed upon exiting.
/// If the address space is not explicitly specified, the object is allocated in the address space described by the module-global [datalayout](crate::internal_bitcode::blocks::module::Module) string.
///
/// # Syntax
/// ```llvm
/// <result> = alloca [inalloca] <type> [, <ty> <NumElements>] [, align <alignment>] [, addrspace(<num>)]`
/// ```
/// See [`alloca` Instruction](https://llvm.org/docs/LangRef.html#alloca-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Alloca {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Allocated type.
    pub ty: ty::TypeRef,
    /// Destination operand.
    pub dst_operand: operand::Operand,
    /// Source operand.
    pub src_operand: operand::Operand,
    /// Required alignment of destination operand.
    pub alignment: usize,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl Alloca {
    /// Create new `alloca` instruction.
    ///
    /// # Examples
    ///
    /// ```
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    /// use llvm_ir_parser::bitcode::instructions::alloca::Alloca;
    /// use llvm_ir_parser::bitcode::operand::Operand;
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    ///
    /// /* Add type definitions */
    /// let ty_i32 = TypeRef::new(Type::Integer { width: 32 });
    /// let ty_ptr = TypeRef::new(Type::OpaquePointer { addr_space: 0 });
    ///
    /// /* Define source operand */
    /// let const_src = ConstantRef::new(Constant::Integer {
    ///     ty: ty_i32.clone(),
    ///     value: 1
    /// });
    /// let operand_src =
    ///     Operand::Constant(const_src.clone());
    ///
    /// /* Define destination operand */
    /// let local_var_dst = LocalVariableRef::new(LocalVariable::new(0, ty_ptr).unwrap());
    /// let operand_dst = Operand::LocalVariable(local_var_dst);
    ///
    /// let alloca = Alloca::new(ty_i32.clone(), operand_dst, operand_src,
    /// ty_i32.as_ref().alignment());
    /// ```
    ///
    /// # Panics
    /// The type of the destination pointer, must be
    /// [`OpaquePointer`](crate::internal_bitcode::blocks::type::Type::OpaquePointer). Otherwise, this
    /// function will panic!
    pub fn new(
        ty: ty::TypeRef,
        dst_operand: operand::Operand,
        src_operand: operand::Operand,
        alignment: usize,
    ) -> Self {
        assert!(
            &*dst_operand.typed().as_ref() == &ty::Type::OpaquePointer { addr_space: 0 },
            "Destination type must be an opaque pointer!"
        );

        Self {
            pc: 0,
            ty,
            dst_operand,
            src_operand,
            alignment,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Alloca {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for Alloca {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Alloca {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Alloca {
    fn is_binary(&self) -> bool {
        false
    }

    fn get_left_operand(&self) -> operand::Operand {
        panic!()
    }

    fn get_right_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl TerminatorInstruction for Alloca {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Alloca {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl HasDestinationOperand for Alloca {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for Alloca {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        /* Try to evaluate source operand */
        let src_operand_value = match &self.src_operand {
            operand::Operand::Constant(constant) => match &*constant.as_ref() {
                constant::Constant::Integer { value, .. } => Some(*value),
                _ => panic!("Source operand must be constant integer value!"),
            },
            _ => None,
        };

        /* Use short format */
        if let Some(value) = src_operand_value {
            if value == 1 {
                write!(
                    f,
                    "{} = alloca {}, align {}",
                    self.dst_operand, self.ty, self.alignment
                )?;

                if let Some(debug_info) = &self.debug_info {
                    write!(f, ", !dbg {}", debug_info.id().unwrap())?;
                }

                return Ok(());
            }
        }

        /* Use fallback format */
        write!(
            f,
            "{} = alloca {}, {}, align {}",
            self.dst_operand, self.ty, self.src_operand, self.alignment
        )?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
