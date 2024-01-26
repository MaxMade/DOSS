//! Abstraction of a x86_64 instruction.

use core::fmt::Display;

use crate::assembly::operand::Label;

use crate::assembly::add::Add;
use crate::assembly::and::And;
use crate::assembly::call::Call;
use crate::assembly::cmov::CMov;
use crate::assembly::cmp::Cmp;
use crate::assembly::jmp::Jmp;
use crate::assembly::mov::Mov;
use crate::assembly::pop::Pop;
use crate::assembly::push::Push;
use crate::assembly::ret::Ret;
use crate::assembly::sub::Sub;

/// Abstraction of a x86_64 instruction.
#[derive(Debug, Clone)]
pub enum Instruction {
    /// `Label` pseudo-instruction.
    Label(Label),
    /// `ADD` instruction.
    Add(Add),
    /// `AND` instruction.
    And(And),
    /// `CALL` instruction.
    Call(Call),
    /// `CMP` instruction.
    Cmp(Cmp),
    /// `JMP`/`JMPcc` instruction.
    Jmp(Jmp),
    /// `MOV` instruction.
    Mov(Mov),
    /// `CMOVcc` instruction.
    CMov(CMov),
    /// `POP` instruction.
    Pop(Pop),
    /// `PUSH` instruction.
    Push(Push),
    /// `RET` instruction.
    Ret(Ret),
    /// `SUB` instruction.
    Sub(Sub),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Instruction::Label(instruction) => write!(f, "{}", instruction),
            Instruction::Add(instruction) => write!(f, "{}", instruction),
            Instruction::And(instruction) => write!(f, "{}", instruction),
            Instruction::Cmp(instruction) => write!(f, "{}", instruction),
            Instruction::Call(instruction) => write!(f, "{}", instruction),
            Instruction::Jmp(instruction) => write!(f, "{}", instruction),
            Instruction::Mov(instruction) => write!(f, "{}", instruction),
            Instruction::CMov(instruction) => write!(f, "{}", instruction),
            Instruction::Pop(instruction) => write!(f, "{}", instruction),
            Instruction::Push(instruction) => write!(f, "{}", instruction),
            Instruction::Ret(instruction) => write!(f, "{}", instruction),
            Instruction::Sub(instruction) => write!(f, "{}", instruction),
        }
    }
}
