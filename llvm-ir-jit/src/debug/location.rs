//! Debugging Location.

use core::fmt::Display;

use crate::debug::FileNo;

/// Location (`.loc` directive) used by DWARF debugging format.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct Location {
    file_no: FileNo,
    line: usize,
    col: Option<usize>,
}

impl Display for Location {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.col {
            Some(col) => write!(f, ".loc {} {} {}", self.file_no, self.line, col),
            None => write!(f, ".loc {} {}", self.file_no, self.line),
        }
    }
}
