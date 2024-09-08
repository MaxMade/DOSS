//! Abstraction of an operand.

use core::fmt::Display;

use crate::bitcode::constant;
use crate::bitcode::function;
use crate::bitcode::global_variable;
use crate::bitcode::local_variable;
use crate::bitcode::metadata;
use crate::bitcode::r#type as ty;
use crate::bitcode::r#type::Typed;

/// Instruction Operand
///
/// Each instruction operand is either a constant, function, global variable or local varible.
/// Internally, all operands are organizied in form of a stack.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Operand {
    /// Constant.
    ///
    /// See [Constant](crate::bitcode::constant::Constant).
    Constant(constant::ConstantRef),
    /// Function.
    ///
    /// See [Function](crate::bitcode::function::Function).
    Function(function::FunctionWeakRef),
    /// Global Variable.
    ///
    /// See [Constant](crate::bitcode::global_variable::GlobalVariable).
    GlobalVariable(global_variable::GlobalVariableRef),
    /// Local Variable.
    ///
    /// See [Constant](crate::bitcode::local_variable::LocalVariable).
    LocalVariable(local_variable::LocalVariableRef),
    /// Metadata.
    ///
    /// See [Metadata](crate::bitcode::metadata::Metadata).
    Metadata(metadata::MetadataRef),
}

impl Operand {
    /// Get size (in bytes) of operand.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::operand::Operand;
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    ///
    /// let ty = TypeRef::new(Type::Integer { width: 32 });
    /// let constant = ConstantRef::new(Constant::Integer { ty, value: 42 });
    /// let operand = Operand::Constant(constant);
    /// assert!(operand.size() == 4);
    /// ```
    ///
    /// # Panics
    /// This function will panic if `Operand::__UNINITIALIZED` is passed.
    pub fn size(&self) -> usize {
        match self {
            Operand::Constant(operand) => operand.size(),
            Operand::Function(operand) => operand.upgrade().unwrap().typed().as_ref().size(),
            Operand::GlobalVariable(operand) => operand.size(),
            Operand::LocalVariable(operand) => operand.size(),
            Operand::Metadata(operand) => panic!("Unable to determine size of '{}'!", operand),
        }
    }

    /// Get alignment of operand.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::operand::Operand;
    /// use llvm_ir_parser::bitcode::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::r#type::{Type,TypeRef};
    ///
    /// let ty = TypeRef::new(Type::Integer { width: 8 });
    /// let constant = ConstantRef::new(Constant::Integer { ty, value: 42 });
    /// let operand = Operand::Constant(constant);
    /// assert!(operand.alignment() == 1);
    /// ```
    ///
    /// # Panics
    /// This function will panic if `Operand::__UNINITIALIZED` is passed.
    pub fn alignment(&self) -> usize {
        match self {
            Operand::Constant(operand) => operand.alignment(),
            Operand::Function(_) => panic!("Unable to determine alignment of Function"),
            Operand::GlobalVariable(operand) => operand.alignment(),
            Operand::LocalVariable(operand) => operand.alignment(),
            Operand::Metadata(operand) => panic!("Unable to determine alignment of '{}'!", operand),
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
            Operand::Metadata(operand) => write!(f, "{}", operand),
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
            Operand::Metadata(entry) => panic!("Unable to determine type of '{}'!", entry),
        }
    }
}
