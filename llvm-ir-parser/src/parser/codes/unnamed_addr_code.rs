//! Unnamed Address.

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Unnamed Address.
///
/// See [Global Variables](https://llvm.org/docs/LangRef.html#global-variables).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum UnnamedAddrCode {
    /// Not unnamed address.
    NotUnnamedAddr = 0,
    /// `UnnamedAddr` indicates that the address is not significant, only the content.
    UnnamedAddr = 1,
    /// `LocalUnnamedAddr` indicates that the address is not known to not be significant within the
    /// module.
    LocalUnnamedAddr = 2,
}

impl Display for UnnamedAddrCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            UnnamedAddrCode::NotUnnamedAddr => write!(f, "NotUnnamedAddr"),
            UnnamedAddrCode::UnnamedAddr => write!(f, "UnnamedAddr"),
            UnnamedAddrCode::LocalUnnamedAddr => write!(f, "LocalUnnamedAddr"),
        }
    }
}

impl TryFrom<usize> for UnnamedAddrCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::NotUnnamedAddr as usize {
            Ok(Self::NotUnnamedAddr)
        } else if value == Self::UnnamedAddr as usize {
            Ok(Self::UnnamedAddr)
        } else if value == Self::LocalUnnamedAddr as usize {
            Ok(Self::LocalUnnamedAddr)
        } else {
            let error = error::ParserError::InvalidUnnamedAddrCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
