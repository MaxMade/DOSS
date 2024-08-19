//! Extract a Value instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::r#type::Typed;
use alloc::vec::Vec;
use core::fmt::Display;

use crate::bitcode::operand;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// extractvalue instruction.
///
/// The `extractvalue` instruction extracts the value of a member field from an aggregate value.
///
/// # Syntax
/// ```llvm
/// <result> = extractvalue <aggregate type> <val>, <idx>{, <idx>}*
/// ```
///
/// See [`extractvalue` Instruction](https://llvm.org/docs/LangRef.html#extractvalue-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct ExtractValue {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Source operand.
    pub src_operand: operand::Operand,
    /// Destination operand.
    pub dst_operand: operand::Operand,
    /// Offsets.
    pub indices: Vec<usize>,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl ExtractValue {
    /// Create new `extractvalue` instruction.
    pub fn new(
        src_operand: operand::Operand,
        dst_operand: operand::Operand,
        indices: Vec<usize>,
    ) -> Self {
        Self {
            pc: 0,
            src_operand,
            dst_operand,
            indices,
            debug_info: None,
        }
    }
}

impl ProgramCounter for ExtractValue {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for ExtractValue {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for ExtractValue {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for ExtractValue {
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

impl TerminatorInstruction for ExtractValue {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for ExtractValue {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::Operand {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for ExtractValue {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for ExtractValue {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = extractvalue {} {},",
            self.dst_operand,
            self.src_operand.typed(),
            self.src_operand
        )?;

        for (i, index) in self.indices.iter().enumerate() {
            write!(f, " {}", index)?;
            if i < self.indices.len() - 1 {
                write!(f, ",")?;
            }
        }

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
