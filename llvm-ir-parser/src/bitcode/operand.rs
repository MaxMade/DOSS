use crate::bitcode::blocks::r#type::Typed;
use crate::error;
use core::fmt::Display;

use crate::bitcode;
use crate::bitcode::blocks::constant;
use crate::bitcode::blocks::function;
use crate::bitcode::blocks::global_variable;
use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::local_variable;

use super::instructions::instruction;
use super::reference;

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

/// Shared (mutable) local variable reference.
pub type OperandRef = reference::Reference<Operand>;

impl bitcode::bitcode::Bitcode {
    /// Try to get operand from internal operand stack.
    ///
    /// * `idx`: Index of the referenced operand
    pub fn get_operand(&self, idx: usize) -> Option<OperandRef> {
        /* Zero is an invalid index */
        if idx == 0 {
            return None;
        }

        return self.operands.get(idx - 1).cloned();
    }

    /// Add operand to internal operand stack.
    ///
    /// * `operand`: New operand.
    pub fn add_operand(&mut self, operand: OperandRef) {
        self.operands.push_front(operand);
    }

    /// Try to get constant form internal operand stack
    ///
    /// * `idx`: Index of the referenced operand
    pub fn get_constant(&self, idx: usize) -> Option<constant::ConstantRef> {
        /* Zero is an invalid index */
        if idx == 0 {
            return None;
        }

        /* Catch out-of-bounds access */
        if idx >= self.operands.len() {
            return None;
        }

        /* Return shallow copy of constant (if possible) */
        if let Operand::Constant(constant) = &*self.operands[self.operands.len() - idx - 1].as_ref()
        {
            return Some(constant.clone());
        }

        /* Otherwise, return None */
        return None;
    }

    /// Add constant to internal operand stack.
    ///
    /// * `constant`: New constant
    pub fn add_constant(&mut self, constant: constant::ConstantRef) {
        self.operands
            .push_front(OperandRef::new(Operand::Constant(constant)));
    }

    /// Get plain operand from internal operand stack.
    ///
    /// This function resolves any implicit (non-plain) cast/getelementptr constant if necessary
    /// and return the associated global/local variable or constant.
    ///
    /// * `idx`: Index of the referenced operand
    /// * `context`: Type context.
    pub fn get_plain_operand(
        &mut self,
        idx: usize,
        context: ty::TypeRef,
    ) -> Result<OperandRef, error::JitError> {
        let operand = match self.get_operand(idx) {
            Some(operand) => operand,
            None => {
                let error = error::JitError::UnknownOperand;
                log::error!("Unable to get plain operand: {}", error);
                return Err(error);
            }
        };

        if let Operand::Constant(constant) = &*operand.as_ref() {
            match &*constant.as_ref() {
                constant::Constant::CeCast { .. } => {
                    /* Convert to explicit cast */
                    let instruction = match self.convert_implicit_cast(constant.clone(), context) {
                        Ok(instruction) => instruction,
                        Err(error) => {
                            log::error!(
                                "Unable to convert constant cast to explicit cast instruction: {}",
                                error
                            );
                            return Err(error);
                        }
                    };

                    /* Return destination variable of cast instruction */
                    match &*instruction.as_ref() {
                        instruction::Instruction::CastOp(instruction) => {
                            return Ok(instruction.dst_operand.clone());
                        }
                        _ => {
                            panic!("Result of Bitcode::convert_implicit_cast must be a cast instruction")
                        }
                    };
                }
                constant::Constant::CeInboundsGep { .. } => {
                    /* Convert to explicit getelementptr instruction */
                    let instruction = match self.convert_implicit_gep(constant.clone()) {
                        Ok(instruction) => instruction,
                        Err(error) => {
                            log::error!(
                                        "Unable to convert constant getelementptr to explicit getelementptr instruction: {}",
                                        error
                                    );
                            return Err(error);
                        }
                    };

                    /* Return destination variable of getelementptr instruction */
                    match &*instruction.as_ref() {
                        instruction::Instruction::Gep(instruction) => {
                            return Ok(instruction.dst_operand.clone());
                        }
                        _ => {
                            panic!("Result of Bitcode::convert_implicit_gep must be a getelementptr instruction")
                        }
                    };
                }
                _ => { /* Nothing to do here! */ }
            }
        }

        return Ok(operand);
    }
}
