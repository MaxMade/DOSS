use std::collections::VecDeque;
use std::convert::TryFrom;
use std::fmt::Display;
use std::ops::Deref;
use std::rc::Rc;

use crate::bitcode::function;
use crate::bitcode::operand;
use crate::bitcode::r#type as ty;
use crate::bitcode::record;
use crate::codes;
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

impl
    TryFrom<(
        record::Record,
        function::FunctionRef,
        &VecDeque<operand::Operand>,
        &Vec<ty::TypeRef>,
    )> for DeclareBlocks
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
                DeclareBlocks::try_from((record, function, operands, types))
            }
            record::Record::UnabbreviatedRecord(record) => {
                DeclareBlocks::try_from((record, function, operands, types))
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
    )> for DeclareBlocks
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

        todo!("TODO: Implement DeclareBlocks::try_from({})", record);
    }
}

impl
    TryFrom<(
        record::UnabbreviatedRecord,
        function::FunctionRef,
        &VecDeque<operand::Operand>,
        &Vec<ty::TypeRef>,
    )> for DeclareBlocks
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

        let n = match record.operands.get(0) {
            Some(n) => *n,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to process n of DeclareBlocks: {}", error);
                return Err(error);
            }
        };

        Ok(Self { n })
    }
}
