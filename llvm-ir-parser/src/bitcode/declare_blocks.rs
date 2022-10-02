use std::fmt::Display;
use std::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::operand;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::error;

/// (Global) Variable Information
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
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<std::marker::PhantomData<DeclareBlocks>, error::JitError> {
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

        /* Pop previous arguments/local Variable */
        while let Some(operand) = self.operands.front() {
            match operand {
                operand::Operand::LocalVariable(_) => self.operands.pop_front(),
                _ => break,
            };
        }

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
            self.operands
                .push_front(operand::Operand::LocalVariable(parameter.clone()));
        }

        return Ok(PhantomData::default());
    }
}
