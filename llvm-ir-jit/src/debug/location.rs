//! Debugging Location.

use core::fmt::Display;

use crate::debug::state::FileNo;

/// Location (`.loc` directive) used by DWARF debugging format.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Location {
    pub(crate) file_no: FileNo,
    pub(crate) line: usize,
    pub(crate) col: Option<usize>,
}

impl Display for Location {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.col {
            Some(col) => write!(f, ".loc {} {} {}", self.file_no, self.line, col),
            None => write!(f, ".loc {} {}", self.file_no, self.line),
        }
    }
}
