//! x86_64 Assembler

use core::error::Error;
use core::fmt::Display;

use crate::assembler::allocator::Allocator;
use crate::assembly::function::Function;
use crate::instructions::operand::GlobalSymbol;

/// [`Assembler](crate:assembler] specific [`Error`]s.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum AssemblerError {
    /// Out of memory.
    OutOfMemory,

    /// Invalid buffer.
    InvalidBuffer,
}

impl Display for AssemblerError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            AssemblerError::OutOfMemory => write!(f, "Out of memory"),
            AssemblerError::InvalidBuffer => write!(f, "Invalid buffer"),
        }
    }
}

impl Error for AssemblerError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }

    fn description(&self) -> &str {
        "description() is deprecated; use Display"
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.source()
    }
}

/// x86_64 Assembler using [`Allocator`].
#[derive(Debug)]
pub struct Assembler<A: Allocator> {
    allocator: A,
}

impl<A: Allocator> Assembler<A> {
    /// Create a new [`Assembler`] using the given [`Allocator`].
    pub fn new(allocator: A) -> Self {
        Self { allocator }
    }
}
