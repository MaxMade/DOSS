//! Atomic Read-Modify-Write instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::r#type::Typed;
use crate::parser;
use core::fmt::Display;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

use crate::bitcode::operand;

/// Atomic Read-Modify-Write instruction.
///
/// The `atomicrmw` instruction is used to atomically modify memory.
///
/// # Syntax
/// ```llvm
/// atomicrmw [volatile] <operation> ptr <pointer>, <ty> <value> [syncscope("<target-scope>")] <ordering>[, align <alignment>]
/// ```
///
/// See [`atomicrmw` Instruction](https://llvm.org/docs/LangRef.html#atomicrmw-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct AtomicRMW {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Source operand.
    pub src_operand: operand::Operand,
    /// Destination operand.
    pub dst_operand: operand::Operand,
    /// Opcode.
    pub opcode: parser::codes::opcode::RMWOperation,
    /// Next value.
    pub next_value: operand::Operand,

    /// Volatile flag.
    pub volatile: bool,

    /// Sync scope ID.
    pub ssid: parser::codes::opcode::SyncScope,
    /// Atomic ordering.
    pub ordering: parser::codes::opcode::AtomicOrderingCode,
    /// Alignment.
    pub alignment: usize,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl AtomicRMW {
    /// Create new `atomicrmw` instruction.
    pub fn new(
        src_operand: operand::Operand,
        dst_operand: operand::Operand,
        opcode: parser::codes::opcode::RMWOperation,
        next_value: operand::Operand,
        volatile: bool,
        ssid: parser::codes::opcode::SyncScope,
        ordering: parser::codes::opcode::AtomicOrderingCode,
        alignment: usize,
    ) -> Self {
        Self {
            pc: 0,
            src_operand,
            dst_operand,
            opcode,
            next_value,
            volatile,
            ssid,
            ordering,
            alignment,
            debug_info: None,
        }
    }
}

impl ProgramCounter for AtomicRMW {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for AtomicRMW {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for AtomicRMW {
    fn is_atomic(&self) -> bool {
        true
    }
}

impl BinaryInstruction for AtomicRMW {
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

impl TerminatorInstruction for AtomicRMW {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for AtomicRMW {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::Operand {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for AtomicRMW {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for AtomicRMW {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = atomicrmw ", self.dst_operand)?;

        if self.volatile {
            write!(f, "volatile ")?;
        }

        write!(f, "{} ", self.opcode)?;
        write!(f, "ptr {}, ", self.src_operand)?;
        write!(f, "{} {} ", self.next_value.typed(), self.next_value)?;
        write!(f, "syncscope(\"{}\") ", self.ssid)?;
        write!(f, "{}, ", self.ordering)?;
        write!(f, "align {}", self.alignment)?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
