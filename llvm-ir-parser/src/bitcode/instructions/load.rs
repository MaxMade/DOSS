//! Load instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::r#type::Typed;
use core::fmt::Display;

use crate::bitcode::operand;

use crate::bitcode::program_counter;
use crate::bitcode::program_counter::ProgramCounter;

/// Load instruction.
///
/// The `load` instruction is used to read from memory.
///
/// # Syntax
///
/// ```llvm
/// <result> = load [volatile] <ty>, ptr <pointer>[, align <alignment>][, !nontemporal !<nontemp_node>][, !invariant.load !<empty_node>][, !invariant.group !<empty_node>][, !nonnull !<empty_node>][, !dereferenceable !<deref_bytes_node>][, !dereferenceable_or_null !<deref_bytes_node>][, !align !<align_node>][, !noundef !<empty_node>]
/// <result> = load atomic [volatile] <ty>, ptr <pointer> [syncscope("<target-scope>")] <ordering>, align <alignment> [, !invariant.group !<empty_node>]
/// ```
///
/// See [`load` Instruction](https://llvm.org/docs/LangRef.html#load-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Load {
    /// ** program counter.
    pub(crate) pc: program_counter::PC,
    /// Destination operand.
    pub dst_operand: operand::OperandRef,
    /// Source operand.
    pub src_operand: operand::OperandRef,
    /// Required alignment of source operand.
    pub alignment: usize,
    /// Volatile flag.
    pub volatile: bool,
}

impl Load {
    /// Create new `load` instruction.
    pub fn new(
        dst_operand: operand::OperandRef,
        src_operand: operand::OperandRef,
        alignment: usize,
        volatile: bool,
    ) -> Self {
        Self {
            pc: 0,
            dst_operand,
            src_operand,
            alignment,
            volatile,
        }
    }
}

impl ProgramCounter for Load {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl AtomicInstruction for Load {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Load {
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

impl TerminatorInstruction for Load {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Load {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl HasDestinationOperand for Load {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandRef {
        self.dst_operand.clone()
    }
}

impl Display for Load {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = load", self.dst_operand)?;
        if self.volatile {
            write!(f, " volatile")?;
        }
        write!(
            f,
            " {}, {} {}, align {}",
            self.dst_operand.as_ref().typed(),
            self.src_operand.as_ref().typed(),
            self.src_operand,
            self.alignment
        )
    }
}
