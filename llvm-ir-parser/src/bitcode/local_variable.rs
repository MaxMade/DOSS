use std::fmt::Display;
use std::ops::Deref;
use std::rc::Rc;

use crate::bitcode::attribute;
use crate::bitcode::r#type as ty;
use crate::bitcode::r#type::Typed;

/// (Local) Variable Information
#[derive(Debug, PartialEq, Eq)]
pub struct LocalVariable {
    pub identifier: usize,
    pub ty: ty::TypeRef,
    pub attributes: Vec<attribute::AttributeRef>,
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

impl AsRef<LocalVariable> for LocalVariableRef {
    fn as_ref(&self) -> &LocalVariable {
        self.0.as_ref()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalVariableRef(Rc<LocalVariable>);

impl Deref for LocalVariableRef {
    type Target = LocalVariable;

    fn deref(&self) -> &LocalVariable {
        self.0.deref()
    }
}

impl Display for LocalVariableRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl LocalVariableRef {
    pub fn new(ty: LocalVariable) -> Self {
        Self(Rc::new(ty))
    }
}

impl Typed for LocalVariableRef {
    fn typed(&self) -> ty::TypeRef {
        self.as_ref().typed()
    }
}
