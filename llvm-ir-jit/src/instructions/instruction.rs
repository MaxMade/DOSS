//! Abstraction of a single lowered instruction.

use core::fmt::Display;

use crate::instructions::add::Add;
use crate::instructions::and::And;
use crate::instructions::atomics::CompareExchange as AtomicCompareExchange;
use crate::instructions::atomics::Exchange as AtomicExchange;
use crate::instructions::atomics::ExchangeAdd as AtomicExchangeAdd;
use crate::instructions::atomics::ExchangeSub as AtomicExchangeSub;
use crate::instructions::atomics::Load as AtomicLoad;
use crate::instructions::atomics::Store as AtomicStore;
use crate::instructions::call::Call;
use crate::instructions::cmp::Cmp;
use crate::instructions::div::SDiv;
use crate::instructions::div::UDiv;
use crate::instructions::jmp::Jmp;
use crate::instructions::lea::Lea;
use crate::instructions::mov::CMov;
use crate::instructions::mov::{Mov, MovSx, MovZx};
use crate::instructions::mul::Mul;
use crate::instructions::operand::Operand;
use crate::instructions::or::Or;
use crate::instructions::pop::Pop;
use crate::instructions::push::Push;
use crate::instructions::ret::Ret;
use crate::instructions::shift::Shift;
use crate::instructions::sub::Sub;
use crate::instructions::unreachable::Unreachable;
use crate::instructions::xor::Xor;

/// Abstraction of a single lowered instruction.
#[derive(Debug, Clone)]
pub enum Instruction {
    /// `ADD` instruction.
    Add(Add),
    /// `AND` instruction.
    And(And),
    /// `CALL` instruction.
    Call(Call),
    /// `CMP` instruction.
    Cmp(Cmp),
    /// `ATOMIC EXCHANGE` instruction
    AtomicExchange(AtomicExchange),
    /// `ATOMIC COMPARE EXCHANGE` instruction
    AtomicCompareExchange(AtomicCompareExchange),
    /// `ATOMIC EXCHANGE ADD` instruction
    AtomicExchangeAdd(AtomicExchangeAdd),
    /// `ATOMIC EXCHANGE SUB` instruction
    AtomicExchangeSub(AtomicExchangeSub),
    /// `ATOMIC LOAD` instruction
    AtomicLoad(AtomicLoad),
    /// `ATOMIC STORE` instruction
    AtomicStore(AtomicStore),
    /// `UDIV` instruction.
    UDiv(UDiv),
    /// `SDIV` instruction.
    SDiv(SDiv),
    /// `JMPcc` instruction.
    Jmp(Jmp),
    /// `LEA` instruction,.
    Lea(Lea),
    /// `MOV` instruction.
    Mov(Mov),
    /// `MOVSX` instruction.
    MovSx(MovSx),
    /// `CMOVcc` instruction.
    CMov(CMov),
    /// `MOVZX` instruction.
    MovZx(MovZx),
    /// `MUL` instruction.
    Mul(Mul),
    /// `OR` instruction.
    Or(Or),
    /// `PUSH` instruction.
    Push(Push),
    /// `POP` instruction.
    Pop(Pop),
    /// `MOV` instruction.
    Ret(Ret),
    /// `SHIFT` instruction.
    Shift(Shift),
    /// `SUB` instruction.
    Sub(Sub),
    /// `UNREACHABLE` (pseudo-)instruction.
    Unreachable(Unreachable),
    /// `XOR` instruction.
    Xor(Xor),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Instruction::Add(instruction) => write!(f, "{}", instruction),
            Instruction::And(instruction) => write!(f, "{}", instruction),
            Instruction::Xor(instruction) => write!(f, "{}", instruction),
            Instruction::Or(instruction) => write!(f, "{}", instruction),
            Instruction::Call(instruction) => write!(f, "{}", instruction),
            Instruction::Cmp(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicExchange(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicCompareExchange(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicExchangeAdd(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicExchangeSub(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicLoad(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicStore(instruction) => write!(f, "{}", instruction),
            Instruction::UDiv(instruction) => write!(f, "{}", instruction),
            Instruction::SDiv(instruction) => write!(f, "{}", instruction),
            Instruction::Jmp(instruction) => write!(f, "{}", instruction),
            Instruction::Lea(instruction) => write!(f, "{}", instruction),
            Instruction::Mov(instruction) => write!(f, "{}", instruction),
            Instruction::MovSx(instruction) => write!(f, "{}", instruction),
            Instruction::MovZx(instruction) => write!(f, "{}", instruction),
            Instruction::Mul(instruction) => write!(f, "{}", instruction),
            Instruction::CMov(instruction) => write!(f, "{}", instruction),
            Instruction::Push(instruction) => write!(f, "{}", instruction),
            Instruction::Pop(instruction) => write!(f, "{}", instruction),
            Instruction::Ret(instruction) => write!(f, "{}", instruction),
            Instruction::Sub(instruction) => write!(f, "{}", instruction),
            Instruction::Unreachable(instruction) => write!(f, "{}", instruction),
            Instruction::Shift(instruction) => write!(f, "{}", instruction),
        }
    }
}

/// Unique instruction index in scope of a
/// [`BasicBlock`](crate::instructions::basic_block::BasicBlock).
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct InstructionIndex(usize);

impl InstructionIndex {
    /// Minimal [`InstructionIndex`] possible.
    pub const MIN: Self = Self(usize::MIN);

    /// Maximal [`InstructionIndex`] possible.
    pub const MAX: Self = Self(usize::MAX);

    /// Create a new [`InstructionIndex`].
    pub const fn new(index: usize) -> Self {
        Self(index)
    }
}

impl Display for InstructionIndex {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl core::ops::AddAssign<usize> for InstructionIndex {
    fn add_assign(&mut self, rhs: usize) {
        if cfg!(debug_assertions) {
            self.0 = self.0.checked_add(rhs).unwrap();
        } else {
            self.0 += rhs;
        }
    }
}

impl core::ops::SubAssign<usize> for InstructionIndex {
    fn sub_assign(&mut self, rhs: usize) {
        if cfg!(debug_assertions) {
            self.0 = self.0.checked_sub(rhs).unwrap();
        } else {
            self.0 -= rhs;
        }
    }
}

impl core::ops::Add<usize> for InstructionIndex {
    type Output = Self;

    fn add(mut self, rhs: usize) -> Self::Output {
        self += rhs;
        self
    }
}

impl core::ops::Sub<usize> for InstructionIndex {
    type Output = Self;

    fn sub(mut self, rhs: usize) -> Self::Output {
        self -= rhs;
        self
    }
}

impl From<InstructionIndex> for usize {
    fn from(value: InstructionIndex) -> Self {
        value.0
    }
}

impl core::ops::AddAssign<isize> for InstructionIndex {
    fn add_assign(&mut self, rhs: isize) {
        if cfg!(debug_assertions) {
            if rhs.is_positive() {
                self.0 = self.0.checked_add(usize::try_from(rhs).unwrap()).unwrap();
            } else {
                self.0 = self.0.checked_sub(usize::try_from(-rhs).unwrap()).unwrap();
            }
        } else {
            if rhs.is_positive() {
                self.0 += usize::try_from(rhs).unwrap();
            } else {
                self.0 -= usize::try_from(-rhs).unwrap();
            }
        }
    }
}

impl core::ops::SubAssign<isize> for InstructionIndex {
    fn sub_assign(&mut self, rhs: isize) {
        if cfg!(debug_assertions) {
            if rhs.is_positive() {
                self.0 = self.0.checked_sub(usize::try_from(rhs).unwrap()).unwrap();
            } else {
                self.0 = self.0.checked_add(usize::try_from(-rhs).unwrap()).unwrap();
            }
        } else {
            if rhs.is_positive() {
                self.0 -= usize::try_from(rhs).unwrap();
            } else {
                self.0 += usize::try_from(-rhs).unwrap();
            }
        }
    }
}

impl core::ops::Add<isize> for InstructionIndex {
    type Output = Self;

    fn add(mut self, rhs: isize) -> Self::Output {
        self += rhs;
        self
    }
}

impl core::ops::Sub<isize> for InstructionIndex {
    type Output = Self;

    fn sub(mut self, rhs: isize) -> Self::Output {
        self -= rhs;
        self
    }
}

impl From<InstructionIndex> for isize {
    fn from(value: InstructionIndex) -> Self {
        Self::try_from(value.0).unwrap()
    }
}

/// Convinient trait covering lowered instructions.
pub trait LoweredInstruction {
    /// Return (0-based) index of instruction within the surrounding function.
    fn get_idx(&self) -> InstructionIndex;

    /// Set (0-based) index of instruction within the surrounding function..
    fn set_idx(&mut self, idx: InstructionIndex);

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
            Instruction::And(instruction) => instruction.is_terminator(),
            Instruction::Xor(instruction) => instruction.is_terminator(),
            Instruction::Or(instruction) => instruction.is_terminator(),
            Instruction::Call(instruction) => instruction.is_terminator(),
            Instruction::Cmp(instruction) => instruction.is_terminator(),
            Instruction::AtomicExchange(instruction) => instruction.is_terminator(),
            Instruction::AtomicCompareExchange(instruction) => instruction.is_terminator(),
            Instruction::AtomicExchangeAdd(instruction) => instruction.is_terminator(),
            Instruction::AtomicExchangeSub(instruction) => instruction.is_terminator(),
            Instruction::AtomicLoad(instruction) => instruction.is_terminator(),
            Instruction::AtomicStore(instruction) => instruction.is_terminator(),
            Instruction::UDiv(instruction) => instruction.is_terminator(),
            Instruction::SDiv(instruction) => instruction.is_terminator(),
            Instruction::Jmp(instruction) => instruction.is_terminator(),
            Instruction::Lea(instruction) => instruction.is_terminator(),
            Instruction::Mov(instruction) => instruction.is_terminator(),
            Instruction::MovSx(instruction) => instruction.is_terminator(),
            Instruction::MovZx(instruction) => instruction.is_terminator(),
            Instruction::Mul(instruction) => instruction.is_terminator(),
            Instruction::CMov(instruction) => instruction.is_terminator(),
            Instruction::Push(instruction) => instruction.is_terminator(),
            Instruction::Pop(instruction) => instruction.is_terminator(),
            Instruction::Ret(instruction) => instruction.is_terminator(),
            Instruction::Sub(instruction) => instruction.is_terminator(),
            Instruction::Unreachable(instruction) => instruction.is_terminator(),
            Instruction::Shift(instruction) => instruction.is_terminator(),
        }
    }

    fn get_idx(&self) -> InstructionIndex {
        match self {
            Instruction::Add(instruction) => instruction.get_idx(),
            Instruction::And(instruction) => instruction.get_idx(),
            Instruction::Xor(instruction) => instruction.get_idx(),
            Instruction::Or(instruction) => instruction.get_idx(),
            Instruction::Call(instruction) => instruction.get_idx(),
            Instruction::Cmp(instruction) => instruction.get_idx(),
            Instruction::AtomicExchange(instruction) => instruction.get_idx(),
            Instruction::AtomicCompareExchange(instruction) => instruction.get_idx(),
            Instruction::AtomicExchangeAdd(instruction) => instruction.get_idx(),
            Instruction::AtomicExchangeSub(instruction) => instruction.get_idx(),
            Instruction::AtomicLoad(instruction) => instruction.get_idx(),
            Instruction::AtomicStore(instruction) => instruction.get_idx(),
            Instruction::UDiv(instruction) => instruction.get_idx(),
            Instruction::SDiv(instruction) => instruction.get_idx(),
            Instruction::Jmp(instruction) => instruction.get_idx(),
            Instruction::Lea(instruction) => instruction.get_idx(),
            Instruction::Mov(instruction) => instruction.get_idx(),
            Instruction::MovSx(instruction) => instruction.get_idx(),
            Instruction::MovZx(instruction) => instruction.get_idx(),
            Instruction::Mul(instruction) => instruction.get_idx(),
            Instruction::CMov(instruction) => instruction.get_idx(),
            Instruction::Push(instruction) => instruction.get_idx(),
            Instruction::Pop(instruction) => instruction.get_idx(),
            Instruction::Ret(instruction) => instruction.get_idx(),
            Instruction::Sub(instruction) => instruction.get_idx(),
            Instruction::Unreachable(instruction) => instruction.get_idx(),
            Instruction::Shift(instruction) => instruction.get_idx(),
        }
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        match self {
            Instruction::Add(instruction) => instruction.set_idx(idx),
            Instruction::And(instruction) => instruction.set_idx(idx),
            Instruction::Xor(instruction) => instruction.set_idx(idx),
            Instruction::Or(instruction) => instruction.set_idx(idx),
            Instruction::Call(instruction) => instruction.set_idx(idx),
            Instruction::Cmp(instruction) => instruction.set_idx(idx),
            Instruction::AtomicExchange(instruction) => instruction.set_idx(idx),
            Instruction::AtomicCompareExchange(instruction) => instruction.set_idx(idx),
            Instruction::AtomicExchangeAdd(instruction) => instruction.set_idx(idx),
            Instruction::AtomicExchangeSub(instruction) => instruction.set_idx(idx),
            Instruction::AtomicLoad(instruction) => instruction.set_idx(idx),
            Instruction::AtomicStore(instruction) => instruction.set_idx(idx),
            Instruction::UDiv(instruction) => instruction.set_idx(idx),
            Instruction::SDiv(instruction) => instruction.set_idx(idx),
            Instruction::Jmp(instruction) => instruction.set_idx(idx),
            Instruction::Lea(instruction) => instruction.set_idx(idx),
            Instruction::Mov(instruction) => instruction.set_idx(idx),
            Instruction::MovSx(instruction) => instruction.set_idx(idx),
            Instruction::MovZx(instruction) => instruction.set_idx(idx),
            Instruction::Mul(instruction) => instruction.set_idx(idx),
            Instruction::CMov(instruction) => instruction.set_idx(idx),
            Instruction::Push(instruction) => instruction.set_idx(idx),
            Instruction::Pop(instruction) => instruction.set_idx(idx),
            Instruction::Ret(instruction) => instruction.set_idx(idx),
            Instruction::Sub(instruction) => instruction.set_idx(idx),
            Instruction::Unreachable(instruction) => instruction.set_idx(idx),
            Instruction::Shift(instruction) => instruction.set_idx(idx),
        }
    }

    fn get_dst(&self) -> Option<Operand> {
        match self {
            Instruction::Add(instruction) => instruction.get_dst(),
            Instruction::And(instruction) => instruction.get_dst(),
            Instruction::Xor(instruction) => instruction.get_dst(),
            Instruction::Or(instruction) => instruction.get_dst(),
            Instruction::Call(instruction) => instruction.get_dst(),
            Instruction::Cmp(instruction) => instruction.get_dst(),
            Instruction::AtomicExchange(instruction) => instruction.get_dst(),
            Instruction::AtomicCompareExchange(instruction) => instruction.get_dst(),
            Instruction::AtomicExchangeAdd(instruction) => instruction.get_dst(),
            Instruction::AtomicExchangeSub(instruction) => instruction.get_dst(),
            Instruction::AtomicLoad(instruction) => instruction.get_dst(),
            Instruction::AtomicStore(instruction) => instruction.get_dst(),
            Instruction::UDiv(instruction) => instruction.get_dst(),
            Instruction::SDiv(instruction) => instruction.get_dst(),
            Instruction::Jmp(instruction) => instruction.get_dst(),
            Instruction::Lea(instruction) => instruction.get_dst(),
            Instruction::Mov(instruction) => instruction.get_dst(),
            Instruction::MovSx(instruction) => instruction.get_dst(),
            Instruction::MovZx(instruction) => instruction.get_dst(),
            Instruction::Mul(instruction) => instruction.get_dst(),
            Instruction::CMov(instruction) => instruction.get_dst(),
            Instruction::Push(instruction) => instruction.get_dst(),
            Instruction::Pop(instruction) => instruction.get_dst(),
            Instruction::Ret(instruction) => instruction.get_dst(),
            Instruction::Sub(instruction) => instruction.get_dst(),
            Instruction::Unreachable(instruction) => instruction.get_dst(),
            Instruction::Shift(instruction) => instruction.get_dst(),
        }
    }

    fn get_left_src(&self) -> Option<Operand> {
        match self {
            Instruction::Add(instruction) => instruction.get_left_src(),
            Instruction::And(instruction) => instruction.get_left_src(),
            Instruction::Xor(instruction) => instruction.get_left_src(),
            Instruction::Or(instruction) => instruction.get_left_src(),
            Instruction::Call(instruction) => instruction.get_left_src(),
            Instruction::Cmp(instruction) => instruction.get_left_src(),
            Instruction::AtomicExchange(instruction) => instruction.get_left_src(),
            Instruction::AtomicCompareExchange(instruction) => instruction.get_left_src(),
            Instruction::AtomicExchangeAdd(instruction) => instruction.get_left_src(),
            Instruction::AtomicExchangeSub(instruction) => instruction.get_left_src(),
            Instruction::AtomicLoad(instruction) => instruction.get_left_src(),
            Instruction::AtomicStore(instruction) => instruction.get_left_src(),
            Instruction::UDiv(instruction) => instruction.get_left_src(),
            Instruction::SDiv(instruction) => instruction.get_left_src(),
            Instruction::Jmp(instruction) => instruction.get_left_src(),
            Instruction::Lea(instruction) => instruction.get_left_src(),
            Instruction::Mov(instruction) => instruction.get_left_src(),
            Instruction::MovSx(instruction) => instruction.get_left_src(),
            Instruction::MovZx(instruction) => instruction.get_left_src(),
            Instruction::Mul(instruction) => instruction.get_left_src(),
            Instruction::CMov(instruction) => instruction.get_left_src(),
            Instruction::Push(instruction) => instruction.get_left_src(),
            Instruction::Pop(instruction) => instruction.get_left_src(),
            Instruction::Ret(instruction) => instruction.get_left_src(),
            Instruction::Sub(instruction) => instruction.get_left_src(),
            Instruction::Unreachable(instruction) => instruction.get_left_src(),
            Instruction::Shift(instruction) => instruction.get_left_src(),
        }
    }

    fn get_right_src(&self) -> Option<Operand> {
        match self {
            Instruction::Add(instruction) => instruction.get_right_src(),
            Instruction::And(instruction) => instruction.get_right_src(),
            Instruction::Xor(instruction) => instruction.get_right_src(),
            Instruction::Or(instruction) => instruction.get_right_src(),
            Instruction::Call(instruction) => instruction.get_right_src(),
            Instruction::Cmp(instruction) => instruction.get_right_src(),
            Instruction::AtomicExchange(instruction) => instruction.get_right_src(),
            Instruction::AtomicCompareExchange(instruction) => instruction.get_right_src(),
            Instruction::AtomicExchangeAdd(instruction) => instruction.get_right_src(),
            Instruction::AtomicExchangeSub(instruction) => instruction.get_right_src(),
            Instruction::AtomicLoad(instruction) => instruction.get_right_src(),
            Instruction::AtomicStore(instruction) => instruction.get_right_src(),
            Instruction::UDiv(instruction) => instruction.get_right_src(),
            Instruction::SDiv(instruction) => instruction.get_right_src(),
            Instruction::Jmp(instruction) => instruction.get_right_src(),
            Instruction::Lea(instruction) => instruction.get_right_src(),
            Instruction::Mov(instruction) => instruction.get_right_src(),
            Instruction::MovSx(instruction) => instruction.get_right_src(),
            Instruction::MovZx(instruction) => instruction.get_right_src(),
            Instruction::Mul(instruction) => instruction.get_right_src(),
            Instruction::CMov(instruction) => instruction.get_right_src(),
            Instruction::Push(instruction) => instruction.get_right_src(),
            Instruction::Pop(instruction) => instruction.get_right_src(),
            Instruction::Ret(instruction) => instruction.get_right_src(),
            Instruction::Sub(instruction) => instruction.get_right_src(),
            Instruction::Unreachable(instruction) => instruction.get_right_src(),
            Instruction::Shift(instruction) => instruction.get_right_src(),
        }
    }

    fn get_src(&self) -> Option<Operand> {
        match self {
            Instruction::Add(instruction) => instruction.get_src(),
            Instruction::And(instruction) => instruction.get_src(),
            Instruction::Xor(instruction) => instruction.get_src(),
            Instruction::Or(instruction) => instruction.get_src(),
            Instruction::Call(instruction) => instruction.get_src(),
            Instruction::Cmp(instruction) => instruction.get_src(),
            Instruction::AtomicExchange(instruction) => instruction.get_src(),
            Instruction::AtomicCompareExchange(instruction) => instruction.get_src(),
            Instruction::AtomicExchangeAdd(instruction) => instruction.get_src(),
            Instruction::AtomicExchangeSub(instruction) => instruction.get_src(),
            Instruction::AtomicLoad(instruction) => instruction.get_src(),
            Instruction::AtomicStore(instruction) => instruction.get_src(),
            Instruction::UDiv(instruction) => instruction.get_src(),
            Instruction::SDiv(instruction) => instruction.get_src(),
            Instruction::Jmp(instruction) => instruction.get_src(),
            Instruction::Lea(instruction) => instruction.get_src(),
            Instruction::Mov(instruction) => instruction.get_src(),
            Instruction::MovSx(instruction) => instruction.get_src(),
            Instruction::MovZx(instruction) => instruction.get_src(),
            Instruction::Mul(instruction) => instruction.get_src(),
            Instruction::CMov(instruction) => instruction.get_src(),
            Instruction::Push(instruction) => instruction.get_src(),
            Instruction::Pop(instruction) => instruction.get_src(),
            Instruction::Ret(instruction) => instruction.get_src(),
            Instruction::Sub(instruction) => instruction.get_src(),
            Instruction::Unreachable(instruction) => instruction.get_src(),
            Instruction::Shift(instruction) => instruction.get_src(),
        }
    }
}
