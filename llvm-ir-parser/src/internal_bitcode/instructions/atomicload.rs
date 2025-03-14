//! (Internal) Atomic Load instruction.

use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use crate::parser;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

/// Atomic Load Instruction.
///
/// The `load atomic` instruction is used to atomically read memory.
///
/// # Syntax
/// ```llvm
/// <result> = load atomic [volatile] <ty>, ptr <pointer> [syncscope("<target-scope>")] <ordering>, align <alignment> [, !invariant.group !<empty_node>]
/// ```
///
/// See [`load` Instruction](https://llvm.org/docs/LangRef.html#load-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct AtomicLoad {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Source operand.
    pub src_operand: operand::OperandInternalRef,
    /// Destination operand.
    pub dst_operand: operand::OperandInternalRef,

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

impl AtomicLoad {
    /// Create new `load atomic` instruction.
    pub fn new(
        src_operand: operand::OperandInternalRef,
        dst_operand: operand::OperandInternalRef,
        volatile: bool,
        ssid: parser::codes::opcode::SyncScope,
        ordering: parser::codes::opcode::AtomicOrderingCode,
        alignment: usize,
    ) -> Self {
        Self {
            pc: 0,
            src_operand,
            dst_operand,
            volatile,
            ssid,
            ordering,
            alignment,
            debug_info: None,
        }
    }
}

impl ProgramCounter for AtomicLoad {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for AtomicLoad {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for AtomicLoad {
    fn is_atomic(&self) -> bool {
        true
    }
}

impl BinaryInstruction for AtomicLoad {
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

impl TerminatorInstruction for AtomicLoad {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for AtomicLoad {
    fn is_unary(&self) -> bool {
        true
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        self.src_operand.clone()
    }
}

impl HasDestinationOperand for AtomicLoad {
    fn has_result(&self) -> bool {
        true
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        self.dst_operand.clone()
    }
}

impl Display for AtomicLoad {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} = load atomic ", self.dst_operand)?;

        if self.volatile {
            write!(f, "volatile ")?;
        }

        write!(f, "{} ", self.dst_operand.as_ref().typed())?;

        if self.volatile {
            write!(f, "volatile ")?;
        }

        write!(f, "ptr {}, ", self.src_operand)?;
        write!(f, "syncscope(\"{}\") ", self.ssid)?;
        write!(f, "{}, ", self.ordering)?;
        write!(f, "align {}", self.alignment)?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<AtomicLoad> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `load atomic` record within `FUNCTION` block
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
    ) -> Result<core::marker::PhantomData<AtomicLoad>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Get surrounding function */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of load atomic: {}",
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
                    "Unable to process source operand of load atomic instruction: {}",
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
                    "Unable to process source operand of load atomic instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse dst_type */
        let dst_type = match record.operands.get(1) {
            Some(dst_type) => *dst_type,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to process destination type of load atomic instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_type = match self.get_type(&mut bitcode, dst_type) {
            Some(dst_type) => dst_type,
            None => {
                let error = error::ParserError::UnknownType;
                log::error!("Unable to process function type of call: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse alignment */
        let alignment = match record.operands.get(2) {
            Some(alignment) => 1 << (*alignment - 1),
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read alignment of load atomic: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse volatile flag */
        let volatile = match record.operands.get(3) {
            Some(volatile) => *volatile != 0,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read volatile flag of load atomic: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse ordering flag */
        let ordering = match record.operands.get(4) {
            Some(ordering) => *ordering,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read ordering flag of load atomic: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let ordering = match parser::codes::opcode::AtomicOrderingCode::try_from(ordering) {
            Ok(ordering) => ordering,
            Err(error) => {
                log::error!("Unable to process ordering flag of load atomic: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse sync scope ID flag */
        let ssid = match record.operands.get(5) {
            Some(ssid) => *ssid,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to read sync scope ID of load atomic: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let ssid = match parser::codes::opcode::SyncScope::try_from(ssid) {
            Ok(ssid) => ssid,
            Err(error) => {
                log::error!("Unable to process sync scope ID of load atomic: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Allocate destination operand */
        let dst_operand = match function.as_mut().alloc_local_variable(dst_type.clone()) {
            Ok(operand) => operand,
            Err(error) => {
                log::error!(
                    "Unable to allocate local variable for result of load atomic: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let dst_operand = operand::Operand::LocalVariable(dst_operand.clone());
        let dst_operand = self.add_operand(dst_operand);

        let load_atomic = instruction::Instruction::AtomicLoad(AtomicLoad {
            pc: self.allocate_pc(),
            src_operand,
            dst_operand,
            volatile,
            ssid,
            ordering,
            alignment,
            debug_info: None,
        });
        log::debug!("{}", load_atomic);

        let load_atomic = instruction::InstructionInternalRef::new(load_atomic);
        bitcode.instructions.push(load_atomic.clone());
        function.as_mut().add_instruction(load_atomic);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
