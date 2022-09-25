use crate::bitcode::r#type::Typed;
use std::fmt::Display;
use std::marker::PhantomData;

use crate::bitcode::bitcode;
use crate::bitcode::instruction;
use crate::bitcode::operand;
use crate::bitcode::record;
use crate::bitcode::record::ProcessRecord;
use crate::error;

/// (Global) Variable Information
#[derive(Debug, PartialEq, Eq)]
pub struct Alloca {
    dst_operand: operand::Operand,
    src_operand: operand::Operand,
    alignment: usize,
}

impl Display for Alloca {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} = alloca {}, {}, align {}",
            self.dst_operand,
            self.dst_operand.typed(),
            self.src_operand,
            self.alignment
        )
    }
}

impl ProcessRecord<Alloca> for bitcode::Bitcode {
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<std::marker::PhantomData<Alloca>, error::JitError> {
        /* Parse destination type */
        let dst_type = match record.operands.get(0) {
            Some(dst_type) => *dst_type,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to process destination operand type of alloca: {}",
                    error
                );
                return Err(error);
            }
        };
        let dst_type = match self.types.get(dst_type) {
            Some(dst_type) => dst_type,
            None => {
                let error = error::JitError::UnknownType;
                log::error!(
                    "Unable to process destination operand type of alloca: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Parse src_operand */
        let src_operand = match record.operands.get(2) {
            Some(src_operand) => *src_operand,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process source operand of alloca: {}", error);
                return Err(error);
            }
        };

        let src_operand = match self.constants.get(src_operand) {
            Some(src_operand) => src_operand.clone(),
            None => {
                let error = error::JitError::UnknownOperand;
                log::error!("Unable to process source operand of alloca: {}", error);
                return Err(error);
            }
        };

        /* Parse alignment */
        let alignment = match record.operands.get(3) {
            Some(alignment) => 1 << (*alignment - 65),
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process alignment of alloca: {}", error);
                return Err(error);
            }
        };

        /* Allocate new (destination) local variable */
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

        let dst_operand = operand::Operand::LocalVariable(
            function
                .as_ref()
                .borrow_mut()
                .alloc_local_variable(dst_type.clone()),
        );
        self.operands.push_front(dst_operand.clone());

        let alloca = instruction::Instruction::Alloca(Alloca {
            dst_operand,
            src_operand: operand::Operand::Constant(src_operand),
            alignment,
        });
        log::info!("{}", alloca);
        let alloca = instruction::InstructionRef::new(alloca);

        function.as_ref().borrow_mut().instructions.push(alloca);
        return Ok(PhantomData::default());
    }
}
