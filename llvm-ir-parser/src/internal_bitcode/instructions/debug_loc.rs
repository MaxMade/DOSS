//! (Internal) Debug Location instruction.

use crate::internal_bitcode::blocks::metadata::DebugInformation;
use crate::internal_bitcode::blocks::metadata::Metadata;
use crate::internal_bitcode::blocks::metadata::MetadataInternalRef;
use crate::parser::codes;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

/// Debug location (pseudo-)instruction instruction
///
/// The `debugLoc` instruction is used to indicate a debugging location.
#[derive(Debug, PartialEq, Eq)]
pub struct DebugLoc {}

impl DebugLoc {
    /// Create new [`DebugLoc`] (pseudo-)instruction.
    pub fn new() -> Self {
        Self {}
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
        let mut bitcode = self.bitcode.take().unwrap();

        /* Get surrounding function */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!("Unable to find invoking function of call: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Get current instruction */
        let instruction = function.as_ref().last_instruction().unwrap();

        /* Check for DebugLocAgain: Repeating last instruction */
        if record.code == codes::opcode::FunctionCode::DebugLocAgain as usize {
            /* Add Metadata to last instruction  */
            let metadata = self.current_debug_loc.as_ref().unwrap().clone();
            instruction.as_mut().set_debug_info(Some(metadata.clone()));

            self.bitcode = Some(bitcode);
            return Ok(PhantomData::default());
        }
        /* Parse line */
        let line = match record.operands.get(0) {
            Some(line) => *line,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process line operand of debugLoc: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse column */
        let column = match record.operands.get(1) {
            Some(col) => *col,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process column operand of debugLoc: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        /* Parse scope */
        let scope = match record.operands.get(2) {
            Some(scope) => *scope - 1,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process scope of debugLoc: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        let scope = match self.current_metadata.get(scope) {
            Some(scope) => scope.downgrade(),
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process scope of debugLoc: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let metadata = MetadataInternalRef::new(Metadata::DebugLocation {
            line,
            column,
            scope,
        });
        bitcode.metadata.push(metadata.clone());

        /* Add Metadata to last instruction  */
        instruction.as_mut().set_debug_info(Some(metadata.clone()));

        /* Mark as current debug location */
        self.current_debug_loc = Some(metadata.clone());

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
