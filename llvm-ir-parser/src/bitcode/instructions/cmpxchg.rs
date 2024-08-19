//! Compare & Exchange instruction.
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::r#type::Typed;

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::parser;
use core::fmt::Display;

use crate::bitcode::operand;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// CompareExchange instruction.
///
/// The `cmpxchg` instruction is used to atomically modify memory. It loads a value in memory and compares it to a given value. If they are equal, it tries to store a new value into the memory.
///
/// # Syntax
/// ```llvm
/// cmpxchg [weak] [volatile] ptr <pointer>, <ty> <cmp>, <ty> <new> [syncscope("<target-scope>")] <success ordering> <failure ordering>[, align <alignment>] ; yields  { ty, i1 }
/// ```
///
/// See [`cmpxchg` Instruction](https://llvm.org/docs/LangRef.html#cmpxchg-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct CompareExchange {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Source operand.
    pub src_operand: operand::Operand,
    /// Destination operand.
    pub dst_operand: operand::Operand,
    /// Expected value.
    pub expected_value: operand::Operand,
    /// Next value.
    pub next_value: operand::Operand,

    /// Volatile flag.
    pub volatile: bool,
    /// Weak flag.
    pub weak: bool,

    /// Sync scope ID.
    pub ssid: parser::codes::opcode::SyncScope,
    /// Atomic ordering (in case of success).
    pub success_ordering: parser::codes::opcode::AtomicOrderingCode,
    /// Atomic ordering (in case of failure).
    pub failure_ordering: parser::codes::opcode::AtomicOrderingCode,

    /// Alignment.
    pub alignment: usize,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl CompareExchange {
    /// Create new `cmpxchg` instruction.
    pub fn new(
        src_operand: operand::Operand,
        dst_operand: operand::Operand,
        expected_value: operand::Operand,
        next_value: operand::Operand,
        volatile: bool,
        weak: bool,
        ssid: parser::codes::opcode::SyncScope,
        success_ordering: parser::codes::opcode::AtomicOrderingCode,
        failure_ordering: parser::codes::opcode::AtomicOrderingCode,
        alignment: usize,
    ) -> Self {
        Self {
            pc: 0,
            src_operand,
            dst_operand,
            expected_value,
            next_value,
            volatile,
            weak,
            ssid,
            success_ordering,
            failure_ordering,
            alignment,
            debug_info: None,
        }
    }
}

impl ProgramCounter for CompareExchange {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for CompareExchange {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for CompareExchange {
    fn is_atomic(&self) -> bool {
        true
    }
}

impl BinaryInstruction for CompareExchange {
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

impl TerminatorInstruction for CompareExchange {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for CompareExchange {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::Operand {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for CompareExchange {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for CompareExchange {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = cmpxchg ", self.dst_operand)?;

        if self.weak {
            write!(f, "weak ")?;
        }

        if self.volatile {
            write!(f, "volatile ")?;
        }

        write!(f, "ptr {}, ", self.src_operand)?;
        write!(
            f,
            "{} {}, ",
            self.expected_value.typed(),
            self.expected_value
        )?;
        write!(f, "{} {} ", self.next_value.typed(), self.next_value)?;
        write!(f, "syncscope(\"{}\") ", self.ssid)?;
        write!(f, "{} ", self.success_ordering)?;
        write!(f, "{}, ", self.failure_ordering)?;
        write!(f, "align {}", self.alignment)?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
