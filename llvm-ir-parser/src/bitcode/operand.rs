use crate::bitcode::blocks::r#type::Typed;
use core::fmt::Display;

use crate::bitcode::blocks::constant;
use crate::bitcode::blocks::function;
use crate::bitcode::blocks::global_variable;
use crate::bitcode::local_variable;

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
    Function(function::FunctionRef),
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
    pub fn size(&self) -> usize {
        match self {
            Operand::Constant(operand) => operand.as_ref().size(),
            Operand::Function(operand) => operand.typed().as_ref().size(),
            Operand::GlobalVariable(operand) => operand.as_ref().size(),
            Operand::LocalVariable(operand) => operand.as_ref().size(),
        }
    }

    #[allow(dead_code)]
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
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operand::Constant(operand) => write!(f, "{}", operand),
            Operand::Function(operand) => write!(f, "{}", operand),
            Operand::GlobalVariable(operand) => write!(f, "{}", operand),
            Operand::LocalVariable(operand) => write!(f, "{}", operand),
        }
    }
}

impl Typed for Operand {
    fn typed(&self) -> crate::bitcode::blocks::r#type::TypeRef {
        match self {
            Operand::Constant(entry) => entry.typed(),
            Operand::Function(entry) => entry.typed(),
            Operand::GlobalVariable(entry) => entry.typed(),
            Operand::LocalVariable(entry) => entry.typed(),
        }
    }
}
