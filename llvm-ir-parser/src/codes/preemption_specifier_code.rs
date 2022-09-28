use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum PreemptionSpecifierCode {
    DSOPreemptable = 0,
    DSOLocal = 1,
}

impl Display for PreemptionSpecifierCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PreemptionSpecifierCode::DSOPreemptable => write!(f, "dso_preemptable"),
            PreemptionSpecifierCode::DSOLocal => write!(f, "dso_local"),
        }
    }
}

impl TryFrom<usize> for PreemptionSpecifierCode {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::DSOPreemptable as usize {
            Ok(Self::DSOPreemptable)
        } else if value == Self::DSOLocal as usize {
            Ok(Self::DSOLocal)
        } else {
            let error = error::JitError::InvalidPreemptionSpecifierCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
