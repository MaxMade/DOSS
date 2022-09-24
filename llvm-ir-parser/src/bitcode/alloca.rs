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

impl
    TryFrom<(
        record::Record,
        function::FunctionRef,
        &VecDeque<operand::Operand>,
        &Vec<ty::TypeRef>,
    )> for Alloca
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

        match record {
            record::Record::AbbreviatedRecord(record) => {
                Alloca::try_from((record, function, operands, types))
            }
            record::Record::UnabbreviatedRecord(record) => {
                Alloca::try_from((record, function, operands, types))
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
    )> for Alloca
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

        todo!("TODO: Implement Alloca::try_from({})", record);
    }
}

impl
    TryFrom<(
        record::UnabbreviatedRecord,
        function::FunctionRef,
        &VecDeque<operand::Operand>,
        &Vec<ty::TypeRef>,
    )> for Alloca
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
        let types = value.3;

        for operand in operands {
            eprintln!("Operand: {}", operand);
        }
        eprintln!("Record: {}", record);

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
        let dst_type = match types.get(dst_type) {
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

        let src_operand =
            match operands.get(src_operand) {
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
        let dst_operand = operand::Operand::LocalVariable(
            function
                .as_ref()
                .borrow_mut()
                .alloc_local_variable(dst_type.clone()),
        );

        Ok(Self {
            dst_operand,
            src_operand,
            alignment,
        })
    }
}
