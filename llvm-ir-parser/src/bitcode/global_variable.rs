use crate::bitcode::r#type::Typed;
use std::cell::RefCell;
use std::convert::TryFrom;
use std::fmt::Display;
use std::rc::Rc;

use crate::bitcode::r#type as ty;
use crate::bitcode::record;
use crate::codes;
use crate::error;

/// (Global) Variable Information
#[derive(Debug, PartialEq, Eq)]
pub struct GlobalVariable {
    strtab_offset: usize,
    strtab_size: usize,
    init_val_idx: usize,
    section: usize,

    pub identifier: String,
    pub ty: ty::TypeRef,
    pub alignment: usize,
    pub linkage: codes::linkage_code::LinkageCode,
    pub constant: bool,
    pub visibility: codes::visibility_code::VisibilityCode,
    pub threadlocal: codes::threadlocal_code::ThreadlocalCode,
}

impl GlobalVariable {
    pub fn set_identifier(&mut self, identifier: String) {
        self.identifier = identifier;
    }
}

impl Display for GlobalVariable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "@{}", self.identifier)
    }
}

impl TryFrom<(record::Record, &Vec<ty::TypeRef>)> for GlobalVariable {
    type Error = error::JitError;

    fn try_from(value: (record::Record, &Vec<ty::TypeRef>)) -> Result<Self, Self::Error> {
        let record = value.0;
        let types = value.1;
        match record {
            record::Record::AbbreviatedRecord(record) => Self::try_from((record, types)),
            record::Record::UnabbreviatedRecord(record) => Self::try_from((record, types)),
        }
    }
}

impl TryFrom<(record::AbbreviatedRecord, &Vec<ty::TypeRef>)> for GlobalVariable {
    type Error = error::JitError;

    fn try_from(
        value: (record::AbbreviatedRecord, &Vec<ty::TypeRef>),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let _types = value.1;
        todo!("TODO: Implement GlobalVariable::try_from({})", record)
    }
}

impl TryFrom<(record::UnabbreviatedRecord, &Vec<ty::TypeRef>)> for GlobalVariable {
    type Error = error::JitError;

    fn try_from(
        value: (record::UnabbreviatedRecord, &Vec<ty::TypeRef>),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let types = value.1;

        /* Try to parse strtab_offset */
        let strtab_offset = match record.operands.get(0) {
            Some(strtab_offset) => *strtab_offset,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table offset of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse strtab_size */
        let strtab_size = match record.operands.get(1) {
            Some(strtab_size) => *strtab_size,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table size of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse type */
        let type_idx = match record.operands.get(2) {
            Some(type_idx) => *type_idx,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read type index of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };

        let ty = match types.get(type_idx) {
            Some(ty) => ty.clone(),
            None => {
                let error = error::JitError::UnknownType;
                log::error!("Unable to parse type of global variable entry: {}", error);
                return Err(error);
            }
        };

        /* Try to parse constant flag */
        let constant = match record.operands.get(3) {
            Some(type_idx) => *type_idx != 0,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read constant flag of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse initial value idx */
        let init_val_idx = match record.operands.get(4) {
            Some(init_val_idx) => *init_val_idx,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read initial value idx of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse linkage */
        let linkage = match record.operands.get(5) {
            Some(linkage) => *linkage,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read linkage type of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };
        let linkage = match codes::linkage_code::LinkageCode::try_from(linkage) {
            Ok(linkage) => linkage,
            Err(error) => {
                log::error!(
                    "Unable to parse linkage type of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse alignment */
        let alignment = match record.operands.get(6) {
            Some(alignment) => *alignment,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::warn!(
                    "Unable to read alignment of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse section */
        let section = match record.operands.get(7) {
            Some(section) => *section,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::warn!("Unable to read section of global variable entry: {}", error);
                return Err(error);
            }
        };

        /* Try to parse visibility */
        let visibility = match record.operands.get(8) {
            Some(visibility) => *visibility,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read visibility type of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };
        let visibility = match codes::visibility_code::VisibilityCode::try_from(visibility) {
            Ok(visibility) => visibility,
            Err(error) => {
                log::error!(
                    "Unable to parse visibility type of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse threadlocal */
        let threadlocal = match record.operands.get(8) {
            Some(threadlocal) => *threadlocal,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read threadlocal type of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };
        let threadlocal = match codes::threadlocal_code::ThreadlocalCode::try_from(threadlocal) {
            Ok(threadlocal) => threadlocal,
            Err(error) => {
                log::error!(
                    "Unable to parse threadlocal type of global variable entry: {}",
                    error
                );
                return Err(error);
            }
        };

        Ok(Self {
            strtab_offset,
            strtab_size,
            init_val_idx,
            section,
            identifier: "?".to_string(),
            ty,
            alignment: 1 << (alignment - 1),
            linkage,
            constant,
            visibility,
            threadlocal,
        })
    }
}

impl Typed for GlobalVariable {
    fn typed(&self) -> ty::TypeRef {
        self.ty.clone()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalVariableRef(Rc<RefCell<GlobalVariable>>);

impl AsRef<Rc<RefCell<GlobalVariable>>> for GlobalVariableRef {
    fn as_ref(&self) -> &Rc<RefCell<GlobalVariable>> {
        &self.0
    }
}

impl Display for GlobalVariableRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow())
    }
}

impl GlobalVariableRef {
    pub fn new(variable: GlobalVariable) -> GlobalVariableRef {
        Self(Rc::new(RefCell::new(variable)))
    }
}

impl Typed for GlobalVariableRef {
    fn typed(&self) -> ty::TypeRef {
        self.as_ref().borrow().typed()
    }
}
