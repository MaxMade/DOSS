use std::fmt::Display;

use crate::bitcode::attribute;
use crate::bitcode::r#type as ty;
use crate::bitcode::r#type::Typed;
use crate::bitcode::reference;

/// (Local) Variable Information
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct LocalVariable {
    pub identifier: usize,
    pub ty: ty::TypeRef,
    pub attributes: Vec<attribute::Attribute>,
}

impl Display for LocalVariable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "%{}", self.identifier)
    }
}

impl LocalVariable {
    pub fn new(identifier: usize, ty: ty::TypeRef) -> Self {
        Self {
            identifier,
            ty,
            attributes: Vec::new(),
        }
    }
}

impl Typed for LocalVariable {
    fn typed(&self) -> ty::TypeRef {
        self.ty.clone()
    }
}

pub type LocalVariableRef = reference::Reference<LocalVariable>;

impl Typed for LocalVariableRef {
    fn typed(&self) -> ty::TypeRef {
        self.as_ref().typed()
    }
}
