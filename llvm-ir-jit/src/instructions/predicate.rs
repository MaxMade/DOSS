//! Predicates for conditional

use core::fmt::Display;

/// Predicate
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Predicate {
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

impl Predicate {
    /// Get opposite [`Predicate`]
    pub fn negate(self) -> Self {
        match self {
            Predicate::Eq => Predicate::Ne,
            Predicate::Ne => Predicate::Eq,
            Predicate::Gt => Predicate::Le,
            Predicate::Ge => Predicate::Lt,
            Predicate::Lt => Predicate::Ge,
            Predicate::Le => Predicate::Gt,
        }
    }
}

impl Display for Predicate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Predicate::Eq => write!(f, "e"),
            Predicate::Ne => write!(f, "ne"),
            Predicate::Gt => write!(f, "g"),
            Predicate::Ge => write!(f, "ge"),
            Predicate::Lt => write!(f, "l"),
            Predicate::Le => write!(f, "le"),
        }
    }
}
