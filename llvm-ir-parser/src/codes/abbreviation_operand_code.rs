use crate::error;
use std::convert::TryFrom;
use std::fmt::Display;

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum AbbreviationOperandCode {
    FixedEncodedOperand = 1,
    VariableEncodedOperand = 2,
    ArrayEncodedOperand = 3,
    Char6EncodedOperand = 4,
    BlobEncodedOperand = 5,
}

impl Display for AbbreviationOperandCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AbbreviationOperandCode::FixedEncodedOperand => write!(f, "FixedEncodedOperand"),
            AbbreviationOperandCode::VariableEncodedOperand => write!(f, "VariableEncodedOperand"),
            AbbreviationOperandCode::ArrayEncodedOperand => write!(f, "ArrayEncodedOperand"),
            AbbreviationOperandCode::Char6EncodedOperand => write!(f, "Char6EncodedOperand"),
            AbbreviationOperandCode::BlobEncodedOperand => write!(f, "BlobEncodedOperand"),
        }
    }
}

impl TryFrom<usize> for AbbreviationOperandCode {
    type Error = error::JitError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::FixedEncodedOperand as usize {
            Ok(Self::FixedEncodedOperand)
        } else if value == Self::VariableEncodedOperand as usize {
            Ok(Self::VariableEncodedOperand)
        } else if value == Self::ArrayEncodedOperand as usize {
            Ok(Self::ArrayEncodedOperand)
        } else if value == Self::Char6EncodedOperand as usize {
            Ok(Self::Char6EncodedOperand)
        } else if value == Self::BlobEncodedOperand as usize {
            Ok(Self::BlobEncodedOperand)
        } else {
            let error = error::JitError::InvalidAbbreviationOperandCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
