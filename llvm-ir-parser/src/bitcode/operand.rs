use std::fmt::Display;

use crate::bitcode::constant;
use crate::bitcode::function;
use crate::bitcode::global_variable;
use crate::bitcode::local_variable;

/// (Local) Variable Information
#[derive(Debug, PartialEq, Clone)]
pub enum Operand {
    Constant(constant::ConstantRef),
    Function(function::FunctionRef),
    GlobalVariable(global_variable::GlobalVariableRef),
    LocalVariable(local_variable::LocalVariableRef),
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
