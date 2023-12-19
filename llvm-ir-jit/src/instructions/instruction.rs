//! Abstraction of a single lowered instruction.

use core::fmt::Display;

use crate::instructions::add::Add;
use crate::instructions::call::Call;
use crate::instructions::cmp::Cmp;
use crate::instructions::jmp::Jmp;
use crate::instructions::label::Label;
use crate::instructions::lea::Lea;
use crate::instructions::mov::{Mov, MovSx, MovZx};
use crate::instructions::operand::Operand;
use crate::instructions::phi::Phi;
use crate::instructions::pop::Pop;
use crate::instructions::push::Push;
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
    /// `PUSH` instruction.
    Push(Push),
    /// `POP` instruction.
    Pop(Pop),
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
            Instruction::Push(instruction) => write!(f, "{}", instruction),
            Instruction::Pop(instruction) => write!(f, "{}", instruction),
            Instruction::Ret(instruction) => write!(f, "{}", instruction),
            Instruction::Sub(instruction) => write!(f, "{}", instruction),
        }
    }
}

/// Convinient trait covering lowered instructions.
pub trait LoweredInstruction {
    /// Return (0-based) index of instruction within the surrounding function.
    fn get_idx(&self) -> usize;

    /// Set (0-based) index of instruction within the surrounding function..
    fn set_idx(&mut self, idx: usize);

    /// Get destination operand (if any).
    fn get_dst(&self) -> Option<Operand>;

    /// Get left source operand (if any).
    fn get_left_src(&self) -> Option<Operand>;

    /// Get right source operand (if any).
    fn get_right_src(&self) -> Option<Operand>;

    /// Get source operand (if any).
    fn get_src(&self) -> Option<Operand>;

    /// Return `true` if an instruction is a `Terminator`.
    fn is_terminator(&self) -> bool;
}

impl LoweredInstruction for Instruction {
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
            Instruction::Push(instruction) => instruction.is_terminator(),
            Instruction::Pop(instruction) => instruction.is_terminator(),
            Instruction::Ret(instruction) => instruction.is_terminator(),
            Instruction::Sub(instruction) => instruction.is_terminator(),
        }
    }

    fn get_idx(&self) -> usize {
        match self {
            Instruction::Add(instruction) => instruction.get_idx(),
            Instruction::Call(instruction) => instruction.get_idx(),
            Instruction::Cmp(instruction) => instruction.get_idx(),
            Instruction::Jmp(instruction) => instruction.get_idx(),
            Instruction::Label(instruction) => instruction.get_idx(),
            Instruction::Lea(instruction) => instruction.get_idx(),
            Instruction::Mov(instruction) => instruction.get_idx(),
            Instruction::MovSx(instruction) => instruction.get_idx(),
            Instruction::MovZx(instruction) => instruction.get_idx(),
            Instruction::Phi(instruction) => instruction.get_idx(),
            Instruction::Push(instruction) => instruction.get_idx(),
            Instruction::Pop(instruction) => instruction.get_idx(),
            Instruction::Ret(instruction) => instruction.get_idx(),
            Instruction::Sub(instruction) => instruction.get_idx(),
        }
    }

    fn set_idx(&mut self, idx: usize) {
        match self {
            Instruction::Add(instruction) => instruction.set_idx(idx),
            Instruction::Call(instruction) => instruction.set_idx(idx),
            Instruction::Cmp(instruction) => instruction.set_idx(idx),
            Instruction::Jmp(instruction) => instruction.set_idx(idx),
            Instruction::Label(instruction) => instruction.set_idx(idx),
            Instruction::Lea(instruction) => instruction.set_idx(idx),
            Instruction::Mov(instruction) => instruction.set_idx(idx),
            Instruction::MovSx(instruction) => instruction.set_idx(idx),
            Instruction::MovZx(instruction) => instruction.set_idx(idx),
            Instruction::Phi(instruction) => instruction.set_idx(idx),
            Instruction::Push(instruction) => instruction.set_idx(idx),
            Instruction::Pop(instruction) => instruction.set_idx(idx),
            Instruction::Ret(instruction) => instruction.set_idx(idx),
            Instruction::Sub(instruction) => instruction.set_idx(idx),
        }
    }

    fn get_dst(&self) -> Option<Operand> {
        match self {
            Instruction::Add(instruction) => instruction.get_dst(),
            Instruction::Call(instruction) => instruction.get_dst(),
            Instruction::Cmp(instruction) => instruction.get_dst(),
            Instruction::Jmp(instruction) => instruction.get_dst(),
            Instruction::Label(instruction) => instruction.get_dst(),
            Instruction::Lea(instruction) => instruction.get_dst(),
            Instruction::Mov(instruction) => instruction.get_dst(),
            Instruction::MovSx(instruction) => instruction.get_dst(),
            Instruction::MovZx(instruction) => instruction.get_dst(),
            Instruction::Phi(instruction) => instruction.get_dst(),
            Instruction::Push(instruction) => instruction.get_dst(),
            Instruction::Pop(instruction) => instruction.get_dst(),
            Instruction::Ret(instruction) => instruction.get_dst(),
            Instruction::Sub(instruction) => instruction.get_dst(),
        }
    }

    fn get_left_src(&self) -> Option<Operand> {
        match self {
            Instruction::Add(instruction) => instruction.get_left_src(),
            Instruction::Call(instruction) => instruction.get_left_src(),
            Instruction::Cmp(instruction) => instruction.get_left_src(),
            Instruction::Jmp(instruction) => instruction.get_left_src(),
            Instruction::Label(instruction) => instruction.get_left_src(),
            Instruction::Lea(instruction) => instruction.get_left_src(),
            Instruction::Mov(instruction) => instruction.get_left_src(),
            Instruction::MovSx(instruction) => instruction.get_left_src(),
            Instruction::MovZx(instruction) => instruction.get_left_src(),
            Instruction::Phi(instruction) => instruction.get_left_src(),
            Instruction::Push(instruction) => instruction.get_left_src(),
            Instruction::Pop(instruction) => instruction.get_left_src(),
            Instruction::Ret(instruction) => instruction.get_left_src(),
            Instruction::Sub(instruction) => instruction.get_left_src(),
        }
    }

    fn get_right_src(&self) -> Option<Operand> {
        match self {
            Instruction::Add(instruction) => instruction.get_right_src(),
            Instruction::Call(instruction) => instruction.get_right_src(),
            Instruction::Cmp(instruction) => instruction.get_right_src(),
            Instruction::Jmp(instruction) => instruction.get_right_src(),
            Instruction::Label(instruction) => instruction.get_right_src(),
            Instruction::Lea(instruction) => instruction.get_right_src(),
            Instruction::Mov(instruction) => instruction.get_right_src(),
            Instruction::MovSx(instruction) => instruction.get_right_src(),
            Instruction::MovZx(instruction) => instruction.get_right_src(),
            Instruction::Phi(instruction) => instruction.get_right_src(),
            Instruction::Push(instruction) => instruction.get_right_src(),
            Instruction::Pop(instruction) => instruction.get_right_src(),
            Instruction::Ret(instruction) => instruction.get_right_src(),
            Instruction::Sub(instruction) => instruction.get_right_src(),
        }
    }

    fn get_src(&self) -> Option<Operand> {
        match self {
            Instruction::Add(instruction) => instruction.get_right_src(),
            Instruction::Call(instruction) => instruction.get_right_src(),
            Instruction::Cmp(instruction) => instruction.get_right_src(),
            Instruction::Jmp(instruction) => instruction.get_right_src(),
            Instruction::Label(instruction) => instruction.get_right_src(),
            Instruction::Lea(instruction) => instruction.get_right_src(),
            Instruction::Mov(instruction) => instruction.get_right_src(),
            Instruction::MovSx(instruction) => instruction.get_right_src(),
            Instruction::MovZx(instruction) => instruction.get_right_src(),
            Instruction::Phi(instruction) => instruction.get_right_src(),
            Instruction::Push(instruction) => instruction.get_right_src(),
            Instruction::Pop(instruction) => instruction.get_right_src(),
            Instruction::Ret(instruction) => instruction.get_right_src(),
            Instruction::Sub(instruction) => instruction.get_right_src(),
        }
    }
}
