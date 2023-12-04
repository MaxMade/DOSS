//! Abstraction of a single lowered instruction.

use core::fmt::Display;

use crate::instructions::add::Add;
use crate::instructions::call::Call;
use crate::instructions::cmp::Cmp;
use crate::instructions::jmp::Jmp;
use crate::instructions::label::Label;
use crate::instructions::lea::Lea;
use crate::instructions::mov::{Mov, MovSx, MovZx};
use crate::instructions::phi::Phi;
use crate::instructions::ret::Ret;
use crate::instructions::sub::Sub;

/// Abstraction of a single lowered instruction.
#[derive(Debug, Clone)]
pub enum Instruction {
    /// `ADD` instruction.
    Add(Add),
    /// `CALL` instruction.
    Call(Call),
    /// `CMP` instruction.
    Cmp(Cmp),
    /// `JMPcc` instruction.
    Jmp(Jmp),
    /// Label pseudo-instruction.
    Label(Label),
    /// `LEA` instruction,.
    Lea(Lea),
    /// `MOV` instruction.
    Mov(Mov),
    /// `MOVSX` instruction.
    MovSx(MovSx),
    /// `MOVZX` instruction.
    MovZx(MovZx),
    /// `PHI` instruction.
    Phi(Phi),
    /// `MOV` instruction.
    Ret(Ret),
    /// `SUB` instruction.
    Sub(Sub),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Instruction::Add(instruction) => write!(f, "{}", instruction),
            Instruction::Call(instruction) => write!(f, "{}", instruction),
            Instruction::Cmp(instruction) => write!(f, "{}", instruction),
            Instruction::Jmp(instruction) => write!(f, "{}", instruction),
            Instruction::Label(instruction) => write!(f, "{}", instruction),
            Instruction::Lea(instruction) => write!(f, "{}", instruction),
            Instruction::Mov(instruction) => write!(f, "{}", instruction),
            Instruction::MovSx(instruction) => write!(f, "{}", instruction),
            Instruction::MovZx(instruction) => write!(f, "{}", instruction),
            Instruction::Phi(instruction) => write!(f, "{}", instruction),
            Instruction::Ret(instruction) => write!(f, "{}", instruction),
            Instruction::Sub(instruction) => write!(f, "{}", instruction),
        }
    }
}

/// Check if instruction as a `Terminator`.
pub trait Terminator {
    /// Return `true` if an instruction is a `Terminator`.
    fn is_terminator(&self) -> bool;
}

impl Terminator for Instruction {
    fn is_terminator(&self) -> bool {
        match self {
            Instruction::Add(instruction) => instruction.is_terminator(),
            Instruction::Call(instruction) => instruction.is_terminator(),
            Instruction::Cmp(instruction) => instruction.is_terminator(),
            Instruction::Jmp(instruction) => instruction.is_terminator(),
            Instruction::Label(instruction) => instruction.is_terminator(),
            Instruction::Lea(instruction) => instruction.is_terminator(),
            Instruction::Mov(instruction) => instruction.is_terminator(),
            Instruction::MovSx(instruction) => instruction.is_terminator(),
            Instruction::MovZx(instruction) => instruction.is_terminator(),
            Instruction::Phi(instruction) => instruction.is_terminator(),
            Instruction::Ret(instruction) => instruction.is_terminator(),
            Instruction::Sub(instruction) => instruction.is_terminator(),
        }
    }
}
