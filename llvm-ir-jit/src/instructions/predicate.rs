//! Predicates for conditional

use core::fmt::Display;

/// Predicate
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Predicate {
    /// True.
    True,
    /// False.
    False,
    /// Equal.
    Eq,
    /// Not equal.
    Ne,
    /// (Signed) Greater than.
    SGt,
    /// (Signed) Greater or equal.
    SGe,
    /// (Signed) Less than.
    SLt,
    /// (Signed) Less or equal.
    SLe,
    /// (Unsigned) Greater than.
    UGt,
    /// (Unsigned) Greater or equal.
    UGe,
    /// (Unsigned) Less than.
    ULt,
    /// (Unsigned) Less or equal.
    ULe,
}

impl Predicate {
    /// Get opposite [`Predicate`]
    pub fn negate(&self) -> Self {
        match self {
            Predicate::True => Predicate::False,
            Predicate::False => Predicate::True,
            Predicate::Eq => Predicate::Ne,
            Predicate::Ne => Predicate::Eq,
            Predicate::SGt => Predicate::SLe,
            Predicate::SGe => Predicate::SLt,
            Predicate::SLt => Predicate::SGe,
            Predicate::SLe => Predicate::SGt,
            Predicate::UGt => Predicate::ULe,
            Predicate::UGe => Predicate::ULt,
            Predicate::ULt => Predicate::UGe,
            Predicate::ULe => Predicate::UGt,
        }
    }
}

impl Display for Predicate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Predicate::Eq => write!(f, "e"),
            Predicate::Ne => write!(f, "ne"),
            Predicate::SGt => write!(f, "sg"),
            Predicate::SGe => write!(f, "sge"),
            Predicate::SLt => write!(f, "sl"),
            Predicate::SLe => write!(f, "sle"),
            Predicate::UGt => write!(f, "ugt"),
            Predicate::UGe => write!(f, "uge"),
            Predicate::ULt => write!(f, "ul"),
            Predicate::ULe => write!(f, "ule"),
            Predicate::True => write!(f, "true"),
            Predicate::False => write!(f, "false"),
        }
    }
}
