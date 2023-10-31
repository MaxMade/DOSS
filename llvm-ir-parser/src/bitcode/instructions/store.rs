//! Store instruction.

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

/// Store instruction
///
/// The `store` instruction is used to write to memory.
///
/// # Syntax
///
/// ```llvm
/// store [volatile] <ty> <value>, ptr <pointer>[, align <alignment>][, !nontemporal !<nontemp_node>][, !invariant.group !<empty_node>]                ; yields void
/// store atomic [volatile] <ty> <value>, ptr <pointer> [syncscope("<target-scope>")] <ordering>, align <alignment> [, !invariant.group !<empty_node>] ; yields void
/// ```
///
/// See [`store` Instruction](https://llvm.org/docs/LangRef.html#store-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Store {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Destination operand.
    pub dst_operand: operand::OperandRef,
    /// Source operand.
    pub src_operand: operand::OperandRef,
    /// Required alignemnt for destination operand.
    pub alignment: usize,
    /// Volatile flag.
    pub volatile: bool,
}

impl ProgramCounter for Store {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl Store {
    /// Create new `store` instruction.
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

impl AtomicInstruction for Store {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Store {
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

impl TerminatorInstruction for Store {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for Store {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl HasDestinationOperand for Store {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandRef {
        panic!();
    }
}

impl Display for Store {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "store")?;
        if self.volatile {
            write!(f, " volatile")?;
        }
        write!(
            f,
            " {} {}, {} {}, align {}",
            self.src_operand.as_ref().typed(),
            self.src_operand,
            self.dst_operand.as_ref().typed(),
            self.dst_operand,
            self.alignment
        )
    }
}
