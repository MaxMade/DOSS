//! (Internal) (V)Select instruction.

use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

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
    pub condition: operand::OperandInternalRef,

    /// Destination operand
    pub dst_operand: operand::OperandInternalRef,

    /// Source operand (in case of `dest_operand` evaluates to true).
    pub true_operand: operand::OperandInternalRef,

    /// Source operand (in case of `dest_operand` evaluates to false).
    pub false_operand: operand::OperandInternalRef,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl Select {
    /// Create new `select` instruction.
    pub fn new(
        condition: operand::OperandInternalRef,
        dst_operand: operand::OperandInternalRef,
        true_operand: operand::OperandInternalRef,
        false_operand: operand::OperandInternalRef,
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

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for Select {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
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

    fn get_left_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }

    fn get_right_operand(&self) -> operand::OperandInternalRef {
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

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for Select {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        return self.dst_operand.clone();
    }
}

impl Display for Select {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = select {} {}, {} {}, {} {}",
            self.dst_operand,
            self.condition.as_ref().typed(),
            self.condition,
            self.true_operand.as_ref().typed(),
            self.true_operand,
            self.false_operand.as_ref().typed(),
            self.false_operand
        )?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<Select> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `select` record within `FUNCTION` block.
    ///
    /// * `record`: Unabbreviated record.
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Select>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Operand 0: True operand */
        let true_operand = match record.operands.get(0) {
            Some(true_operand) => *true_operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!(
                    "Unable to parse true operand of select instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let true_operand = match self.get_or_create_operand_rev(true_operand.try_into().unwrap()) {
            Some(constant) => constant,
            None => {
                let error = error::ParserError::UnknownOperand;
                log::error!(
                    "Unable to parse true oeprand of select instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Operand 1: False operand */
        let false_operand = match record.operands.get(1) {
            Some(false_operand) => *false_operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!(
                    "Unable to parse false operand of select instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let false_operand = match self.get_or_create_operand_rev(false_operand.try_into().unwrap())
        {
            Some(constant) => constant,
            None => {
                let error = error::ParserError::UnknownOperand;
                log::error!(
                    "Unable to parse false oeprand of select instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Operand 2: Condition operand */
        let condition_operand = match record.operands.get(2) {
            Some(condition_operand) => *condition_operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::warn!(
                    "Unable to parse condition operand of select instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let condition_operand =
            match self.get_or_create_operand_rev(condition_operand.try_into().unwrap()) {
                Some(constant) => constant,
                None => {
                    let error = error::ParserError::UnknownOperand;
                    log::error!(
                        "Unable to parse condition oeprand of select instruction: {}",
                        error
                    );
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

        /* Allocate new (destination) local variable */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of load: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let dst_operand = match function
            .as_mut()
            .alloc_local_variable(true_operand.as_ref().typed())
        {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of icmp: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let dst_operand = self.add_operand(dst_operand);

        let select = instruction::Instruction::Select(Select {
            pc: self.allocate_pc(),
            condition: condition_operand,
            dst_operand,
            true_operand,
            false_operand,
            debug_info: None,
        });
        log::debug!("{}", select);

        let select = instruction::InstructionInternalRef::new(select);
        bitcode.instructions.push(select.clone());
        function.as_mut().add_instruction(select);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
