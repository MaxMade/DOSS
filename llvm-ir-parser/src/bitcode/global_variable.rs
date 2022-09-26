use crate::bitcode::operand;
use crate::bitcode::r#type::Typed;
use std::cell::RefCell;
use std::convert::TryFrom;
use std::fmt::Display;
use std::marker::PhantomData;
use std::rc::Rc;

use crate::bitcode::r#type as ty;
use crate::bitcode::record;
use crate::codes;
use crate::error;

use crate::bitcode::bitcode;
use crate::bitcode::record::ProcessRecord;

/// (Global) Variable Information
#[derive(Debug, PartialEq, Eq)]
pub struct GlobalVariable {
    pub(in crate::bitcode) strtab_offset: usize,
    pub(in crate::bitcode) strtab_size: usize,
    pub(in crate::bitcode) init_val_idx: usize,
    pub(in crate::bitcode) section: usize,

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

impl ProcessRecord<GlobalVariable> for bitcode::Bitcode {
    fn process_unabbrev_record(
        &mut self,
        record: record::UnabbreviatedRecord,
    ) -> Result<std::marker::PhantomData<GlobalVariable>, error::JitError> {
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

        let ty = match self.types.get(type_idx) {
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

        let global_variable = GlobalVariable {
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
        };

        log::info!(
            "Global Variable: {} = {} {}, align {}",
            global_variable,
            global_variable.linkage,
            global_variable.ty,
            global_variable.alignment
        );

        let global_variable = GlobalVariableRef::new(global_variable);
        self.global_variables.push(global_variable.clone());
        self.operands
            .push_front(operand::Operand::GlobalVariable(global_variable));

        return Ok(PhantomData::default());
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
