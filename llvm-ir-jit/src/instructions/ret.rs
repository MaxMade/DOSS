//! `RET` instructions

use core::fmt::Display;

/// `RET` instructions
#[derive(Debug, Clone)]
pub struct Ret {}

impl Display for Ret {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "ret")
    }
}
