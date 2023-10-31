//! (Internal) Debug Location instruction.
use crate::internal_bitcode::instructions::instruction::AtomicInstruction;
use crate::internal_bitcode::instructions::instruction::BinaryInstruction;
use crate::internal_bitcode::instructions::instruction::HasDestinationOperand;
use crate::internal_bitcode::instructions::instruction::TerminatorInstruction;
use crate::internal_bitcode::instructions::instruction::UnaryInstruction;
use crate::parser::codes;
use alloc::string::String;
use alloc::string::ToString;
use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::instructions::instruction;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

use crate::internal_bitcode::program_counter;
use crate::internal_bitcode::program_counter::ProgramCounter;

/// Debug location instruction instruction
///
/// The `debugLoc` instruction is used to indicate a debugging location.
#[derive(Debug, PartialEq, Eq)]
pub struct DebugLoc {
    /// *Internal* program counter.
    pub(crate) pc: program_counter::PC,
    /// Source code line.
    pub line: usize,
    /// Source code column.
    pub col: Option<usize>,
    /// File name.
    pub file: String,
    /// Directory name.
    pub directory: String,
}

impl DebugLoc {
    /// Create new `debuglco` instruction.
    pub fn new(line: usize, col: Option<usize>, file: String, directory: String) -> Self {
        Self {
            pc: 0,
            line,
            col,
            file,
            directory,
        }
    }
}

impl ProgramCounter for DebugLoc {
    fn get_pc(&self) -> program_counter::PC {
        self.pc
    }

    fn set_pc(&mut self, pc: program_counter::PC) {
        self.pc = pc;
    }
}

impl AtomicInstruction for DebugLoc {
    fn is_atomic(&self) -> bool {
        false
    }
}

impl BinaryInstruction for DebugLoc {
    fn is_binary(&self) -> bool {
        false
    }

    fn get_left_operand(&self) -> crate::internal_bitcode::operand::OperandInternalRef {
        panic!()
    }

    fn get_right_operand(&self) -> crate::internal_bitcode::operand::OperandInternalRef {
        panic!()
    }
}

impl TerminatorInstruction for DebugLoc {
    fn is_terminator(&self) -> bool {
        false
    }
}

impl UnaryInstruction for DebugLoc {
    fn is_unary(&self) -> bool {
        false
    }

    fn get_src_operand(&self) -> crate::internal_bitcode::operand::OperandInternalRef {
        panic!()
    }
}

impl HasDestinationOperand for DebugLoc {
    fn has_result(&self) -> bool {
        false
    }

    fn get_destination_operand(&self) -> crate::internal_bitcode::operand::OperandInternalRef {
        panic!()
    }
}

impl Display for DebugLoc {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(col) = self.col {
            return write!(
                f,
                "debugLoc {}, {}, \"{}\", \"{}\"",
                self.line, col, self.file, self.directory
            );
        }
        return write!(
            f,
            "debugLoc {}, \"{}\", \"{}\"",
            self.line, self.file, self.directory
        );
    }
}

impl<'a> ProcessRecord<DebugLoc> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated `debugLoc` record within `FUNCTION` block.
    ///
    /// * `record`: Unabbreviated record.
    ///
    /// # Errors
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    /// * [UnknownOperand](crate::error::ParserError::UnknownOperand)
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    /// * [NonCompatibleType](crate::error::ParserError::NonCompatibleType)
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<DebugLoc>, error::ParserError> {
        let function = match self.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!(
                    "Unable to identify surrounding function of debugLoc: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Check for DebugLocAgain: Repeating last instruction */
        if record.code == codes::opcode::FunctionCode::DebugLocAgain as usize {
            let last_debug_loc = function
                .as_ref()
                .instructions
                .iter()
                .rev()
                .find(|e| match &*e.as_ref() {
                    instruction::Instruction::DebugLoc(_) => true,
                    _ => false,
                })
                .map_or_else(
                    || {
                        todo!("TODO: Add suitable error abstraction!");
                    },
                    |e| e.clone(),
                );

            function.as_mut().instructions.push(last_debug_loc.clone());
            self.instructions.push(last_debug_loc);

            return Ok(PhantomData::default());
        }

        /* Parse line */
        let line = match record.operands.get(0) {
            Some(line) => *line,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process line operand of debugLoc: {}", error);
                return Err(error);
            }
        };

        /* Parse column */
        let col = match record.operands.get(1) {
            Some(col) => *col,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process column operand of debugLoc: {}", error);
                return Err(error);
            }
        };
        let col = match col {
            0 => None,
            x => Some(x),
        };

        /* Parse scope */
        let scope = match record.operands.get(2) {
            Some(scope) => *scope - 1,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process scope of debugLoc: {}", error);
                return Err(error);
            }
        };
        let scope = match self.metadata.get(scope) {
            Some(scope) => scope,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process scope of debugLoc: {}", error);
                return Err(error);
            }
        };
        let scope = match &*scope.as_ref() {
            crate::internal_bitcode::blocks::metadata::Metadata::Subprogram {
                distinct: _,
                scope,
                name: _,
                linkage_name: _,
                file: _,
                line: _,
                ty: _,
            } => scope.clone(),
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to process scope of debugLoc as Metadata::Subprogram: {}",
                    error
                );
                return Err(error);
            }
        };

        let (file, directory) = match &*scope.as_ref() {
            crate::internal_bitcode::blocks::metadata::Metadata::File {
                distinct: _,
                file,
                directory,
                checksum_kind: _,
                checksum: _,
                source: _,
            } => (file.clone(), directory.clone()),
            _ => {
                let error = error::ParserError::InvalidRecordOperandType;
                log::error!(
                    "Unable to process scope of debugLoc as Metadata::File: {}",
                    error
                );
                return Err(error);
            }
        };

        let file = match &*file.as_ref() {
            crate::internal_bitcode::blocks::metadata::Metadata::String { string } => {
                string.clone()
            }
            _ => todo!(),
        };

        let directory = match &*directory.as_ref() {
            crate::internal_bitcode::blocks::metadata::Metadata::String { string } => {
                string.clone()
            }
            _ => todo!(),
        };

        /* Ignore unknown value. */
        log::warn!(
            "Ignoring unkown operand 3 of DebugLoc: {}",
            record
                .operands
                .get(3)
                .map_or("None".to_string(), |e| e.to_string())
        );

        let debug_loc = instruction::Instruction::DebugLoc(DebugLoc {
            pc: self.allocate_pc(),
            line,
            col,
            file,
            directory,
        });
        log::info!("{}", debug_loc);

        let debug_loc = instruction::InstructionInternalRef::new(debug_loc);
        self.instructions.push(debug_loc.clone());
        function.as_mut().add_instruction(debug_loc);

        return Ok(PhantomData::default());
    }
}
