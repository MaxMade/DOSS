//! (Internal) Atomic Fence instruction.

use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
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

/// Atomic Fence Instruction.
///
/// The ‘fence’ instruction is used to introduce happens-before edges between operations.
///
/// # Syntax
/// ```llvm
/// fence [syncscope("<target-scope>")] <ordering>  ; yields void
/// ```
///
/// See [`fence` Instruction](https://llvm.org/docs/LangRef.html#fence-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct AtomicFence {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// Sync scope ID.
    pub ssid: parser::codes::opcode::SyncScope,
    /// Atomic ordering.
    pub ordering: parser::codes::opcode::AtomicOrderingCode,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl AtomicFence {
    /// Create new `load atomic` instruction.
    pub fn new(
        ssid: parser::codes::opcode::SyncScope,
        ordering: parser::codes::opcode::AtomicOrderingCode,
    ) -> Self {
        Self {
            pc: 0,
            ssid,
            ordering,
            debug_info: None,
        }
    }
}

impl ProgramCounter for AtomicFence {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for AtomicFence {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for AtomicFence {
    fn is_atomic(&self) -> bool {
        true
    }
}

impl BinaryInstruction for AtomicFence {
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

impl TerminatorInstruction for AtomicFence {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for AtomicFence {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for AtomicFence {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl Display for AtomicFence {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "fence ")?;

        write!(f, "syncscope(\"{}\") ", self.ssid)?;
        write!(f, "{}, ", self.ordering)?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<AtomicFence> for bitcode_reader::BitcodeReader<'a> {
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
    ) -> Result<core::marker::PhantomData<AtomicFence>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Get surrounding function */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to surrounding function for fence instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse ordering flag */
        let ordering = match record.operands.get(0) {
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
        let ssid = match record.operands.get(1) {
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

        let load_atomic = instruction::Instruction::AtomicFence(AtomicFence {
            pc: self.allocate_pc(),
            ssid,
            ordering,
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
