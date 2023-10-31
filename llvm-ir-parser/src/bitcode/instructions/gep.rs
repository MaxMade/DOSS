//! getelementptr instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::r#type::Typed;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Display;

use crate::bitcode::operand;
use crate::bitcode::r#type as ty;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Gep instruction.
///
/// The `getelementptr` instruction is used to get the address of a subelement of an aggregate data structure.
/// It performs address calculation only and does not access memory.
/// The instruction can also be used to calculate a vector of such addresses.
///
/// # Syntax
/// ```llvm
/// <result> = getelementptr <ty>, ptr <ptrval>{, [inrange] <ty> <idx>}*
/// <result> = getelementptr inbounds <ty>, ptr <ptrval>{, [inrange] <ty> <idx>}*
/// <result> = getelementptr <ty>, <N x ptr> <ptrval>, [inrange] <vector index type> <idx>
/// ```
///
/// See [`getelementptr` Instruction](https://llvm.org/docs/LangRef.html#getelementptr-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Gep {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Inbounds flag.
    pub in_bounds: bool,
    /// Underlying type.
    pub base_ty: ty::TypeRef,
    /// Source operand.
    pub src_operand: operand::OperandRef,
    /// Destination operand.
    pub dst_operand: operand::OperandRef,
    /// Offsets.
    pub offsets: Vec<operand::OperandRef>,
}

impl Gep {
    /// Create new `getelementptr` instruction.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    /// use llvm_ir_parser::bitcode::instructions::gep::Gep;
    /// use llvm_ir_parser::bitcode::operand::{Operand,OperandRef};
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    ///
    /// /* Add type definitions */
    /// let ty_i32 = TypeRef::new(Type::Integer { width: 32 });
    /// let ty_ptr = TypeRef::new(Type::OpaquePointer { addr_space: 0 });
    /// let ty_struct = TypeRef::new(Type::Struct {
    ///     name: Some("struct.test".to_string()),
    ///     packed: false,
    ///     tys: vec![ty_i32.clone(), ty_i32.clone()]
    /// });
    ///
    /// /* Define source operand
    ///
    ///  * For the sake of simplicity, the initialization of the local variable is omitted!
    ///  * Instead, a suitable `alloca`,`store` and `load` sequence should be used!
    ///  */
    /// let local_var_src = LocalVariableRef::new(LocalVariable::new(0, ty_ptr.clone()).unwrap());
    /// let operand_src = OperandRef::new(Operand::LocalVariable(local_var_src));
    ///
    /// /* Define destination operand */
    /// let local_var_dst = LocalVariableRef::new(LocalVariable::new(1, ty_ptr.clone()).unwrap());
    /// let operand_dst = OperandRef::new(Operand::LocalVariable(local_var_dst));
    ///
    /// /* Define offsets */
    /// let const_offset_0 = ConstantRef::new(Constant::Integer {
    ///     ty: ty_i32.clone(),
    ///     value: 0
    /// });
    /// let operand_offset_0 =
    ///     OperandRef::new(Operand::Constant(const_offset_0.clone()));
    ///
    /// let const_offset_1 = ConstantRef::new(Constant::Integer {
    ///     ty: ty_i32.clone(),
    ///     value: 1
    /// });
    /// let operand_offset_1 =
    ///     OperandRef::new(Operand::Constant(const_offset_1.clone()));
    ///
    /// let gep = Gep::new(
    ///     true,
    ///     ty_struct,
    ///     operand_src,
    ///     operand_dst, vec![operand_offset_0, operand_offset_1]
    /// );
    ///
    /// assert!(
    ///     format!("{}", gep) ==
    ///         "%1 = getelementptr inbounds %struct.test, ptr %0, i32 0, i32 1"
    /// );
    /// ```
    pub fn new(
        in_bounds: bool,
        base_ty: ty::TypeRef,
        src_operand: operand::OperandRef,
        dst_operand: operand::OperandRef,
        offsets: Vec<operand::OperandRef>,
    ) -> Self {
        Self {
            pc: 0,
            in_bounds,
            base_ty,
            src_operand,
            dst_operand,
            offsets,
        }
    }
}

impl ProgramCounter for Gep {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl AtomicInstruction for Gep {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Gep {
    fn is_binary(&self) -> bool {
        false
    }

    fn get_left_operand(&self) -> operand::OperandRef {
        panic!()
    }

    fn get_right_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl TerminatorInstruction for Gep {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Gep {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::OperandRef {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for Gep {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandRef {
        self.dst_operand.clone()
    }
}

impl Display for Gep {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = getelementptr", self.dst_operand)?;
        if self.in_bounds {
            write!(f, " inbounds")?;
        }

        /* XXX: Most of the time, the type of a global variable is interpreted as a pointer,
         * however here the actual type must be used. */
        match &*self.src_operand.as_ref() {
            operand::Operand::GlobalVariable(_) => {
                if let ty::Type::Pointer { ty, addr_space: _ } = &*self.base_ty.as_ref() {
                    write!(f, " {}", ty)?;
                } else {
                    write!(f, " {}", self.base_ty)?;
                }
            }
            _ => {
                write!(f, " {}", self.base_ty)?;
            }
        }
        write!(
            f,
            ", {} {}",
            self.src_operand.as_ref().typed(),
            self.src_operand
        )?;

        write!(
            f,
            ", {}",
            self.offsets
                .iter()
                .map(|e| alloc::fmt::format(core::format_args!("{} {}", e.as_ref().typed(), e)))
                .collect::<Vec<String>>()
                .join(", ")
        )
    }
}
