//! (Internal) Unreachable instruction

use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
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

/// Unreachable instruction.
///
/// The 'unreachable' instruction has no defined semantics. This instruction is used to inform the
/// optimizer that a particular portion of the code is not reachable. This can be used to indicate
/// that the code after a no-return function cannot be reached, and other facts.
///
/// # Syntax
/// ```llvm
/// unreachable
/// ```
///
/// See [`unreachable` Instruction](https://llvm.org/docs/LangRef.html#unreachable-instruction).
#[derive(Debug, PartialEq, Eq)]
pub struct Unreachable {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,

    /// (Optional) debugging information
    pub debug_info: Option<MetadataInternalRef>,
}

impl Unreachable {
    /// Create new `unreachable` instruction.
    pub fn new() -> Self {
        Self {
            pc: 0,
            debug_info: None,
        }
    }
}

impl ProgramCounter for Unreachable {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl DebugInformation for Unreachable {
    fn get_debug_info(&self) -> Option<MetadataInternalRef> {
        self.debug_info.clone()
    }

    fn set_debug_info(&mut self, debug_info: Option<MetadataInternalRef>) {
        self.debug_info = debug_info;
    }
}

impl AtomicInstruction for Unreachable {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for Unreachable {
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

impl TerminatorInstruction for Unreachable {
    fn is_terminator(&self) -> bool {
        true
    }
}

impl UnaryInstruction for Unreachable {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for Unreachable {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> operand::OperandInternalRef {
        panic!()
    }
}

impl Display for Unreachable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "unreachable")?;

        if let Some(debug_info) = &self.debug_info {
            write!(f, "! dbg {}", debug_info)?;
        }

        return Ok(());
    }
}

impl<'a> ProcessRecord<Unreachable> for bitcode_reader::BitcodeReader<'a> {
    /// Process abbreviated `ret` record within `FUNCTION` block
    ///
    /// * `_record`: Abbreviated record.
    ///
    /// # Errors
    /// * [UnknownType](crate::error::ParserError::UnknownType)
    /// * [UnknownOperand](crate::error::ParserError::UnknownOperand).
    /// * [NonCompatibleType](crate::error::ParserError::NonCompatibleType)
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    fn process_abbrev_record(
        &mut self,
        _record: record::AbbreviatedRecord,
    ) -> Result<core::marker::PhantomData<Unreachable>, error::ParserError> {
        let mut bitcode = self.bitcode.take().unwrap();

        /* Get surrounding function */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to surrounding function for unreachable instruction: {}",
                    error
                );
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let unreachable = instruction::Instruction::Unreachable(Unreachable {
            pc: self.allocate_pc(),
            debug_info: None,
        });
        log::debug!("{}", unreachable);

        let unreachable = instruction::InstructionInternalRef::new(unreachable);
        bitcode.instructions.push(unreachable.clone());
        function.as_mut().add_instruction(unreachable);

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
