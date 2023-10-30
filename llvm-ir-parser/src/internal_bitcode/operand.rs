//! Abstraction of an operand.

use crate::internal_bitcode::blocks::r#type::InternalTyped;
use core::fmt::Display;

use crate::internal_bitcode::blocks::constant;
use crate::internal_bitcode::blocks::function;
use crate::internal_bitcode::blocks::global_variable;
use crate::internal_bitcode::blocks::r#type as ty;
use crate::internal_bitcode::local_variable;
use crate::internal_bitcode::reference;
use crate::parser::bitcode_reader;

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
    /// See [Constant](crate::internal_bitcode::blocks::constant::Constant).
    Constant(constant::ConstantInternalRef),
    /// Function.
    ///
    /// See [Function](crate::internal_bitcode::blocks::function::Function).
    Function(function::FunctionInternalRef),
    /// Global Variable.
    ///
    /// See [Constant](crate::internal_bitcode::blocks::global_variable::GlobalVariable).
    GlobalVariable(global_variable::GlobalVariableInternalRef),
    /// Local Variable.
    ///
    /// See [Constant](crate::internal_bitcode::local_variable::LocalVariable).
    LocalVariable(local_variable::LocalVariableInternalRef),
}

impl Operand {
    /// Get size (in bytes) of operand.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::operand::{Operand, OperandRef};
    /// use llvm_ir_parser::bitcode::blocks::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::blocks::r#type::{Type,TypeRef};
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
            Operand::__UNINITIALIZED => panic!("Unable to determine size of '__UNINITIALIZED'!"),
            Operand::Constant(operand) => operand.as_ref().size(),
            Operand::Function(operand) => operand.internal_typed().as_ref().size(),
            Operand::GlobalVariable(operand) => operand.as_ref().size(),
            Operand::LocalVariable(operand) => operand.as_ref().size(),
        }
    }

    /// Get alignment of operand.
    ///
    /// # Examples
    /// ```
    /// use llvm_ir_parser::bitcode::operand::{Operand, OperandRef};
    /// use llvm_ir_parser::bitcode::blocks::constant::{Constant,ConstantRef};
    /// use llvm_ir_parser::bitcode::blocks::r#type::{Type,TypeRef};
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

impl InternalTyped for Operand {
    fn internal_typed(&self) -> crate::internal_bitcode::blocks::r#type::TypeInternalRef {
        match self {
            Operand::__UNINITIALIZED => ty::TypeInternalRef::new(ty::Type::__UNINITIALIZED),
            Operand::Constant(entry) => entry.internal_typed(),
            Operand::Function(entry) => entry.internal_typed(),
            Operand::GlobalVariable(entry) => entry.internal_typed(),
            Operand::LocalVariable(entry) => entry.internal_typed(),
        }
    }
}

/// Shared (mutable) local variable reference.
pub type OperandInternalRef = reference::InternalReference<Operand>;

/// Shared (mutable) local variable reference.
pub type OperandRef = reference::Reference<Operand>;

impl TryFrom<OperandInternalRef> for local_variable::LocalVariableInternalRef {
    type Error = ();

    fn try_from(value: OperandInternalRef) -> Result<Self, Self::Error> {
        match &*value.as_ref() {
            Operand::LocalVariable(local_variable) => Ok(local_variable.clone()),
            _ => Err(()),
        }
    }
}

impl TryFrom<OperandInternalRef> for global_variable::GlobalVariableInternalRef {
    type Error = ();

    fn try_from(value: OperandInternalRef) -> Result<Self, Self::Error> {
        match &*value.as_ref() {
            Operand::GlobalVariable(global_variable) => Ok(global_variable.clone()),
            _ => Err(()),
        }
    }
}

impl TryFrom<OperandInternalRef> for constant::ConstantInternalRef {
    type Error = ();

    fn try_from(value: OperandInternalRef) -> Result<Self, Self::Error> {
        match &*value.as_ref() {
            Operand::Constant(constant) => Ok(constant.clone()),
            _ => Err(()),
        }
    }
}

impl<'a> bitcode_reader::BitcodeReader<'a> {
    /// Try to get operand from internal operand stack.
    ///
    /// * `idx`: 1-based index of the referenced operand
    pub(crate) fn get_or_create_operand_rev(&mut self, idx: isize) -> Option<OperandInternalRef> {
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
                .push(OperandInternalRef::new(Operand::__UNINITIALIZED));
        }

        /* Return forward reference */
        return self.operands.get(self.current_operand_idx + idx).cloned();
    }

    /// Add operand to internal operand stack.
    ///
    /// * `operand`: New operand.
    pub(crate) fn add_operand(&mut self, operand: Operand) -> OperandInternalRef {
        // Add new default entry (if necessary)
        while self.current_operand_idx >= self.operands.len() {
            self.operands
                .push(OperandInternalRef::new(Operand::__UNINITIALIZED));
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
    pub(crate) fn get_or_create_operand(&mut self, idx: usize) -> OperandInternalRef {
        // In case of a forward reference, create default value entry
        while idx >= self.operands.len() {
            self.operands
                .push(OperandInternalRef::new(Operand::__UNINITIALIZED));
        }

        /* Return shallow copy of constant (if possible) */
        return self.operands[idx].clone();
    }

    /// Add constant to internal operand stack.
    ///
    /// * `constant`: New constant
    pub(crate) fn add_constant(&mut self, constant: constant::ConstantInternalRef) {
        self.add_operand(Operand::Constant(constant));
    }
}
