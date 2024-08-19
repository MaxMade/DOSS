//! AtomicStore instruction.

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

/// Atomic Store Instruction.
///
/// The `store atomic` instruction is used to atomically write memory.
///
/// # Syntax
/// ```llvm
/// store atomic [volatile] <ty> <value>, ptr <pointer> [syncscope("<target-scope>")] <ordering>, align <alignment> [, !invariant.group !<empty_node>] ; yields void
/// ```
///
/// See [`store` Instruction](https://llvm.org/docs/LangRef.html#store-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct AtomicStore {
    /// ** program counter.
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

impl AtomicStore {
    /// Create new `store atomic` instruction.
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

impl ProgramCounter for AtomicStore {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for AtomicStore {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for AtomicStore {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for AtomicStore {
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

impl TerminatorInstruction for AtomicStore {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for AtomicStore {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl HasDestinationOperand for AtomicStore {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for AtomicStore {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "store atomic ")?;

        if self.volatile {
            write!(f, "volatile ")?;
        }

        write!(
            f,
            "{} {}, ptr {} ",
            self.src_operand.typed(),
            self.src_operand,
            self.dst_operand
        )?;

        write!(f, "syncscope(\"{}\") ", self.ssid)?;
        write!(f, "{}, ", self.ordering)?;
        write!(f, "align {}", self.alignment)?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
