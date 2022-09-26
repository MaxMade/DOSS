use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum ThreadlocalCode {
    NotThreadLocal = 0,
    ThreadLocal = 1,
    LocalDynamic = 2,
    InitialExec = 3,
    LocalExec = 4,
}

impl Display for ThreadlocalCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
    type Error = error::JitError;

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
            let error = error::JitError::InvalidThreadlocalCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
