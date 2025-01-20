//! AtomicFence instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::parser::codes::opcode;
use core::fmt::Display;

use crate::bitcode::operand;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Atomic Fence Instruction.
///
/// The ‘fence’ instruction is used to introduce happens-before edges between operations.
///
/// # Syntax
/// ```llvm
/// fence [syncscope("<target-scope>")] <ordering>  ; yields void
/// ```
///
/// See [`fence` Instruction](https://llvm.org/docs/LangRef.html#fence-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct AtomicFence {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Sync scope ID.
    pub ssid: opcode::SyncScope,
    /// Atomic ordering.
    pub ordering: opcode::AtomicOrderingCode,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl AtomicFence {
    /// Create new `load` instruction.
    pub fn new(
        ssid: opcode::SyncScope,
        ordering: opcode::AtomicOrderingCode,
    ) -> Self {
        Self {
            pc: 0,
            ssid,
            ordering,
            debug_info: None,
        }
    }
}

impl ProgramCounter for AtomicFence {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for AtomicFence {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for AtomicFence {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for AtomicFence {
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

impl TerminatorInstruction for AtomicFence {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for AtomicFence {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl HasDestinationOperand for AtomicFence {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl Display for AtomicFence {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "fence ")?;

        write!(f, "syncscope(\"{}\") ", self.ssid)?;
        write!(f, "{}", self.ordering)?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
