//! (Internal) Switch instruction.

use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use alloc::vec::Vec;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::basic_block;
use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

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
    pub condition: operand::OperandInternalRef,

    /// Compare values.
    pub values: Vec<operand::OperandInternalRef>,

    /// Default label addressed as BasicBlockID.
    pub default_label: basic_block::BasicBlockID,

    /// Non-default labels addressed as BasicBlockID.
    pub labels: Vec<basic_block::BasicBlockID>,

    /// Default destination target using relative addressing based on the ProgramCounter.
    pub default_label_dst: program_counter::PC,
    /// Non-default destination targets using relative addressing based on the ProgramCounter.
    pub labels_dst: Vec<program_counter::PCOffset>,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl Switch {
    /// Create new `switch` instruction.
    pub fn new(
        condition: operand::OperandInternalRef,
        values: Vec<operand::OperandInternalRef>,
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
            debug_info: None,
        }
    }
}

impl ProgramCounter for Switch {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for Switch {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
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

    fn get_left_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }

    fn get_right_operand(&self) -> operand::OperandInternalRef {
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

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for Switch {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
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
        write!(f, "    ]")?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<Switch> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `switch` record within `FUNCTION` block.
    ///
    /// * `record`: Unabbreviated record.
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Switch>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Operand 0: Operand type */
        let operand_ty = match record.operands.get(0) {
            Some(operand_ty) => *operand_ty,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!(
                    "Unable to parse operand type of switch instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let _operand_ty = match self.get_type(&mut bitcode, operand_ty) {
            Some(operand_ty) => operand_ty,
            None => {
                let error = error::ParserError::UnknownType;
                log::warn!(
                    "Unable to parse operand type of switch instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Operand 1: Condition operand */
        let condition = match record.operands.get(1) {
            Some(condition) => *condition,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!("Unable to parse condition of switch instruction: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let condition = match self.get_or_create_operand_rev(condition.try_into().unwrap()) {
            Some(constant) => constant,
            None => {
                let error = error::ParserError::UnknownOperand;
                log::error!("Unable to parse condition of switch instruction: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Operand 2: Default label */
        let default_label = match record.operands.get(2) {
            Some(default_label) => *default_label,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to parse default label of switch instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Remaining Operands: Pair of value and label */
        let mut values = Vec::new();
        let mut labels = Vec::new();
        let mut operands = record.operands[3..].iter();
        while let (Some(value), Some(label)) = (operands.next(), operands.next()) {
            let value = self.get_or_create_operand(*value);
            values.push(value);
            labels.push(*label);
        }

        let default_label_dst = 0usize;
        let labels_dst = (0..labels.len())
            .into_iter()
            .map(|i| isize::try_from(i).unwrap())
            .collect();

        let switch = instruction::Instruction::Switch(Switch {
            pc: self.allocate_pc(),
            condition,
            values,
            default_label,
            labels,
            default_label_dst,
            labels_dst,
            debug_info: None,
        });
        log::debug!("{}", switch);

        /* Get function */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function,
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to identify surrounding function of switch: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let switch = instruction::InstructionInternalRef::new(switch);
        bitcode.instructions.push(switch.clone());
        function.as_mut().add_instruction(switch);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
