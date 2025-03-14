//! (Internal) Declare block pseudo-instruction.

use core::fmt::Display;
use core::marker::PhantomData;

use crate::error;
use crate::internal_bitcode::operand;
use crate::internal_bitcode::record;
use crate::internal_bitcode::record::ProcessRecord;
use crate::parser::bitcode_reader;

/// `DECLARE_BLOCK` pseudo-instruction.
///
/// The `DECLARE_BLOCK` within the `FUNCTION` block will mark the start of an new function.
/// Especially, all parameters of the associated function must be pushed onto the operand stack.
///
/// See [FUNCTION_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#function-block-contents).
#[derive(Debug, PartialEq, Eq)]
pub struct DeclareBlocks {
    #[allow(missing_docs)]
    pub n: usize,
}

impl DeclareBlocks {
    /// Create new `declare_block` instruction.
    pub fn new(n: usize) -> Self {
        Self { n }
    }
}

impl Display for DeclareBlocks {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "DeclareBlocks({})", self.n)
    }
}

impl<'a> ProcessRecord<DeclareBlocks> for bitcode_reader::BitcodeReader<'a> {
    /// Process unabbreviated record within `FUNCTION` block.
    ///
    /// * `record`: Unabbreviated record
    ///
    /// # Errors
    ///
    /// * [UnknownFunction](crate::error::ParserError::UnknownFunction)
    /// * [InvalidRecordOperandNumber](crate::error::ParserError::InvalidRecordOperandNumber)
    ///
    /// See [UnexpectedAbbreviatedRecord](https://www.llvm.org/docs/BitCodeFormat.html#blockinfo-block).
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<DeclareBlocks>, error::ParserError> {
        let bitcode = self.bitcode.take().unwrap();

        let n = match record.operands.get(0) {
            Some(n) => *n,
            None => {
                let error = error::ParserError::InvalidRecordOperandNumber;
                log::error!("Unable to process n of DeclareBlocks: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };

        let declare_blocks = DeclareBlocks { n };
        log::debug!("{}", declare_blocks);

        /* Push arguments onto operand stack */
        let function = match bitcode.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::ParserError::UnknownFunction;
                log::error!("Unable to process DeclareBlocks: {}", error);
                self.bitcode = Some(bitcode);
                return Err(error);
            }
        };
        for parameter in function.as_mut().parameters.iter() {
            let operand = operand::Operand::LocalVariable(parameter.clone());
            self.add_operand(operand);
        }

        self.bitcode = Some(bitcode);
        return Ok(PhantomData::default());
    }
}
