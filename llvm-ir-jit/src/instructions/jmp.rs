//! `JMPcc` instructions

use core::fmt::Display;

use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `JMPcc` instructions
#[derive(Debug, Clone)]
pub struct Jmp {
    pub idx: usize,

    /// Jump target
    pub target: Operand,
    /// Optional condition.
    pub condition: Option<Operand>,
    /// Jump Predicate
    pub predicate: Predicate,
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
}
