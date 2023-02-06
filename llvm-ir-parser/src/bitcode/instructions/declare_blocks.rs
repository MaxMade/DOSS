use core::fmt::Display;
use core::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::operand;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::error;

/// `DECLARE_BLOCK` pseudo-instruction.
///
/// The `DECLARE_BLOCK` within the `FUNCTION` block will mark the start of an new function.
/// Especially, all parameters of the associated function must be pushed onto the operand stack.
///
/// See [FUNCTION_BLOCK Contents](https://www.llvm.org/docs/BitCodeFormat.html#function-block-contents).
#[derive(Debug, PartialEq, Eq)]
pub struct DeclareBlocks {
    pub n: usize,
}

impl Display for DeclareBlocks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DeclareBlocks({})", self.n)
    }
}

impl ProcessRecord<DeclareBlocks> for bitcode::Bitcode {
    /// Process unabbreviated record within `FUNCTION` block.
    ///
    /// * `record`: Unabbreviated record
    ///
    /// # Errors
    ///
    /// * [UnknownFunction](crate::error::JitError::UnknownFunction)
    /// * [InvalidRecordOperandNumber](crate::error::JitError::InvalidRecordOperandNumber)
    ///
    /// See [UnexpectedAbbreviatedRecord](https://www.llvm.org/docs/BitCodeFormat.html#blockinfo-block).
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<core::marker::PhantomData<DeclareBlocks>, error::JitError> {
        let n = match record.operands.get(0) {
            Some(n) => *n,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process n of DeclareBlocks: {}", error);
                return Err(error);
            }
        };

        let declare_blocks = DeclareBlocks { n };
        log::info!("{}", declare_blocks);

        /* Push arguments onto operand stack */
        let function = match self.functions.get(self.current_function_idx) {
            Some(function) => function.clone(),
            None => {
                let error = error::JitError::UnknownFunction;
                log::error!("Unable to process DeclareBlocks: {}", error);
                return Err(error);
            }
        };
        for parameter in function.as_mut().parameters.iter() {
            let operand = operand::Operand::LocalVariable(parameter.clone());
            let operand = operand::OperandRef::new(operand);
            self.add_operand(operand);
        }

        return Ok(PhantomData::default());
    }
}
