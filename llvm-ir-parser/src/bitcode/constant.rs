use std::fmt::Display;
use std::ops::Deref;
use std::rc::Rc;

use crate::error;
use crate::bitcode::r#type as ty;
use crate::bitcode::record;

/// Constant Information
#[derive(Debug, PartialEq, Eq)]
pub enum Constant {
    // Settype,
    // Null,
    // Undef,
    // Integer,
    // WideInteger,
    // Float,
    // Aggregate,
    // String,
    // CString,
    // CeBinop,
    // CeCast,
    // CeGep,
    // CeSelect,
    // CeExtractElt,
    // CeInsertElt,
    // CeShuffleVec,
    // CeCmp,
    // CeShufVecEx,
    // CeInboundsGep,
    // Blockaddress,
    // Data,
    // CeGepWithInrangeIndex,
    // CeUnop,
    // Poison,
    // DSOLocalEquivalent,
    // NoCfiValue,
    // Inlineasm,
}

impl Display for Constant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!();
    }
}

impl TryFrom<(record::Record, Option<ty::TypeRef>, &Vec<ty::TypeRef>)> for Constant {
    type Error = error::JitError;

    fn try_from(value: (record::Record, Option<ty::TypeRef>, &Vec<ty::TypeRef>)) -> Result<Self, Self::Error> {
        let record = value.0;
        let ty = value.1;
        let tys = value.2;
        match record {
            record::Record::AbbreviatedRecord(record) => Self::try_from((record, ty, tys)),
            record::Record::UnabbreviatedRecord(record) => Self::try_from((record, ty, tys)),
        }
    }
}

impl TryFrom<(record::AbbreviatedRecord, Option<ty::TypeRef>, &Vec<ty::TypeRef>)> for Constant {
    type Error = error::JitError;

    fn try_from(value: (record::AbbreviatedRecord, Option<ty::TypeRef>, &Vec<ty::TypeRef>)) -> Result<Self, Self::Error> {
        let record = value.0;
        let ty = value.1;
        todo!("TODO: Implement Constant::try_from({})", record);
    }
}


impl TryFrom<(record::UnabbreviatedRecord, Option<ty::TypeRef>, &Vec<ty::TypeRef>)> for Constant {
    type Error = error::JitError;

    fn try_from(value: (record::UnabbreviatedRecord, Option<ty::TypeRef>, &Vec<ty::TypeRef>)) -> Result<Self, Self::Error> {
        let record = value.0;
        todo!("TODO: Implement Constant::try_from({})", record);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstantRef(Rc<Constant>);

impl AsRef<Constant> for ConstantRef {
    fn as_ref(&self) -> &Constant {
        self.0.as_ref()
    }
}

impl Deref for ConstantRef {
    type Target = Constant;

    fn deref(&self) -> &Constant {
        self.0.deref()
    }
}

impl Display for ConstantRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl ConstantRef {
    pub fn new(ty: Constant) -> Self {
        Self(Rc::new(ty))
    }
}
