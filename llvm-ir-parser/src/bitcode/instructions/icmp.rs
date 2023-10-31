//! ICmp instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::program_counter::ProgramCounter;
use crate::bitcode::r#type::Typed;

use core::fmt::Display;

use crate::bitcode::operand;

use crate::bitcode::program_counter;
use crate::parser::codes;

/// ICmp instruction.
///
/// The ‘icmp’ instruction returns a boolean value or a vector of boolean values based on comparison of its two integer, integer vector, pointer, or pointer vector operands.
///
/// # Syntax
///
/// ```llvm
/// <result> = icmp <cond> <ty> <op1>, <op2>
/// ```
///
/// See [`icmp` Instruction](https://llvm.org/docs/LangRef.html#icmp-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct ICmp {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Destination operand.
    pub dst_operand: operand::OperandRef,
    /// Left source operand.
    pub left_src_operand: operand::OperandRef,
    /// Right source operand.
    pub right_src_operand: operand::OperandRef,
    /// Comparision kind.
    pub kind: codes::opcode::CmpPredicateCodes,
}

impl ICmp {
    /// Create new `icmp` instruction.
    pub fn new(
        dst_operand: operand::OperandRef,
        left_src_operand: operand::OperandRef,
        right_src_operand: operand::OperandRef,
        kind: codes::opcode::CmpPredicateCodes,
    ) -> Self {
        Self {
            pc: 0,
            dst_operand,
            left_src_operand,
            right_src_operand,
            kind,
        }
    }
}

impl ProgramCounter for ICmp {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl AtomicInstruction for ICmp {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for ICmp {
    fn is_binary(&self) -> bool {
        true
    }

    fn get_left_operand(&self) -> operand::OperandRef {
        self.left_src_operand.clone()
    }

    fn get_right_operand(&self) -> operand::OperandRef {
        self.right_src_operand.clone()
    }
}

impl TerminatorInstruction for ICmp {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for ICmp {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl HasDestinationOperand for ICmp {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandRef {
        self.dst_operand.clone()
    }
}

impl Display for ICmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = icmp {} {} {}, {}",
            self.dst_operand,
            self.kind,
            self.left_src_operand.as_ref().typed(),
            self.left_src_operand,
            self.right_src_operand
        )
    }
}
