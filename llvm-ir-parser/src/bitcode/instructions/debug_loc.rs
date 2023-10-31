//! Debug Location instruction.
use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::operand;
use alloc::string::String;
use core::fmt::Display;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Debug location instruction instruction
///
/// The `debugLoc` instruction is used to indicate a debugging location.
#[derive(Debug, PartialEq, Eq)]
pub struct DebugLoc {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Source code line.
    pub line: usize,
    /// Source code column.
    pub col: Option<usize>,
    /// File name.
    pub file: String,
    /// Directory name.
    pub directory: String,
}

impl DebugLoc {
    /// Create new `debuglco` instruction.
    pub fn new(line: usize, col: Option<usize>, file: String, directory: String) -> Self {
        Self {
            pc: 0,
            line,
            col,
            file,
            directory,
        }
    }
}

impl ProgramCounter for DebugLoc {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl AtomicInstruction for DebugLoc {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for DebugLoc {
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

impl TerminatorInstruction for DebugLoc {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for DebugLoc {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl HasDestinationOperand for DebugLoc {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl Display for DebugLoc {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(col) = self.col {
            return write!(
                f,
                "debugLoc {}, {}, \"{}\", \"{}\"",
                self.line, col, self.file, self.directory
            );
        }
        return write!(
            f,
            "debugLoc {}, \"{}\", \"{}\"",
            self.line, self.file, self.directory
        );
    }
}
