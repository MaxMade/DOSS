//! Theadlocal Codes.

use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Theadlocal Codes
///
/// See [Thread Local Storage Models](https://llvm.org/docs/LangRef.html#thread-local-storage-models).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ThreadlocalCode {
    /// Non-threadlocal variable
    NotThreadLocal = 0,
    /// Threadlocal variable
    ThreadLocal = 1,
    /// Threadlocal variable which is only used within the current shared library.
    LocalDynamic = 2,
    /// Threadlocal variable which will not be dynamically loaded.
    InitialExec = 3,
    /// Threadlocal variable which is defined in the executable and only useed within it.
    LocalExec = 4,
}

impl Display for ThreadlocalCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ThreadlocalCode::NotThreadLocal => write!(f, "NotThreadLocal"),
            ThreadlocalCode::ThreadLocal => write!(f, "ThreadLocal"),
            ThreadlocalCode::LocalDynamic => write!(f, "LocalDynamic"),
            ThreadlocalCode::InitialExec => write!(f, "InitialExec"),
            ThreadlocalCode::LocalExec => write!(f, "LocalExec"),
        }
    }
}

impl TryFrom<usize> for ThreadlocalCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::NotThreadLocal as usize {
            Ok(Self::NotThreadLocal)
        } else if value == Self::ThreadLocal as usize {
            Ok(Self::ThreadLocal)
        } else if value == Self::LocalDynamic as usize {
            Ok(Self::LocalDynamic)
        } else if value == Self::InitialExec as usize {
            Ok(Self::InitialExec)
        } else if value == Self::LocalExec as usize {
            Ok(Self::LocalExec)
        } else {
            let error = error::ParserError::InvalidThreadlocalCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
