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
