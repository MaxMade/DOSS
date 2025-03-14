//! (Internal) Extract a Value instruction.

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
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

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
    pub src_operand: operand::OperandInternalRef,
    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,
    /// Offsets.
    pub indices: Vec<usize>,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl ExtractValue {
    /// Create new `extractvalue` instruction.
    pub fn new(
        src_operand: operand::OperandInternalRef,
        dst_operand: operand::OperandInternalRef,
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

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for ExtractValue {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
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

    fn get_left_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }

    fn get_right_operand(&self) -> operand::OperandInternalRef {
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

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for ExtractValue {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.clone()
    }
}

impl Display for ExtractValue {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} = extractvalue {} {},",
            self.dst_operand,
            self.src_operand.as_ref().typed(),
            self.src_operand
        )?;

        for (i, index) in self.indices.iter().enumerate() {
            write!(f, " {}", index)?;
            if i < self.indices.len() - 1 {
                write!(f, ",")?;
            }
        }

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<ExtractValue> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `extractvalue` record within `FUNCTION` block
    ///
    /// * `record`: Unabbreviated record.
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<ExtractValue>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Get surrounding function */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of extractvalue instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse source operand */
        let src_operand = match record.operands.get(0) {
            Some(src_operand) => *src_operand,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to process source operand of extractvalue instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let src_operand = match self.get_or_create_operand_rev(src_operand.try_into().unwrap()) {
            Some(src_operand) => src_operand,
            None => {
                let error = error::ParserError::UnknownOperand;
                log::error!(
                    "Unable to process source operand of extractvalue instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse indices */
        let mut indices = Vec::new();
        for i in 1..record.operands.len() {
            let index = match record.operands.get(i) {
                Some(index) => *index,
                None => {
                    let error = error::ParserError::InvalidRecordOperandNumber;
                    log::error!(
                        "Unable to process index of extractvalue instruction: {}",
                        error
                    );
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            };

            indices.push(index);
        }

        /* Calculate destination type */
        let mut dst_ty = src_operand.as_ref().typed();
        for index in &indices {
            match &*dst_ty.clone().as_ref() {
                ty::Type::Array { len: _, ty } => {
                    dst_ty = ty.clone();
                }
                ty::Type::Struct {
                    name: _,
                    packed: _,
                    tys,
                } => {
                    if index >= &tys.len() {
                        let error = error::ParserError::NonCompatibleType;
                        log::error!(
                            "Unable process index of {} within member of type {} for extractvalue instruction: {}",
                            index,
                            dst_ty,
                            error
                        );
                        self.bitcode = Some(bitcode);
                        return Err(error);
                    }

                    dst_ty = tys[*index].clone();
                }
                _ => {
                    let error = error::ParserError::NonCompatibleType;
                    log::error!(
                        "Unable process index of {} within member of type {} for extractvalue instruction: {}",
                        index,
                        dst_ty,
                        error
                    );
                    self.bitcode = Some(bitcode);
                    return Err(error);
                }
            }
        }

        /* Allocate destination operand */
        let dst_operand = match function.as_mut().alloc_local_variable(dst_ty) {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of extractvalue instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand);
        let dst_operand = self.add_operand(dst_operand);

        let extractvalue = instruction::Instruction::ExtractValue(ExtractValue {
            pc: self.allocate_pc(),
            src_operand,
            dst_operand,
            indices,
            debug_info: None,
        });
        log::debug!("{}", extractvalue);

        let extractvalue = instruction::InstructionInternalRef::new(extractvalue);
        bitcode.instructions.push(extractvalue.clone());
        function.as_mut().add_instruction(extractvalue);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
