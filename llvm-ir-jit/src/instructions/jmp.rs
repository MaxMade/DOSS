//! `JMPcc` instructions

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `JMPcc` instructions
#[derive(Debug, Clone)]
pub struct Jmp {
    idx: usize,

    /// Jump target
    target: Operand,
    /// Optional condition.
    condition: Option<Operand>,
    /// Jump Predicate
    predicate: Predicate,
}

/// Jump predicate
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Predicate {
    /// Unconditional.
    Unconditional,
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// Greater than.
    Gt,
    /// Greater or equal.
    Ge,
    /// Less than.
    Lt,
    /// Less or equal.
    Le,
}

impl Display for Predicate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Predicate::Unconditional => write!(f, "Unconditional"),
            Predicate::Eq => write!(f, "e"),
            Predicate::Ne => write!(f, "ne"),
            Predicate::Gt => write!(f, "g"),
            Predicate::Ge => write!(f, "ge"),
            Predicate::Lt => write!(f, "l"),
            Predicate::Le => write!(f, "le"),
        }
    }
}

impl Display for Jmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(condition) = &self.condition {
            assert!(self.predicate != Predicate::Unconditional);
            write!(
                f,
                "j{} {} (using {})",
                self.predicate, self.target, condition
            )
        } else {
            assert!(self.predicate == Predicate::Unconditional);
            write!(f, "jmp {}", self.target)
        }
    }
}

impl Jmp {
    /// Create a new lowered, unconditional `Jmp` instruction.
    pub const fn new_unconditional(target: Operand) -> Self {
        Self {
            idx: 0,
            target,
            condition: None,
            predicate: Predicate::Unconditional,
        }
    }

    /// Create a new lowered, unconditional `Jmp` instruction.
    pub const fn new_conditional(
        target: Operand,
        condition: Operand,
        predicate: Predicate,
    ) -> Self {
        Self {
            idx: 0,
            target,
            condition: Some(condition),
            predicate,
        }
    }
    /// Get target operand
    pub fn get_target(&self) -> Operand {
        self.target.clone()
    }

    /// Get condition operand
    pub fn get_condition(&self) -> Option<Operand> {
        self.condition.clone()
    }

    /// Get predicate
    pub fn get_predicate(&self) -> Predicate {
        self.predicate
    }

    /// Set target operand
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Set condition operand
    pub fn set_condition(&mut self, condition: Option<Operand>) {
        self.condition = condition;
    }

    /// Set predicate
    pub fn set_predicate(&mut self, predicate: Predicate) {
        self.predicate = predicate;
    }
}

impl LoweredInstruction for Jmp {
    fn is_terminator(&self) -> bool {
        true
    }

    fn get_idx(&self) -> usize {
        self.idx
    }

    fn set_idx(&mut self, idx: usize) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        None
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        self.condition.clone()
    }
}
