use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, PartialEq)]
pub enum IdentificationCode {
    String = 1,
    Epoch = 2,
}

impl Display for IdentificationCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::String => write!(f, "String"),
            Self::Epoch => write!(f, "Epoch"),
        }
    }
}

impl TryFrom<usize> for IdentificationCode {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::String as usize {
            Ok(Self::String)
        } else if value == Self::Epoch as usize {
            Ok(Self::Epoch)
        } else {
            let error = error::JitError::InvalidIdentificationCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
