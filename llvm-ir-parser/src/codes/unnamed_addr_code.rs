use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum UnnamedAddrCode {
    NotUnnamedAddr = 0,
    UnnamedAddr = 1,
    LocalUnnamedAddr = 2,
}

impl Display for UnnamedAddrCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnnamedAddrCode::NotUnnamedAddr => write!(f, "NotUnnamedAddr"),
            UnnamedAddrCode::UnnamedAddr => write!(f, "UnnamedAddr"),
            UnnamedAddrCode::LocalUnnamedAddr => write!(f, "LocalUnnamedAddr"),
        }
    }
}

impl TryFrom<usize> for UnnamedAddrCode {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::NotUnnamedAddr as usize {
            Ok(Self::NotUnnamedAddr)
        } else if value == Self::UnnamedAddr as usize {
            Ok(Self::UnnamedAddr)
        } else if value == Self::LocalUnnamedAddr as usize {
            Ok(Self::LocalUnnamedAddr)
        } else {
            let error = error::JitError::InvalidUnnamedAddrCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
