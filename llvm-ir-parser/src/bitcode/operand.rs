//! Abstraction of an operand.

use core::fmt::Display;

use crate::bitcode::constant;
use crate::bitcode::function;
use crate::bitcode::global_variable;
use crate::bitcode::local_variable;
use crate::bitcode::r#type as ty;
use crate::bitcode::r#type::Typed;
use crate::bitcode::reference;

/// Instruction Operand
///
/// Each instruction operand is either a constant, function, global variable or local varible.
/// Internally, all operands are organizied in form of a stack.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Operand {
    /// Constant.
    ///
    /// See [Constant](crate::bitcode::blocks::constant::Constant).
    Constant(constant::ConstantRef),
    /// Function.
    ///
    /// See [Function](crate::bitcode::blocks::function::Function).
    Function(function::FunctionWeakRef),
    /// Global Variable.
    ///
    /// See [Constant](crate::bitcode::blocks::global_variable::GlobalVariable).
    GlobalVariable(global_variable::GlobalVariableRef),
    /// Local Variable.
    ///
    /// See [Constant](crate::bitcode::local_variable::LocalVariable).
    LocalVariable(local_variable::LocalVariableRef),
}

impl Operand {
    /// Get size (in bytes) of operand.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::operand::{Operand, OperandRef};
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    ///
    /// let ty = TypeRef::new(Type::Integer { width: 32 });
    /// let constant = ConstantRef::new(Constant::Integer { ty, value: 42 });
    /// let operand = OperandRef::new(Operand::Constant(constant));
    /// assert!(operand.as_ref().size() == 4);
    /// ```
    ///
    /// # Panics
    /// This function will panic if `Operand::__UNINITIALIZED` is passed.
    pub fn size(&self) -> usize {
        match self {
            Operand::Constant(operand) => operand.as_ref().size(),
            Operand::Function(operand) => operand.upgrade().unwrap().typed().as_ref().size(),
            Operand::GlobalVariable(operand) => operand.as_ref().size(),
            Operand::LocalVariable(operand) => operand.as_ref().size(),
        }
    }

    /// Get alignment of operand.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::operand::{Operand, OperandRef};
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    ///
    /// let ty = TypeRef::new(Type::Integer { width: 8 });
    /// let constant = ConstantRef::new(Constant::Integer { ty, value: 42 });
    /// let operand = OperandRef::new(Operand::Constant(constant));
    /// assert!(operand.as_ref().alignment() == 1);
    /// ```
    ///
    /// # Panics
    /// This function will panic if `Operand::__UNINITIALIZED` is passed.
    pub fn alignment(&self) -> usize {
        match self {
            Operand::Constant(operand) => operand.as_ref().alignment(),
            Operand::Function(_) => panic!("Unable to determine alignment of Function"),
            Operand::GlobalVariable(operand) => operand.as_ref().alignment(),
            Operand::LocalVariable(operand) => operand.as_ref().alignment(),
        }
    }
}

impl Display for Operand {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Operand::Constant(operand) => write!(f, "{}", operand),
            Operand::Function(operand) => write!(f, "{}", operand),
            Operand::GlobalVariable(operand) => write!(f, "{}", operand),
            Operand::LocalVariable(operand) => write!(f, "{}", operand),
        }
    }
}

impl Typed for Operand {
    fn typed(&self) -> ty::TypeRef {
        match self {
            Operand::Constant(entry) => entry.typed(),
            Operand::Function(entry) => entry.upgrade().unwrap().typed(),
            Operand::GlobalVariable(entry) => entry.typed(),
            Operand::LocalVariable(entry) => entry.typed(),
        }
    }
}

/// Shared (mutable) local variable reference.
pub type OperandRef = reference::Reference<Operand>;

impl TryFrom<OperandRef> for local_variable::LocalVariableRef {
    type Error = ();

    fn try_from(value: OperandRef) -> Result<Self, Self::Error> {
        match &*value.as_ref() {
            Operand::LocalVariable(local_variable) => Ok(local_variable.clone()),
            _ => Err(()),
        }
    }
}

impl TryFrom<OperandRef> for global_variable::GlobalVariableRef {
    type Error = ();

    fn try_from(value: OperandRef) -> Result<Self, Self::Error> {
        match &*value.as_ref() {
            Operand::GlobalVariable(global_variable) => Ok(global_variable.clone()),
            _ => Err(()),
        }
    }
}

impl TryFrom<OperandRef> for constant::ConstantRef {
    type Error = ();

    fn try_from(value: OperandRef) -> Result<Self, Self::Error> {
        match &*value.as_ref() {
            Operand::Constant(constant) => Ok(constant.clone()),
            _ => Err(()),
        }
    }
}
