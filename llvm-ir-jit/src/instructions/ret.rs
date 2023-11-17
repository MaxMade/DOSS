//! `RET` instructions

use core::fmt::Display;

use crate::instructions::instruction::Terminator;

/// `RET` instructions
#[derive(Debug, Clone)]
pub struct Ret {}

impl Display for Ret {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "ret")
    }
}

impl Terminator for Ret {
    fn is_terminator(&self) -> bool {
        true
    }
}
