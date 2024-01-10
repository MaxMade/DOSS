//! Abstraction of a x86_64 instruction.

use core::fmt::Display;

use crate::instructions::mov::Mov;
use crate::instructions::pop::Pop;
use crate::instructions::push::Push;
use crate::instructions::ret::Ret;

/// Abstraction of a x86_64 instruction.
#[derive(Debug, Clone)]
pub enum Instruction {
    /// `MOV` instruction.
    Mov(Mov),
    /// `POP` instruction.
    Pop(Pop),
    /// `PUSH` instruction.
    Push(Push),
    /// `RET` instruction.
    Ret(Ret),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Instruction::Mov(instruction) => write!(f, "{}", instruction),
            Instruction::Pop(instruction) => write!(f, "{}", instruction),
            Instruction::Push(instruction) => write!(f, "{}", instruction),
            Instruction::Ret(instruction) => write!(f, "{}", instruction),
        }
    }
}
