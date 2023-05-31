//! Selection strategy for (potentially duplicate) object in COMPAT section.
use crate::error;
use core::convert::TryFrom;
use core::fmt::Display;

/// Selection strategy for (potentially duplicate) object in COMPAT section.
#[derive(Debug, PartialEq, Eq)]
pub enum ComdatSelectionKindCode {
    /// The linker may choose any COMDAT key, the choice is arbitrary.
    Any = 1,
    /// The linker may choose any COMDAT key but the sections must contain the same data.
    ExactMatch = 2,
    /// The linker will choose the section containing the largest COMDAT key.
    Largest = 3,
    /// No deduplication is performed.
    NoDuplicates = 4,
    /// The linker may choose any COMDAT key but the sections must contain the same amount of data.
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
