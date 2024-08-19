//! BinOp instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::program_counter::ProgramCounter;
use crate::bitcode::r#type::Typed;

use core::fmt::Display;

use crate::bitcode::operand;
use crate::bitcode::program_counter;
use crate::parser::codes;

/// BinOp instruction.
///
/// Binary operators are used to do most of the computation in a program.
/// They require two operands of the same type, execute an operation on them, and produce a single value.
///
/// See [Binary Operations](https://llvm.org/docs/LangRef.html#binary-operations).
#[derive(Debug, PartialEq, Eq)]
pub struct BinOp {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Destination operand.
    pub dst_operand: operand::Operand,
    /// Left source operand.
    pub left_src_operand: operand::Operand,
    /// Right source operand.
    pub right_src_operand: operand::Operand,
    /// Opcode.
    pub opcode: codes::opcode::BinaryOpcode,
    /// Signal error upon signed overflow.
    pub poison_signed_overflow: bool,
    /// Signal error upon unsigned overflow.
    pub poison_unsigned_overflow: bool,
    /// Signal error upon non-exect match.
    pub poison_non_exact: bool,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl BinOp {
    /// Create new `binop` instruction.
    ///
    /// # Example
    ///
    /// ```
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    /// use llvm_ir_parser::bitcode::instructions::bin_op::BinOp;
    /// use llvm_ir_parser::bitcode::operand::Operand;
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    /// use llvm_ir_parser::parser::codes::opcode::BinaryOpcode;
    ///
    /// /* Add type definitions */
    /// let ty_i32 = TypeRef::new(Type::Integer { width: 32 });
    ///
    /// /* Define left source operand
    ///  *
    ///  * For the sake of simplicity, the initialization of the local variable is omitted!
    ///  * Instead, a suitable `alloca`,`store` and `load` sequence should be used!
    ///  */
    /// let local_var_left_src = LocalVariableRef::new(LocalVariable::new(0, ty_i32.clone()).unwrap());
    /// let operand_left_src = Operand::LocalVariable(local_var_left_src);
    ///
    /// /* Define right source operand
    ///  *
    ///  * For the sake of simplicity, the initialization of the local variable is omitted!
    ///  * Instead, a suitable `alloca`,`store` and `load` sequence should be used!
    ///  */
    /// let local_var_right_src = LocalVariableRef::new(LocalVariable::new(0, ty_i32.clone()).unwrap());
    /// let operand_right_src = Operand::LocalVariable(local_var_right_src);
    ///
    /// /* Define destination source operand
    ///  */
    /// let local_var_dst = LocalVariableRef::new(LocalVariable::new(0, ty_i32.clone()).unwrap());
    /// let operand_dst = Operand::LocalVariable(local_var_dst);
    ///
    /// let bin_op_add = BinOp::new(operand_dst, operand_left_src, operand_right_src,
    ///     BinaryOpcode::Add, false, false, false);
    /// ```
    ///
    /// # Panics
    /// This function will panic, if the types of the left source operand, right source operand and
    /// destination operand will not match!
    pub fn new(
        dst_operand: operand::Operand,
        left_src_operand: operand::Operand,
        right_src_operand: operand::Operand,
        opcode: codes::opcode::BinaryOpcode,
        poison_signed_overflow: bool,
        poison_unsigned_overflow: bool,
        poison_non_exact: bool,
    ) -> Self {
        assert!(&*dst_operand.typed().as_ref() == &*right_src_operand.typed().as_ref());
        assert!(&*dst_operand.typed().as_ref() == &*right_src_operand.typed().as_ref());

        Self {
            pc: 0,
            dst_operand,
            left_src_operand,
            right_src_operand,
            opcode,
            poison_signed_overflow,
            poison_unsigned_overflow,
            poison_non_exact,
            debug_info: None,
        }
    }
}

impl ProgramCounter for BinOp {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for BinOp {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for BinOp {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for BinOp {
    fn is_binary(&self) -> bool {
        true
    }

    fn get_left_operand(&self) -> operand::Operand {
        self.left_src_operand.clone()
    }

    fn get_right_operand(&self) -> operand::Operand {
        self.right_src_operand.clone()
    }
}

impl UnaryInstruction for BinOp {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl TerminatorInstruction for BinOp {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl HasDestinationOperand for BinOp {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for BinOp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.dst_operand)?;
        write!(f, " = {}", self.opcode)?;
        if self.poison_unsigned_overflow {
            write!(f, " nuw")?;
        }
        if self.poison_signed_overflow {
            write!(f, " nsw")?;
        }
        if self.poison_non_exact {
            write!(f, " exact")?;
        }
        write!(f, " {}", self.dst_operand.typed())?;
        write!(f, " {}", self.left_src_operand)?;
        write!(f, ", {}", self.right_src_operand)?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
