use crate::bitcode::r#type::Typed;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::convert::TryFrom;
use std::fmt::Display;
use std::ops::Deref;
use std::rc::Rc;

use crate::bitcode::attribute;
use crate::bitcode::instruction;
use crate::bitcode::local_variable;
use crate::bitcode::r#type as ty;
use crate::bitcode::record;
use crate::codes;
use crate::error;

/// (Global) Variable Information
#[derive(Debug, PartialEq, Eq)]
pub struct Function {
    strtab_offset: usize,
    strtab_size: usize,
    init_val_idx: usize,
    section: usize,

    pub identifier: String,
    pub parameters: Vec<local_variable::LocalVariableRef>,
    pub local_variables: VecDeque<local_variable::LocalVariableRef>,
    pub ty: ty::TypeRef,
    pub alignment: usize,
    pub linkage: codes::linkage_code::LinkageCode,
    pub constant: bool,
    pub visibility: codes::visibility_code::VisibilityCode,
    pub threadlocal: codes::threadlocal_code::ThreadlocalCode,
    pub unnamed_addr: codes::unnamed_addr_code::UnnamedAddrCode,
    pub externally_initialized: bool,
    pub dll_storage_class: codes::dll_storage_class_clode::DLLStorageClassCode,
    pub compat: usize,
    pub preemption_specifier: codes::preemption_specifier_code::PreemptionSpecifierCode,
    pub instructions: Vec<instruction::InstructionRef>,

    pub attributes: Vec<attribute::AttributeRef>,
    pub ret_attributes: Vec<attribute::AttributeRef>,
}

impl Function {
    pub fn set_identifier(&mut self, identifier: String) {
        self.identifier = identifier;
    }

    pub fn alloc_local_variable(&mut self, ty: ty::TypeRef) -> local_variable::LocalVariableRef {
        let local_variable = local_variable::LocalVariable {
            identifier: self.parameters.len() + self.local_variables.len(),
            ty,
            attributes: vec![],
        };
        let local_variable = local_variable::LocalVariableRef::new(local_variable);

        self.local_variables.push_front(local_variable.clone());
        local_variable
    }
}

impl Display for Function {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "@{}", self.identifier)
    }
}

impl
    TryFrom<(
        record::Record,
        &Vec<ty::TypeRef>,
        &Vec<Vec<attribute::AttributeGroupRef>>,
    )> for Function
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::Record,
            &Vec<ty::TypeRef>,
            &Vec<Vec<attribute::AttributeGroupRef>>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let types = value.1;
        let attributes = value.2;
        match record {
            record::Record::AbbreviatedRecord(record) => {
                Self::try_from((record, types, attributes))
            }
            record::Record::UnabbreviatedRecord(record) => {
                Self::try_from((record, types, attributes))
            }
        }
    }
}

impl
    TryFrom<(
        record::AbbreviatedRecord,
        &Vec<ty::TypeRef>,
        &Vec<Vec<attribute::AttributeGroupRef>>,
    )> for Function
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::AbbreviatedRecord,
            &Vec<ty::TypeRef>,
            &Vec<Vec<attribute::AttributeGroupRef>>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        todo!("TODO: Implement Function::try_from({})", record)
    }
}

impl
    TryFrom<(
        record::UnabbreviatedRecord,
        &Vec<ty::TypeRef>,
        &Vec<Vec<attribute::AttributeGroupRef>>,
    )> for Function
{
    type Error = error::JitError;

    fn try_from(
        value: (
            record::UnabbreviatedRecord,
            &Vec<ty::TypeRef>,
            &Vec<Vec<attribute::AttributeGroupRef>>,
        ),
    ) -> Result<Self, Self::Error> {
        let record = value.0;
        let types = value.1;
        let attrs = value.2;

        /* Try to parse strtab_offset */
        let strtab_offset = match record.operands.get(0) {
            Some(strtab_offset) => *strtab_offset,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read string table offset of function entry: {}",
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
                    "Unable to read string table size of function entry: {}",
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
                log::error!("Unable to read type index of function entry: {}", error);
                return Err(error);
            }
        };

        let ty = match types.get(type_idx) {
            Some(ty) => ty.clone(),
            None => {
                let error = error::JitError::UnknownType;
                log::error!("Unable to parse type of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to parse constant flag */
        let constant = match record.operands.get(3) {
            Some(type_idx) => *type_idx != 0,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to read constant flag of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to parse initial value idx */
        let init_val_idx = match record.operands.get(4) {
            Some(init_val_idx) => *init_val_idx,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read initial value idx of function entry: {}",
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
                log::error!("Unable to read linkage type of function entry: {}", error);
                return Err(error);
            }
        };
        let linkage = match codes::linkage_code::LinkageCode::try_from(linkage) {
            Ok(linkage) => linkage,
            Err(error) => {
                log::error!("Unable to parse linkage type of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to parse alignment */
        let alignment = match record.operands.get(6) {
            Some(alignment) => *alignment,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::warn!("Unable to read alignment of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to parse section */
        let section = match record.operands.get(7) {
            Some(section) => *section,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::warn!("Unable to read section of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to parse visibility */
        let visibility = match record.operands.get(8) {
            Some(visibility) => *visibility,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read visibility type of function entry: {}",
                    error
                );
                return Err(error);
            }
        };
        let visibility = match codes::visibility_code::VisibilityCode::try_from(visibility) {
            Ok(visibility) => visibility,
            Err(error) => {
                log::error!(
                    "Unable to parse visibility type of function entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse threadlocal */
        let threadlocal = match record.operands.get(9) {
            Some(threadlocal) => *threadlocal,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read threadlocal type of function entry: {}",
                    error
                );
                return Err(error);
            }
        };
        let threadlocal = match codes::threadlocal_code::ThreadlocalCode::try_from(threadlocal) {
            Ok(threadlocal) => threadlocal,
            Err(error) => {
                log::error!(
                    "Unable to parse threadlocal type of function entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse unnamed address */
        let unnamed_addr = match record.operands.get(10) {
            Some(unnamed_addr) => *unnamed_addr,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read unnamed_addr type of function entry: {}",
                    error
                );
                return Err(error);
            }
        };
        let unnamed_addr = match codes::unnamed_addr_code::UnnamedAddrCode::try_from(unnamed_addr) {
            Ok(unnamed_addr) => unnamed_addr,
            Err(error) => {
                log::error!(
                    "Unable to parse unnamed address of function entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse exernally initialized flag */
        let externally_initialized = match record.operands.get(11) {
            Some(externally_initialized) => *externally_initialized != 0,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read externally initialized flag of function entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse dll storage class */
        let dll_storage_class = match record.operands.get(12) {
            Some(dll_storage_class) => *dll_storage_class,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read DLL storage class type of function entry: {}",
                    error
                );
                return Err(error);
            }
        };
        let dll_storage_class = match codes::dll_storage_class_clode::DLLStorageClassCode::try_from(
            dll_storage_class,
        ) {
            Ok(dll_storage_class) => dll_storage_class,
            Err(error) => {
                log::error!(
                    "Unable to parse DLL storage class of function entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to parse compat */
        let compat = match record.operands.get(13) {
            Some(compat) => *compat,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!("Unable to read compat of function entry: {}", error);
                return Err(error);
            }
        };

        /* Try to attribute index */
        let attr_idx = match record.operands.get(14) {
            Some(attr_idx) => *attr_idx,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read attribute index of function entry: {}",
                    error
                );
                return Err(error);
            }
        };

        /* Try to preemption specifier */
        let preemption_specifier = match record.operands.get(12) {
            Some(preemption_specifier) => *preemption_specifier,
            None => {
                let error = error::JitError::InvalidRecordOperandNumber;
                log::error!(
                    "Unable to read DLL storage class type of function entry: {}",
                    error
                );
                return Err(error);
            }
        };
        let preemption_specifier =
            match codes::preemption_specifier_code::PreemptionSpecifierCode::try_from(
                preemption_specifier,
            ) {
                Ok(preemption_specifier) => preemption_specifier,
                Err(error) => {
                    log::error!(
                        "Unable to parse preemption specifier of function entry: {}",
                        error
                    );
                    return Err(error);
                }
            };

        /* Create parameter list */
        let mut params = Vec::new();
        match ty.deref() {
            ty::Type::Function { param_tys, .. } => {
                for param_ty in param_tys.iter() {
                    let parameter =
                        local_variable::LocalVariable::new(params.len(), param_ty.clone());
                    params.push(parameter);
                }
            }

            _ => {
                let error = error::JitError::UnknownType;
                log::error!("Unable to parse type of function parameter: {}", error);
                return Err(error);
            }
        }

        /* Add attributes */
        let mut attributes = Vec::new();
        let mut ret_attributes = Vec::new();
        if let Some(attrs) = attrs.get(attr_idx) {
            for attr in attrs.iter() {
                match attr.target {
                    attribute::AttributeGroupTarget::ReturnValue => {
                        ret_attributes.extend(attr.attributes.iter().cloned());
                    }
                    attribute::AttributeGroupTarget::Function => {
                        attributes.extend(attr.attributes.iter().cloned());
                    }
                    attribute::AttributeGroupTarget::Parameter(idx) => {
                        let parameter = match params.get_mut(idx) {
                            Some(parameter) => parameter,
                            None => {
                                let error = error::JitError::UnknownParameter;
                                log::error!(
                                    "Unable to assign attribute to function parameter: {}",
                                    error
                                );
                                return Err(error);
                            }
                        };

                        parameter.attributes.extend(attr.attributes.iter().cloned());
                    }
                }
            }
        }
        let mut parameters = Vec::new();
        for param in params {
            parameters.push(local_variable::LocalVariableRef::new(param));
        }

        Ok(Self {
            strtab_offset,
            strtab_size,
            init_val_idx,
            section,

            identifier: "?".to_string(),
            parameters,
            local_variables: VecDeque::new(),
            ty,
            alignment: 1 << (alignment - 1),
            linkage,
            constant,
            visibility,
            threadlocal,
            unnamed_addr,
            externally_initialized,
            dll_storage_class,
            compat,
            preemption_specifier,
            attributes,
            ret_attributes,
            instructions: vec![],
        })
    }
}

impl Typed for Function {
    fn typed(&self) -> ty::TypeRef {
        let ret_ty = match self.ty.as_ref() {
            ty::Type::Function { ret_ty, .. } => ret_ty.clone(),
            _ => panic!("Function type be must be an actual function"),
        };

        ret_ty
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionRef(Rc<RefCell<Function>>);

impl AsRef<Rc<RefCell<Function>>> for FunctionRef {
    fn as_ref(&self) -> &Rc<RefCell<Function>> {
        &self.0
    }
}

impl Display for FunctionRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.borrow())
    }
}

impl FunctionRef {
    pub fn new(variable: Function) -> FunctionRef {
        Self(Rc::new(RefCell::new(variable)))
    }
}

impl Typed for FunctionRef {
    fn typed(&self) -> ty::TypeRef {
        self.as_ref().borrow().typed()
    }
}
