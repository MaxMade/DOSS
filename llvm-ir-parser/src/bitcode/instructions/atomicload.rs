//! AtomicLoad instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::r#type::Typed;
use crate::parser::codes::opcode;
use core::fmt::Display;

use crate::bitcode::operand;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Atomic AtomicLoad Instruction.
///
/// The `load atomic` instruction is used to atomically read memory.
///
/// # Syntax
/// ```llvm
/// <result> = load atomic [volatile] <ty>, ptr <pointer> [syncscope("<target-scope>")] <ordering>, align <alignment> [, !invariant.group !<empty_node>]
/// ```
///
/// See [`load` Instruction](https://llvm.org/docs/LangRef.html#load-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct AtomicLoad {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Destination operand.
    pub dst_operand: operand::Operand,
    /// Source operand.
    pub src_operand: operand::Operand,

    /// Volatile flag.
    pub volatile: bool,

    /// Sync scope ID.
    pub ssid: opcode::SyncScope,
    /// Atomic ordering.
    pub ordering: opcode::AtomicOrderingCode,
    /// Alignment.
    pub alignment: usize,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl AtomicLoad {
    /// Create new `load` instruction.
    pub fn new(
        dst_operand: operand::Operand,
        src_operand: operand::Operand,
        volatile: bool,
        ssid: opcode::SyncScope,
        ordering: opcode::AtomicOrderingCode,
        alignment: usize,
    ) -> Self {
        Self {
            pc: 0,
            dst_operand,
            src_operand,
            alignment,
            volatile,
            ssid,
            ordering,
            debug_info: None,
        }
    }
}

impl ProgramCounter for AtomicLoad {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for AtomicLoad {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for AtomicLoad {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for AtomicLoad {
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

impl TerminatorInstruction for AtomicLoad {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for AtomicLoad {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl HasDestinationOperand for AtomicLoad {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for AtomicLoad {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = load atomic ", self.dst_operand)?;

        if self.volatile {
            write!(f, " volatile ")?;
        }

        write!(f, "{}, ", self.dst_operand.typed())?;
        write!(f, "ptr {}", self.src_operand)?;
        write!(f, " syncscope(\"{}\") ", self.ssid)?;
        write!(f, " {}", self.ordering)?;
        write!(f, ", align {}", self.alignment)?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
