//! Ret instruction.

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

/// Ret instruction.
///
/// The `ret` instruction returns the control flow (and an optionally value) to the caller.
///
/// # Syntax
/// ```llvm
/// ret <type> <value> ; Return a value from a non-void function
/// ret void           ; Return from void function
/// ```
///
/// See [`ret` Instruction](https://llvm.org/docs/LangRef.html#ret-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Ret {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Optional return value.
    pub operand: Option<operand::OperandRef>,
}

impl Ret {
    /// Create new `ret` instruction.
    pub fn new(operand: Option<operand::OperandRef>) -> Self {
        Self { pc: 0, operand }
    }
}

impl ProgramCounter for Ret {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl AtomicInstruction for Ret {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Ret {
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

impl TerminatorInstruction for Ret {
    fn is_terminator(&self) -> bool {
        true
    }
}

impl UnaryInstruction for Ret {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl HasDestinationOperand for Ret {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl Display for Ret {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(operand) = &self.operand {
            write!(f, "ret {} {}", operand.as_ref().typed(), operand)
        } else {
            write!(f, "ret void")
        }
    }
}
