//! Local variable.

use alloc::vec::Vec;
use core::fmt::Display;
use core::hash::Hash;

use crate::bitcode::attribute;
use crate::bitcode::r#type as ty;
use crate::bitcode::r#type::Typed;
use crate::bitcode::reference;
use crate::error;

/// Local Variable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalVariable {
    /// Function-specific identifier
    pub identifier: usize,
    /// Variable type.
    pub ty: ty::TypeRef,
    /// Attribute list of variable.
    pub attributes: Vec<attribute::Attribute>,
}

impl PartialOrd for LocalVariable {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Ord for LocalVariable {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

impl Hash for LocalVariable {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identifier.hash(state)
    }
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
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    ///
    /// let ty = TypeRef::new(Type::Integer { width: 32 });
    /// let local_variable = LocalVariableRef::new(LocalVariable::new(0, ty).unwrap());
    /// ```
    pub fn new(identifier: usize, ty: ty::TypeRef) -> Result<Self, error::ParserError> {
        Ok(Self {
            identifier,
            ty,
            attributes: Vec::new(),
        })
    }

    /// Determine size of `LocalVariable`.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    ///
    /// let ty = TypeRef::new(Type::Integer { width: 32 });
    /// let local_variable = LocalVariableRef::new(LocalVariable::new(0, ty).unwrap());
    /// assert!(local_variable.as_ref().size() == 4);
    /// ```
    ///
    /// # Panics
    /// This function will invoke `Type::size()` to determine the size of the local variable which
    /// may panics.
    /// For more details, see [Type::size](crate::bitcode::type::Type::size)).
    pub fn size(&self) -> usize {
        return self.ty.as_ref().size();
    }

    /// Determine alignment of `LocalVariable`.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::local_variable::{LocalVariable,LocalVariableRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    ///
    /// let ty = TypeRef::new(Type::Integer { width: 8 });
    /// let local_variable = LocalVariableRef::new(LocalVariable::new(0, ty).unwrap());
    /// assert!(local_variable.as_ref().alignment() == 1);
    /// ```
    ///
    /// # Panics
    /// This function will invoke `Type::alignment()` to determine the alignment of the local variable which
    /// may panics.
    /// For more details, see [Type::size](crate::bitcode::type::Type::size)).
    pub fn alignment(&self) -> usize {
        for attribute in &self.attributes {
            if let attribute::Attribute::Alignment { alignment } = attribute {
                return *alignment;
            }
        }

        return self.ty.as_ref().alignment();
    }
}

impl Typed for LocalVariable {
    fn typed(&self) -> ty::TypeRef {
        self.ty.clone()
    }
}

/// Shared local variable reference.
pub type LocalVariableRef = reference::Reference<LocalVariable>;
