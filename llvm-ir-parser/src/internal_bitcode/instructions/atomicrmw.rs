//! (Internal) Atomic Read-Modify-Write instruction.

use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::blocks::r#type::InternalTyped;

use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use crate::parser;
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

/// Atomic Read-Modify-Write instruction.
///
/// The `atomicrmw` instruction is used to atomically modify memory.
///
/// # Syntax
/// ```llvm
/// atomicrmw [volatile] <operation> ptr <pointer>, <ty> <value> [syncscope("<target-scope>")] <ordering>[, align <alignment>]
/// ```
///
/// See [`atomicrmw` Instruction](https://llvm.org/docs/LangRef.html#atomicrmw-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct AtomicRMW {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Source operand.
    pub src_operand: operand::OperandInternalRef,
    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,
    /// Opcode.
    pub opcode: parser::codes::opcode::RMWOperation,
    /// Next value.
    pub next_value: operand::OperandInternalRef,

    /// Volatile flag.
    pub volatile: bool,

    /// Sync scope ID.
    pub ssid: parser::codes::opcode::SyncScope,
    /// Atomic ordering.
    pub ordering: parser::codes::opcode::AtomicOrderingCode,
    /// Alignment.
    pub alignment: usize,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl AtomicRMW {
    /// Create new `atomicrmw` instruction.
    pub fn new(
        src_operand: operand::OperandInternalRef,
        dst_operand: operand::OperandInternalRef,
        opcode: parser::codes::opcode::RMWOperation,
        next_value: operand::OperandInternalRef,
        volatile: bool,
        ssid: parser::codes::opcode::SyncScope,
        ordering: parser::codes::opcode::AtomicOrderingCode,
        alignment: usize,
    ) -> Self {
        Self {
            pc: 0,
            src_operand,
            dst_operand,
            opcode,
            next_value,
            volatile,
            ssid,
            ordering,
            alignment,
            debug_info: None,
        }
    }
}

impl ProgramCounter for AtomicRMW {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for AtomicRMW {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for AtomicRMW {
    fn is_atomic(&self) -> bool {
        true
    }
}

impl BinaryInstruction for AtomicRMW {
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

impl TerminatorInstruction for AtomicRMW {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for AtomicRMW {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for AtomicRMW {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.clone()
    }
}

impl Display for AtomicRMW {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = atomicrmw ", self.dst_operand)?;

        if self.volatile {
            write!(f, "volatile ")?;
        }

        write!(f, "{} ", self.opcode)?;
        write!(f, "ptr {}, ", self.src_operand)?;
        write!(
            f,
            "{} {} ",
            self.next_value.as_ref().typed(),
            self.next_value
        )?;
        write!(f, "syncscope(\"{}\") ", self.ssid)?;
        write!(f, "{}, ", self.ordering)?;
        write!(f, "align {}", self.alignment)?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, " !dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<AtomicRMW> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `atomicrmw` record within `FUNCTION` block
    ///
    /// * `record`: Unabbreviated record.
    ///
    /// # Errors
    /// * [UnknownType](crate::error::ParserError::UnknownType)
    /// * [UnknownOperand](crate::error::ParserError::UnknownOperand).
    /// * [NonCompatibleType](crate::error::ParserError::NonCompatibleType)
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<AtomicRMW>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Get surrounding function */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of atomicrmw: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse ptr */
        let ptr = match record.operands.get(0) {
            Some(ptr) => *ptr,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read pointer of atomicrmw: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let ptr = self
            .get_or_create_operand_rev(ptr.try_into().unwrap())
            .unwrap();

        /* Parse next_value operand */
        let next_value = match record.operands.get(1) {
            Some(next_value) => *next_value,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read (expected) next value operand of atomicrmw: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let next_value = self
            .get_or_create_operand_rev(next_value.try_into().unwrap())
            .unwrap();

        /* Parse opcode */
        let opcode = match record.operands.get(2) {
            Some(opcode) => *opcode,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read opcode of atomicrmw: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let opcode = match parser::codes::opcode::RMWOperation::try_from(opcode) {
            Ok(opcode) => opcode,
            Err(error) => {
                log::error!("Unable to process opcode of atomicrmw: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse volatile flag */
        let volatile = match record.operands.get(3) {
            Some(volatile) => *volatile != 0,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read volatile flag of atomicrmw: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse ordering flag */
        let ordering = match record.operands.get(4) {
            Some(ordering) => *ordering,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read ordering flag of atomicrmw: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let ordering = match parser::codes::opcode::AtomicOrderingCode::try_from(ordering) {
            Ok(ordering) => ordering,
            Err(error) => {
                log::error!("Unable to process ordering flag of atomicrmw: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse sync scope ID flag */
        let ssid = match record.operands.get(5) {
            Some(ssid) => *ssid,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read sync scope ID of atomicrmw: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let ssid = match parser::codes::opcode::SyncScope::try_from(ssid) {
            Ok(ssid) => ssid,
            Err(error) => {
                log::error!("Unable to process sync scope ID of atomicrmw: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse alignment */
        let alignment = match record.operands.get(6) {
            Some(alignment) => 1 << *alignment,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read alignment of atomicrmw: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Allocate destination operand */
        let dst_operand = match function
            .as_mut()
            .alloc_local_variable(next_value.as_ref().typed())
        {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of atomicrmw: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand.clone());
        let dst_operand = self.add_operand(dst_operand);

        let atomicrmw = instruction::Instruction::AtomicRMW(AtomicRMW {
            pc: self.allocate_pc(),
            src_operand: ptr,
            dst_operand,
            volatile,
            ssid,
            ordering,
            alignment,
            opcode,
            next_value,
            debug_info: None,
        });
        log::debug!("{}", atomicrmw);

        let atomicrmw = instruction::InstructionInternalRef::new(atomicrmw);
        bitcode.instructions.push(atomicrmw.clone());
        function.as_mut().add_instruction(atomicrmw);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
