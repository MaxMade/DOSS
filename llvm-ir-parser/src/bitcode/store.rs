use crate::bitcode::r#type::Typed;
use std::collections::VecDeque;
use std::convert::TryFrom;
use std::fmt::Display;
use std::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::function;
use crate::bitcode::instruction;
use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::error;

#[derive(Debug, PartialEq, Eq)]
pub struct Store {
    dst_operand: operand::Operand,
    src_operand: operand::Operand,
    alignment: usize,
    volatile: bool,
}

impl Display for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "store")?;
        if self.volatile {
            write!(f, " volatile")?;
        }
        write!(
            f,
            " {} {}, {} {}, align {}",
            self.src_operand.typed(),
            self.src_operand,
            self.dst_operand.typed(),
            self.dst_operand,
            self.alignment
        )
    }
}

impl ProcessRecord<Store> for bitcode::Bitcode {
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Store>, error::JitError> {
        /* Parse destination operand */
        let dst_operand = match record.operands.get(0) {
            Some(dst_operand) => *dst_operand,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process destination operand of store: {}", error);
                return Err(error);
            }
        };
        let dst_operand = match self.operands.get(dst_operand) {
            Some(dst_operand) => dst_operand.clone(),
            None => {
                let error = error::JitError::UnknownOperand;
                log::error!(
                    "Unable to process destination operand type of store: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Parse src_operand */
        let src_operand = match record.operands.get(1) {
            Some(src_operand) => *src_operand,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process source operand of store: {}", error);
                return Err(error);
            }
        };

        let src_operand = match self.operands.get(src_operand) {
            Some(src_operand) => src_operand.clone(),
            None => {
                let error = error::JitError::UnknownOperand;
                log::error!("Unable to process source operand of store: {}", error);
                return Err(error);
            }
        };

        /* Parse alignment */
        let alignment = match record.operands.get(2) {
            Some(alignment) => 1 << (*alignment - 1),
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process alignment of store: {}", error);
                return Err(error);
            }
        };

        /* Parse volatile */
        let volatile = match record.operands.get(3) {
            Some(volatile) => *volatile != 0,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process volatile flag of store: {}", error);
                return Err(error);
            }
        };

        let store = instruction::Instruction::Store(Store {
            dst_operand,
            src_operand,
            alignment,
            volatile,
        });
        log::info!("{}", store);
        let store = instruction::InstructionRef::new(store);

        let function = match self.functions.get(self.current_function_idx) {
            Some(function) => function,
            None => {
                let error = error::JitError::UnknownFunction;
                log::error!(
                    "Unable to allocate local variable for result of alloca: {}",
                    error
                );
                return Err(error);
            }
        };
        function.as_ref().borrow_mut().instructions.push(store);

        return Ok(PhantomData::default());
    }
}
