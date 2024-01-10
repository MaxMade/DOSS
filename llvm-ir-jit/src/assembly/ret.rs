//! x86_64 `RET` instruction

use core::fmt::Display;

/// `RET` instruction
#[derive(Debug, Clone)]
pub struct Ret {}

impl Ret {
    /// Create a new `RET` instruction.
    pub const fn new() -> Self {
        let ret = Self {};
        ret
    }
}

impl Display for Ret {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "ret")
    }
}
