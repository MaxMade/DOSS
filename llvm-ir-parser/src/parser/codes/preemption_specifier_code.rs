//! Preemption Specifier.

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Preemption Specifier.
///
/// See [Runtime Preemption Specifiers](https://llvm.org/docs/LangRef.html#runtime-preemption-specifiers).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum PreemptionSpecifierCode {
    /// Indicates that the function or variable may be replaced by a symbol from outside the linkage unit at runtime.
    DSOPreemptable = 0,
    /// The compiler may assume that a function or variable marked as `dso_local` will resolve to a symbol within the same linkage unit. Direct access will be generated even if the definition is not within this compilation unit.
    DSOLocal = 1,
}

impl Display for PreemptionSpecifierCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PreemptionSpecifierCode::DSOPreemptable => write!(f, "dso_preemptable"),
            PreemptionSpecifierCode::DSOLocal => write!(f, "dso_local"),
        }
    }
}

impl TryFrom<usize> for PreemptionSpecifierCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::DSOPreemptable as usize {
            Ok(Self::DSOPreemptable)
        } else if value == Self::DSOLocal as usize {
            Ok(Self::DSOLocal)
        } else {
            let error = error::ParserError::InvalidPreemptionSpecifierCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
