use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum VisibilityCode {
    Default = 0,
    Hidden = 1,
    Protected = 2,
}

impl Display for VisibilityCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VisibilityCode::Default => write!(f, "Default"),
            VisibilityCode::Hidden => write!(f, "Hidden"),
            VisibilityCode::Protected => write!(f, "Protected"),
        }
    }
}

impl TryFrom<usize> for VisibilityCode {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Default as usize {
            Ok(Self::Default)
        } else if value == Self::Hidden as usize {
            Ok(Self::Hidden)
        } else if value == Self::Protected as usize {
            Ok(Self::Protected)
        } else {
            let error = error::JitError::InvalidVisibilityCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
