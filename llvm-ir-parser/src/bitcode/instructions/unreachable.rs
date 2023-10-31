//! Unreachable instruction

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::program_counter::ProgramCounter;

use core::fmt::Display;

use crate::bitcode::operand;
use crate::bitcode::program_counter;

/// Unreachable instruction.
///
/// The 'unreachable' instruction has no defined semantics. This instruction is used to inform the
/// optimizer that a particular portion of the code is not reachable. This can be used to indicate
/// that the code after a no-return function cannot be reached, and other facts.
///
/// # Syntax
/// ```llvm
/// unreachable
/// ```
///
/// See [`unreachable` Instruction](https://llvm.org/docs/LangRef.html#unreachable-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Unreachable {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
}

impl Unreachable {
    /// Create new `unreachable` instruction.
    pub fn new() -> Self {
        Self { pc: 0 }
    }
}

impl ProgramCounter for Unreachable {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl AtomicInstruction for Unreachable {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Unreachable {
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

impl TerminatorInstruction for Unreachable {
    fn is_terminator(&self) -> bool {
        true
    }
}

impl UnaryInstruction for Unreachable {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl HasDestinationOperand for Unreachable {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl Display for Unreachable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "unreachable")
    }
}
