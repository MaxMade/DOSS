//! Debug Emission Kind.

use core::fmt::Display;

use crate::error;

/// Debug Emission Kind.
///
/// See [`DebugInfoMetadata.h`](https://github.com/llvm-mirror/llvm/blob/2c4ca6832fa6b306ee6a7010bfb80a3f2596f824/include/llvm/IR/DebugInfoMetadata.h#L1120)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DebugEmissionKind {
    /// No debug information.
    NoDebug = 0,
    /// Full debug information.
    FullDebug = 1,
    /// Source line debug information.
    LineTablesOnly = 2,
    /// Only debug directives.
    DebugDirectivesOnly = 3,
}

impl Display for DebugEmissionKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DebugEmissionKind::NoDebug => write!(f, "NoDebug"),
            DebugEmissionKind::FullDebug => write!(f, "FullDebug"),
            DebugEmissionKind::LineTablesOnly => write!(f, "LineTablesOnly"),
            DebugEmissionKind::DebugDirectivesOnly => write!(f, "DebugDirectivesOnly"),
        }
    }
}

impl TryFrom<usize> for DebugEmissionKind {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::NoDebug as usize {
            return Ok(Self::NoDebug);
        } else if value == Self::FullDebug as usize {
            return Ok(Self::FullDebug);
        } else if value == Self::LineTablesOnly as usize {
            return Ok(Self::LineTablesOnly);
        } else if value == Self::DebugDirectivesOnly as usize {
            return Ok(Self::DebugDirectivesOnly);
        } else {
            let error = error::ParserError::InvalidEmissionKindCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
