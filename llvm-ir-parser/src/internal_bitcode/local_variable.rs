//! (Internal) Local variable.

use alloc::vec::Vec;
use core::fmt::Display;

use crate::error;
use crate::internal_bitcode::bitcode::Bitcode;
use crate::internal_bitcode::blocks::attribute;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::blocks::r#type::InternalTyped;
use crate::internal_bitcode::reference;

/// Local Variable.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct LocalVariable {
    /// Function-specific identifier
    pub identifier: usize,
    /// Variable type.
    pub ty: ty::TypeInternalRef,
    /// Attribute list of variable.
    pub attributes: Vec<attribute::Attribute>,
}

impl Display for LocalVariable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "%{}", self.identifier)
    }
}

impl LocalVariable {
    /// Create a new local variable.
    ///
    /// * `identifier`: Variable identifier
    /// * `ty`: Variable type
    ///
    pub fn new(identifier: usize, ty: ty::TypeInternalRef) -> Result<Self, error::ParserError> {
        Ok(Self {
            identifier,
            ty,
            attributes: Vec::new(),
        })
    }
}

impl InternalTyped for LocalVariable {
    fn typed(&self, _: &Bitcode) -> ty::TypeInternalRef {
        self.ty.clone()
    }
}

/// Shared (mutable) local variable reference.
pub type LocalVariableInternalRef = reference::InternalReference<LocalVariable>;
