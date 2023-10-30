//! Abstraction of an operand.

use crate::bitcode::blocks::r#type::Typed;
use core::fmt::Display;

use crate::bitcode::blocks::constant;
use crate::bitcode::blocks::function;
use crate::bitcode::blocks::global_variable;
use crate::bitcode::blocks::r#type as ty;
use crate::bitcode::local_variable;
use crate::bitcode::reference;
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
            Operand::Function(operand) => operand.typed().as_ref().size(),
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
pub type OperandRef = reference::InternalReference<Operand>;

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
}
