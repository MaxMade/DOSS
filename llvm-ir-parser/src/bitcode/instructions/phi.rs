//! Phi instruction.

use crate::bitcode::basic_block;
use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::operand;
use crate::bitcode::r#type::Typed;

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Display;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Phi instruction
///
/// The `phi` instruction is used to implement the φ node in the SSA graph representing the function.
///
/// # Syntax
/// ```llvm
/// <result> = phi [fast-math-flags] <ty> [ <val0>, <label0>], ...
/// ```
///
/// See [`phi` Instruction](https://llvm.org/docs/LangRef.html#phi-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Phi {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Destination operand.
    pub dst_operand: operand::Operand,

    /// Source operands.
    pub src_operands: Vec<(basic_block::BasicBlockID, operand::Operand)>,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl Phi {
    /// Create new `phi` instruction.
    pub fn new(
        dst_operand: operand::Operand,
        src_operands: Vec<(basic_block::BasicBlockID, operand::Operand)>,
    ) -> Self {
        Self {
            pc: 0,
            dst_operand,
            src_operands,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Phi {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for Phi {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Phi {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Phi {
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

impl TerminatorInstruction for Phi {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Phi {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl HasDestinationOperand for Phi {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        self.dst_operand.clone()
    }
}

impl Display for Phi {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = phi {} {}",
            self.dst_operand,
            self.dst_operand.typed(),
            self.src_operands
                .iter()
                .map(
                    |(basic_block_id, src_operand)| alloc::fmt::format(core::format_args!(
                        "[{}, %{}]",
                        src_operand,
                        basic_block_id
                    ))
                )
                .collect::<Vec<String>>()
                .join(", ")
        )?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
