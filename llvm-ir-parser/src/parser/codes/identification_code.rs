//! Codes for identification codes (description of producer details).

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Codes for identification codes (description of producer details).
///
/// See [IdentificationCodes](https://llvm.org/doxygen/namespacellvm_1_1bitc.html#a2dde66e038f5a0836d72e760f731a4b4).
#[derive(Debug, PartialEq)]
pub enum IdentificationCode {
    /// Name of producer (e.g. LLVM14.0.0).
    String = 1,
    /// Epoch.
    Epoch = 2,
}

impl Display for IdentificationCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::String => write!(f, "String"),
            Self::Epoch => write!(f, "Epoch"),
        }
    }
}

impl TryFrom<usize> for IdentificationCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::String as usize {
            Ok(Self::String)
        } else if value == Self::Epoch as usize {
            Ok(Self::Epoch)
        } else {
            let error = error::ParserError::InvalidIdentificationCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
