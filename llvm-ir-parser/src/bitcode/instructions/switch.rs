//! Switch instruction.

use crate::bitcode::instructions::instruction::AtomicInstruction;
use crate::bitcode::instructions::instruction::BinaryInstruction;
use crate::bitcode::instructions::instruction::HasDestinationOperand;
use crate::bitcode::instructions::instruction::TerminatorInstruction;
use crate::bitcode::instructions::instruction::UnaryInstruction;
use crate::bitcode::program_counter::ProgramCounter;
use crate::bitcode::r#type::Typed;

use alloc::vec::Vec;
use core::fmt::Display;

use crate::bitcode::basic_block;
use crate::bitcode::operand;
use crate::bitcode::program_counter;

/// Switch instruction
///
/// The 'switch' instruction uses three parameters: an integer comparison value 'value', a default
/// 'label' destination, and an array of pairs of comparison value constants and 'label's. The
/// table is not allowed to contain duplicate constant entries.
///
/// # Syntax
///
/// ```llvm
/// switch <intty> <value>, label <defaultdest> [ <intty> <val>, label <dest> ... ]
/// ```
///
/// See [`switch` Instruction](https://llvm.org/docs/LangRef.html#switch-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Switch {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Condition variable.
    pub condition: operand::OperandRef,

    /// Compare values.
    pub values: Vec<operand::OperandRef>,

    /// Default label addressed as BasicBlockID.
    pub default_label: basic_block::BasicBlockID,

    /// Non-default labels addressed as BasicBlockID.
    pub labels: Vec<basic_block::BasicBlockID>,

    /// Default destination target using relative addressing based on the ProgramCounter.
    pub default_label_dst: program_counter::PC,
    /// Non-default destination targets using relative addressing based on the ProgramCounter.
    pub labels_dst: Vec<program_counter::PCOffset>,
}

impl Switch {
    /// Create new `switch` instruction.
    pub fn new(
        condition: operand::OperandRef,
        values: Vec<operand::OperandRef>,
        default_label: basic_block::BasicBlockID,
        labels: Vec<basic_block::BasicBlockID>,
        default_label_dst: program_counter::PC,
        labels_dst: Vec<program_counter::PCOffset>,
    ) -> Self {
        Self {
            pc: 0,
            condition,
            values,
            default_label,
            labels,
            default_label_dst,
            labels_dst,
        }
    }
}

impl ProgramCounter for Switch {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }
}

impl AtomicInstruction for Switch {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Switch {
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

impl TerminatorInstruction for Switch {
    fn is_terminator(&self) -> bool {
        true
    }
}

impl UnaryInstruction for Switch {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandRef {
        panic!()
    }
}

impl HasDestinationOperand for Switch {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandRef {
        panic!();
    }
}

impl Display for Switch {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        writeln!(
            f,
            "switch {} {}, label %{} [",
            self.condition.as_ref().typed(),
            self.condition,
            self.default_label
        )?;
        assert!(self.values.len() == self.labels.len());
        for (value, label) in self.values.iter().zip(self.labels.iter()) {
            writeln!(
                f,
                "      {} {}, label %{}",
                value.as_ref().typed(),
                value,
                label
            )?;
        }
        write!(f, "    ]")
    }
}
