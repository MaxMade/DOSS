//! Visibility.

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Visibility.
///
/// See [Visibility Styles](https://llvm.org/docs/LangRef.html#visibility-styles).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum VisibilityCode {
    /// `Default` visibility of the target object file format.
    Default = 0,
    /// Global variables and functions with `Hidden` visibility are not placed into the dynamic
    /// symbol table.
    Hidden = 1,
    /// Global variables and functions with `Hidden` visibility are placed into the dynamic
    /// symbol table.
    Protected = 2,
}

impl Display for VisibilityCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            VisibilityCode::Default => write!(f, "global"),
            VisibilityCode::Hidden => write!(f, "hidden"),
            VisibilityCode::Protected => write!(f, "protected"),
        }
    }
}

impl TryFrom<usize> for VisibilityCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Default as usize {
            Ok(Self::Default)
        } else if value == Self::Hidden as usize {
            Ok(Self::Hidden)
        } else if value == Self::Protected as usize {
            Ok(Self::Protected)
        } else {
            let error = error::ParserError::InvalidVisibilityCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
