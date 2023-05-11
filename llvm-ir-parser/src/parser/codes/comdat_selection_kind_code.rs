use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

#[derive(Debug, PartialEq, Eq)]
pub enum ComdatSelectionKindCode {
    Any = 1,
    ExactMatch = 2,
    Largest = 3,
    NoDuplicates = 4,
    SameSize = 5,
}

impl Display for ComdatSelectionKindCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Any => write!(f, "any"),
            Self::ExactMatch => write!(f, "exactmatch"),
            Self::Largest => write!(f, "largest"),
            Self::NoDuplicates => write!(f, "noduplicates"),
            Self::SameSize => write!(f, "samesize"),
        }
    }
}

impl TryFrom<usize> for ComdatSelectionKindCode {
    type Error = error::ParserError;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == Self::Any as usize {
            Ok(Self::Any)
        } else if value == Self::ExactMatch as usize {
            Ok(Self::ExactMatch)
        } else if value == Self::Largest as usize {
            Ok(Self::Largest)
        } else if value == Self::NoDuplicates as usize {
            Ok(Self::NoDuplicates)
        } else if value == Self::SameSize as usize {
            Ok(Self::SameSize)
        } else {
            let error = error::ParserError::InvalidComdatSelectionKindCode { code: value };
            log::error!("{}", error);
            return Err(error);
        }
    }
}
