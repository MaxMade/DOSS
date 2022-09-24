use crate::bitcode::r#type::Typed;
use std::collections::VecDeque;
use std::convert::TryFrom;
use std::fmt::Display;

use crate::bitcode::function;
use crate::bitcode::instruction;
use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::record;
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

impl
    TryFrom<(
        record::Record,
        function::FunctionRef,
        &VecDeque<operand::Operand>,
        &Vec<ty::TypeRef>,
    )> for Store
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::Record,
            function::FunctionRef,
            &VecDeque<operand::Operand>,
            &Vec<ty::TypeRef>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let function = value.1;
        let operands = value.2;
        let types = value.3;

         for operand in operands {
             eprintln!("Operand: {}", operand);
         }
         eprintln!("Record: {}", record);


        match record {
            record::Record::AbbreviatedRecord(record) => {
                Store::try_from((record, function, operands, types))
            }
            record::Record::UnabbreviatedRecord(record) => {
                Store::try_from((record, function, operands, types))
            }
        }
    }
}

impl
    TryFrom<(
        record::AbbreviatedRecord,
        function::FunctionRef,
        &VecDeque<operand::Operand>,
        &Vec<ty::TypeRef>,
    )> for Store
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::AbbreviatedRecord,
            function::FunctionRef,
            &VecDeque<operand::Operand>,
            &Vec<ty::TypeRef>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let _function = value.1;
        let _operands = value.2;

        todo!("TODO: Implement Store::try_from({})", record);
    }
}

impl
    TryFrom<(
        record::UnabbreviatedRecord,
        function::FunctionRef,
        &VecDeque<operand::Operand>,
        &Vec<ty::TypeRef>,
    )> for Store
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::UnabbreviatedRecord,
            function::FunctionRef,
            &VecDeque<operand::Operand>,
            &Vec<ty::TypeRef>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let function = value.1;
        let operands = value.2;

        /* Parse destination operand */
        let dst_operand = match record.operands.get(0) {
            Some(dst_operand) => *dst_operand,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process destination operand of store: {}", error);
                return Err(error);
            }
        };
        let dst_operand =
            match instruction::Instruction::get_operand(dst_operand, function.clone(), operands) {
                Ok(dst_operand) => dst_operand,
                Err(error) => {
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

        let src_operand =
            match instruction::Instruction::get_operand(src_operand, function.clone(), operands) {
                Ok(src_operand) => src_operand.clone(),
                Err(error) => {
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

        Ok(Self {
            dst_operand,
            src_operand,
            alignment,
            volatile,
        })
    }
}
