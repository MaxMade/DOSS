use std::fmt::Display;

use crate::bitcode::attribute;
use crate::bitcode::r#type as ty;
use crate::bitcode::r#type::Typed;
use crate::bitcode::reference;
use crate::bitcode::value;
use crate::error;

/// Local Variable.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct LocalVariable {
    /// Function-specific identifier
    pub identifier: usize,
    /// Variable type.
    pub ty: ty::TypeRef,
    /// Attribute list of variable.
    pub attributes: Vec<attribute::Attribute>,
    /// Value of variable.
    pub value: value::ValueRef,
}

impl Display for LocalVariable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "%{}", self.identifier)
    }
}

impl LocalVariable {
    /// Create a new local variable.
    ///
    /// * `identifier`: Variable identifier
    /// * `ty`: Variable type
    pub fn new(identifier: usize, ty: ty::TypeRef) -> Result<Self, error::JitError> {
        let value = match value::Value::try_from(ty.clone()) {
            Ok(value) => value,
            Err(error) => {
                log::error!("Unable to create new local variable: {}", error);
                return Err(error);
            }
        };
        let value = value::ValueRef::new(value);
        Ok(Self {
            identifier,
            ty,
            attributes: Vec::new(),
            value,
        })
    }
}

impl Typed for LocalVariable {
    fn typed(&self) -> ty::TypeRef {
        self.ty.clone()
    }
}

/// Shared (mutable) local variable reference.
pub type LocalVariableRef = reference::Reference<LocalVariable>;

impl Typed for LocalVariableRef {
    fn typed(&self) -> ty::TypeRef {
        self.as_ref().typed()
    }
}
