use crate::bitcode::blocks::r#type::Typed;
use crate::error;
use core::fmt::Display;

use crate::bitcode::blocks::constant;
use crate::bitcode::blocks::function;
use crate::bitcode::blocks::global_variable;
use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::local_variable;

use crate::parser::bitcode_reader;

use super::instructions::instruction;
use super::reference;

/// Instruction Operand
///
/// Each instruction operand is either a constant, function, global variable or local varible.
/// Internally, all operands are organizied in form of a stack.
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Operand {
    /// Uninitialized operand.
    ///
    /// The LLVM specification allows forward-references to (yet) non-existing operands. Therefore,
    /// the parser will make use of this special operand type to resolve the actual target at some
    /// later point where all operands are known.
    __UNINITIALIZED,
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
            Operand::__UNINITIALIZED => panic!("Unable to determine size of '__UNINITIALIZED'!"),
            Operand::Constant(operand) => operand.as_ref().size(),
            Operand::Function(operand) => operand.typed().as_ref().size(),
            Operand::GlobalVariable(operand) => operand.as_ref().size(),
            Operand::LocalVariable(operand) => operand.as_ref().size(),
        }
    }

    pub fn alignment(&self) -> usize {
        match self {
            Operand::__UNINITIALIZED => {
                panic!("Unable to determine alignment of '__UNINITIALIZED'!")
            }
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
            Operand::__UNINITIALIZED => write!(f, "__UNINITIALIZED",),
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
            Operand::__UNINITIALIZED => ty::TypeRef::new(ty::Type::__UNINITIALIZED),
            Operand::Constant(entry) => entry.typed(),
            Operand::Function(entry) => entry.typed(),
            Operand::GlobalVariable(entry) => entry.typed(),
            Operand::LocalVariable(entry) => entry.typed(),
        }
    }
}

/// Shared (mutable) local variable reference.
pub type OperandRef = reference::Reference<Operand>;

impl<'a> bitcode_reader::BitcodeReader<'a> {
    /// Try to get operand from internal operand stack.
    ///
    /// * `idx`: 1-based index of the referenced operand
    pub(crate) fn get_or_create_operand_rev(&mut self, idx: isize) -> Option<OperandRef> {
        /* Zero is an invalid index */
        if idx == 0 {
            return None;
        }

        /* Handle normal reference */

        if idx > 0 {
            let idx = idx as usize;
            return self.operands.get(self.current_operand_idx - idx).cloned();
        }

        /* Otherwise, handle forward reference */

        // Add new default entry (if necessary)
        let idx = (-idx) as usize;
        while self.current_operand_idx + idx >= self.operands.len() {
            self.operands
                .push(OperandRef::new(Operand::__UNINITIALIZED));
        }

        /* Return forward reference */
        return self.operands.get(self.current_operand_idx + idx).cloned();
    }

    /// Add operand to internal operand stack.
    ///
    /// * `operand`: New operand.
    pub(crate) fn add_operand(&mut self, operand: Operand) -> OperandRef {
        // Add new default entry (if necessary)
        while self.current_operand_idx >= self.operands.len() {
            self.operands
                .push(OperandRef::new(Operand::__UNINITIALIZED));
        }

        // Update entry
        *self.operands[self.current_operand_idx].as_mut() = operand;
        let ret = self.operands[self.current_operand_idx].clone();

        // Increment operand index
        self.current_operand_idx += 1;

        return ret;
    }

    /// Try to get constant form internal operand stack
    ///
    /// * `idx`: Index of the referenced operand
    pub(crate) fn get_or_create_operand(&mut self, idx: usize) -> OperandRef {
        // In case of a forward reference, create default value entry
        while idx >= self.operands.len() {
            self.operands
                .push(OperandRef::new(Operand::__UNINITIALIZED));
        }

        /* Return shallow copy of constant (if possible) */
        return self.operands[idx].clone();
    }

    /// Add constant to internal operand stack.
    ///
    /// * `constant`: New constant
    pub(crate) fn add_constant(&mut self, constant: constant::ConstantRef) {
        self.add_operand(Operand::Constant(constant));
    }

    /// Get plain operand from internal operand stack.
    ///
    /// This function resolves any implicit (non-plain) cast/getelementptr constant if necessary
    /// and return the associated global/local variable or constant.
    ///
    /// * `idx`: Index of the referenced operand
    /// * `context`: Type context.
    #[allow(dead_code)]
    pub(crate) fn get_plain_operand(
        &mut self,
        idx: isize,
        context: ty::TypeRef,
    ) -> Result<OperandRef, error::ParserError> {
        let operand = match self.get_or_create_operand_rev(idx) {
            Some(operand) => operand,
            None => {
                let error = error::ParserError::UnknownOperand;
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
