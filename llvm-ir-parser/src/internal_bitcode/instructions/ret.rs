//! (Internal) Ret instruction.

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

/// Ret instruction.
///
/// The `ret` instruction returns the control flow (and an optionally value) to the caller.
///
/// # Syntax
/// ```llvm
/// ret <type> <value> ; Return a value from a non-void function
/// ret void           ; Return from void function
/// ```
///
/// See [`ret` Instruction](https://llvm.org/docs/LangRef.html#ret-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Ret {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Optional return value.
    pub operand: Option<operand::OperandInternalRef>,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl Ret {
    /// Create new `ret` instruction.
    pub fn new(operand: Option<operand::OperandInternalRef>) -> Self {
        Self {
            pc: 0,
            operand,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Ret {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for Ret {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Ret {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Ret {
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

impl TerminatorInstruction for Ret {
    fn is_terminator(&self) -> bool {
        true
    }
}

impl UnaryInstruction for Ret {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for Ret {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl Display for Ret {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(operand) = &self.operand {
            write!(f, "ret {} {}", operand.as_ref().typed(), operand)?;
        } else {
            write!(f, "ret void")?;
        }

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<Ret> for bitcode_reader::BitcodeReader<'a> {
    /// Process abbreviated `ret` record within `FUNCTION` block
    ///
    /// * `record`: Abbreviated record.
    ///
    /// # Errors
    /// * [UnknownType](crate::error::ParserError::UnknownType)
    /// * [UnknownOperand](crate::error::ParserError::UnknownOperand).
    /// * [NonCompatibleType](crate::error::ParserError::NonCompatibleType)
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    fn process_abbrev_record(
        &mut self,
        record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Ret>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Get surrounding function */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of ret: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Get (optional) operand */
        let operand_idx = match record.values.get(1) {
            Some(operand_idx) => operand_idx,
            None => {
                /* Found ret without any operand */
                let ret = instruction::Instruction::Ret(Ret {
                    pc: self.allocate_pc(),
                    operand: None,
                    debug_info: None,
                });
                log::debug!("{}", ret);

                /* Type compatibility check: Return type must be void */
                match *function.as_ref().ret_ty.as_ref() {
                    crate::internal_bitcode::blocks::r#type::Type::Void => { /* Nothing to do here */
                    }
                    _ => {
                        let error = error::ParserError::NonCompatibleType;
                        log::error!(
                            "Unable to process ret instruction (without operand): {}",
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }
                }

                let ret = instruction::InstructionInternalRef::new(ret);
                bitcode.instructions.push(ret.clone());
                function.as_mut().add_instruction(ret);
                self.bitcode = Some(bitcode);
                return Ok(PhantomData::default());
            }
        };
        let operand_idx = match operand_idx {
            record::AbbreviatedRecordOperand::FixedWidthOperand { value }
            | record::AbbreviatedRecordOperand::VariableWidthOperand { value } => *value,
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!("Unable to read operand of ret: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let operand = match bitcode_reader::BitcodeReader::get_or_create_operand_rev(
            self,
            operand_idx.try_into().unwrap(),
        ) {
            Some(constant) => constant,
            None => {
                let error = error::ParserError::UnknownOperand;
                log::error!("Unable to read operand of ret: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Type compatibility check: Return type must match type of operand */
        // if operand.as_ref().typed() != function.as_ref().ret_ty {
        //     let error = error::ParserError::NonCompatibleType;
        //     log::error!(
        //         "Unable to process ret instruction (with operand): {} (expected: {}, got: {})",
        //         error,
        //         function.as_ref().typed(),
        //         operand.as_ref().typed()
        //     );
        //     self.bitcode = Some(bitcode); return Err(error);
        // }

        let ret = instruction::Instruction::Ret(Ret {
            pc: self.allocate_pc(),
            operand: Some(operand),
            debug_info: None,
        });
        log::debug!("{}", ret);

        let ret = instruction::InstructionInternalRef::new(ret);
        bitcode.instructions.push(ret.clone());
        function.as_mut().add_instruction(ret);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
