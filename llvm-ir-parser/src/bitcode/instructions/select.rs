//! (V)Select instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::metadata::DebugInformation;
use crate::bitcode::metadata::MetadataRef;
use crate::bitcode::program_counter::ProgramCounter;
use crate::bitcode::r#type::Typed;

use core::fmt::Display;

use crate::bitcode::operand;
use crate::bitcode::program_counter;

/// (V)Select instruction
///
/// The 'select' instruction is used to choose one value based on a condition, without IR-level branching.
///
/// # Syntax
///
/// ```llvm
/// <result> = select [fast-math flags] selty <cond>, <ty> <val1>, <ty> <val2>
/// ```
///
/// See [`select` Instruction](https://llvm.org/docs/LangRef.html#select-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Select {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Condition variable.
    pub condition: operand::Operand,

    /// Destination operand
    pub dst_operand: operand::Operand,

    /// Source operand (in case of `dest_operand` evaluates to true).
    pub true_operand: operand::Operand,

    /// Source operand (in case of `dest_operand` evaluates to false).
    pub false_operand: operand::Operand,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataRef>,
}

impl Select {
    /// Create new `select` instruction.
    pub fn new(
        condition: operand::Operand,
        dst_operand: operand::Operand,
        true_operand: operand::Operand,
        false_operand: operand::Operand,
    ) -> Self {
        Self {
            pc: 0,
            condition,
            dst_operand,
            true_operand,
            false_operand,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Select {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl DebugInformation for Select {
    fn get_debug_info(&self) -> Option<MetadataRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Select {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Select {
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

impl TerminatorInstruction for Select {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Select {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::Operand {
        panic!()
    }
}

impl HasDestinationOperand for Select {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::Operand {
        return self.dst_operand.clone();
    }
}

impl Display for Select {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = select {} {}, {} {}, {} {}",
            self.dst_operand,
            self.condition.typed(),
            self.condition,
            self.true_operand.typed(),
            self.true_operand,
            self.false_operand.typed(),
            self.false_operand
        )?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, ", !dbg {}", debug_info.id().unwrap())?;
        }

        return Ok(());
    }
}
