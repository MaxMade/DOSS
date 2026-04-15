//! Abstraction of a single lowered instruction.

use core::fmt::Display;

use crate::arch::arch;
use crate::debug::location::Location;
use crate::lowered::add::Add;
use crate::lowered::and::And;
use crate::lowered::atomics::CompareExchange as AtomicCompareExchange;
use crate::lowered::atomics::Exchange as AtomicExchange;
use crate::lowered::atomics::ExchangeAdd as AtomicExchangeAdd;
use crate::lowered::atomics::ExchangeAnd as AtomicExchangeAnd;
use crate::lowered::atomics::ExchangeOr as AtomicExchangeOr;
use crate::lowered::atomics::ExchangeSub as AtomicExchangeSub;
use crate::lowered::atomics::Fence as AtomicFence;
use crate::lowered::atomics::Load as AtomicLoad;
use crate::lowered::atomics::Store as AtomicStore;
use crate::lowered::call::Call;
use crate::lowered::cmp::Cmp;
use crate::lowered::div::SDiv;
use crate::lowered::div::UDiv;
use crate::lowered::jmp::Jmp;
use crate::lowered::lea::Lea;
use crate::lowered::mov::CMov;
use crate::lowered::mov::MovAbs;
use crate::lowered::mov::{Mov, MovSx, MovZx};
use crate::lowered::mul::Mul;
use crate::lowered::operand::Operand;
use crate::lowered::operand::PhysicalRegisterIndirect;
use crate::lowered::or::Or;
use crate::lowered::pop::Pop;
use crate::lowered::push::Push;
use crate::lowered::ret::Ret;
use crate::lowered::shift::Shift;
use crate::lowered::sub::Sub;
use crate::lowered::unreachable::Unreachable;
use crate::lowered::xor::Xor;
use crate::passes::transformations::linear_scan::RegisterAssignment;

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
    /// `ATOMIC Fence` instruction
    AtomicFence(AtomicFence),
    /// `ATOMIC COMPARE EXCHANGE` instruction
    AtomicCompareExchange(AtomicCompareExchange),
    /// `ATOMIC EXCHANGE ADD` instruction
    AtomicExchangeAdd(AtomicExchangeAdd),
    /// `ATOMIC EXCHANGE SUB` instruction
    AtomicExchangeSub(AtomicExchangeSub),
    /// `ATOMIC EXCHANGE OR` instruction
    AtomicExchangeOr(AtomicExchangeOr),
    /// `ATOMIC EXCHANGE AND` instruction
    AtomicExchangeAnd(AtomicExchangeAnd),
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
    /// `MOVABS` instruction.
    MovAbs(MovAbs),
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
            Instruction::AtomicFence(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicCompareExchange(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicExchangeAdd(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicExchangeSub(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicExchangeOr(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicExchangeAnd(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicLoad(instruction) => write!(f, "{}", instruction),
            Instruction::AtomicStore(instruction) => write!(f, "{}", instruction),
            Instruction::UDiv(instruction) => write!(f, "{}", instruction),
            Instruction::SDiv(instruction) => write!(f, "{}", instruction),
            Instruction::Jmp(instruction) => write!(f, "{}", instruction),
            Instruction::Lea(instruction) => write!(f, "{}", instruction),
            Instruction::Mov(instruction) => write!(f, "{}", instruction),
            Instruction::MovSx(instruction) => write!(f, "{}", instruction),
            Instruction::MovZx(instruction) => write!(f, "{}", instruction),
            Instruction::MovAbs(instruction) => write!(f, "{}", instruction),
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
/// [`BasicBlock`](crate::lowered::basic_block::BasicBlock).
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
        write!(f, "InstructionIndex({})", self.0)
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

    /// Get [`Location`] (if available)
    fn get_debug_loc(&self) -> Option<&Location>;

    /// Set [`Location`].
    fn set_debug_loc(&mut self, debug_loc: Option<Location>);

    /// Return `true` if an instruction is a `Terminator`.
    fn is_terminator(&self) -> bool;

    /// Call `f` on each source [`Operand`].
    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
        todo!()
    }

    /// Call `f` on each destination [`Operand`].
    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
        todo!()
    }

    /// Call `f` on each mutable source [`Operand`].
    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
        todo!()
    }

    /// Call `f` on each mutable destination [`Operand`].
    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
        todo!()
    }

    /// Assign [`PhysicalRegister`] to [`VirtualRegister`].
    fn assign_physical_register(&mut self, assignment: &RegisterAssignment) {
        let cb = |operand: &mut Operand| match operand {
            Operand::VirtualRegister(virt_reg) => {
                let phys_reg = assignment
                    .current(virt_reg)
                    .unwrap()
                    .resize(virt_reg.size());
                *operand = Operand::PhysicalRegister(phys_reg);
            }
            Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                let phys_reg_a = assignment
                    .current(virt_reg_a)
                    .unwrap()
                    .resize(virt_reg_a.size());
                let phys_reg_b = assignment
                    .current(virt_reg_b)
                    .unwrap()
                    .resize(virt_reg_b.size());
                *operand = Operand::PhysicalRegisterPair(phys_reg_a, phys_reg_b);
            }
            Operand::VirtualRegisterIndirect(virt_reg_indirect) => {
                let phys_reg = assignment
                    .current(&virt_reg_indirect.virt_reg)
                    .unwrap()
                    .resize(arch::WORD_SIZE);
                *operand = Operand::PhysicalRegisterIndirect(PhysicalRegisterIndirect {
                    phys_reg,
                    size: virt_reg_indirect.size,
                });
            }
            _ => {}
        };

        self.for_each_input_operand_mut(cb);
        self.for_each_output_operand_mut(cb);
    }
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
            Instruction::AtomicFence(instruction) => instruction.is_terminator(),
            Instruction::AtomicCompareExchange(instruction) => instruction.is_terminator(),
            Instruction::AtomicExchangeAdd(instruction) => instruction.is_terminator(),
            Instruction::AtomicExchangeSub(instruction) => instruction.is_terminator(),
            Instruction::AtomicExchangeOr(instruction) => instruction.is_terminator(),
            Instruction::AtomicExchangeAnd(instruction) => instruction.is_terminator(),
            Instruction::AtomicLoad(instruction) => instruction.is_terminator(),
            Instruction::AtomicStore(instruction) => instruction.is_terminator(),
            Instruction::UDiv(instruction) => instruction.is_terminator(),
            Instruction::SDiv(instruction) => instruction.is_terminator(),
            Instruction::Jmp(instruction) => instruction.is_terminator(),
            Instruction::Lea(instruction) => instruction.is_terminator(),
            Instruction::Mov(instruction) => instruction.is_terminator(),
            Instruction::MovSx(instruction) => instruction.is_terminator(),
            Instruction::MovZx(instruction) => instruction.is_terminator(),
            Instruction::MovAbs(instruction) => instruction.is_terminator(),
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
            Instruction::AtomicFence(instruction) => instruction.get_idx(),
            Instruction::AtomicCompareExchange(instruction) => instruction.get_idx(),
            Instruction::AtomicExchangeAdd(instruction) => instruction.get_idx(),
            Instruction::AtomicExchangeSub(instruction) => instruction.get_idx(),
            Instruction::AtomicExchangeOr(instruction) => instruction.get_idx(),
            Instruction::AtomicExchangeAnd(instruction) => instruction.get_idx(),
            Instruction::AtomicLoad(instruction) => instruction.get_idx(),
            Instruction::AtomicStore(instruction) => instruction.get_idx(),
            Instruction::UDiv(instruction) => instruction.get_idx(),
            Instruction::SDiv(instruction) => instruction.get_idx(),
            Instruction::Jmp(instruction) => instruction.get_idx(),
            Instruction::Lea(instruction) => instruction.get_idx(),
            Instruction::Mov(instruction) => instruction.get_idx(),
            Instruction::MovSx(instruction) => instruction.get_idx(),
            Instruction::MovZx(instruction) => instruction.get_idx(),
            Instruction::MovAbs(instruction) => instruction.get_idx(),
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
            Instruction::AtomicFence(instruction) => instruction.set_idx(idx),
            Instruction::AtomicCompareExchange(instruction) => instruction.set_idx(idx),
            Instruction::AtomicExchangeAdd(instruction) => instruction.set_idx(idx),
            Instruction::AtomicExchangeSub(instruction) => instruction.set_idx(idx),
            Instruction::AtomicExchangeOr(instruction) => instruction.set_idx(idx),
            Instruction::AtomicExchangeAnd(instruction) => instruction.set_idx(idx),
            Instruction::AtomicLoad(instruction) => instruction.set_idx(idx),
            Instruction::AtomicStore(instruction) => instruction.set_idx(idx),
            Instruction::UDiv(instruction) => instruction.set_idx(idx),
            Instruction::SDiv(instruction) => instruction.set_idx(idx),
            Instruction::Jmp(instruction) => instruction.set_idx(idx),
            Instruction::Lea(instruction) => instruction.set_idx(idx),
            Instruction::Mov(instruction) => instruction.set_idx(idx),
            Instruction::MovSx(instruction) => instruction.set_idx(idx),
            Instruction::MovZx(instruction) => instruction.set_idx(idx),
            Instruction::MovAbs(instruction) => instruction.set_idx(idx),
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

    fn get_debug_loc(&self) -> Option<&Location> {
        match self {
            Instruction::Add(instruction) => instruction.get_debug_loc(),
            Instruction::And(instruction) => instruction.get_debug_loc(),
            Instruction::Xor(instruction) => instruction.get_debug_loc(),
            Instruction::Or(instruction) => instruction.get_debug_loc(),
            Instruction::Call(instruction) => instruction.get_debug_loc(),
            Instruction::Cmp(instruction) => instruction.get_debug_loc(),
            Instruction::AtomicExchange(instruction) => instruction.get_debug_loc(),
            Instruction::AtomicFence(instruction) => instruction.get_debug_loc(),
            Instruction::AtomicCompareExchange(instruction) => instruction.get_debug_loc(),
            Instruction::AtomicExchangeAdd(instruction) => instruction.get_debug_loc(),
            Instruction::AtomicExchangeSub(instruction) => instruction.get_debug_loc(),
            Instruction::AtomicExchangeOr(instruction) => instruction.get_debug_loc(),
            Instruction::AtomicExchangeAnd(instruction) => instruction.get_debug_loc(),
            Instruction::AtomicLoad(instruction) => instruction.get_debug_loc(),
            Instruction::AtomicStore(instruction) => instruction.get_debug_loc(),
            Instruction::UDiv(instruction) => instruction.get_debug_loc(),
            Instruction::SDiv(instruction) => instruction.get_debug_loc(),
            Instruction::Jmp(instruction) => instruction.get_debug_loc(),
            Instruction::Lea(instruction) => instruction.get_debug_loc(),
            Instruction::Mov(instruction) => instruction.get_debug_loc(),
            Instruction::MovSx(instruction) => instruction.get_debug_loc(),
            Instruction::MovZx(instruction) => instruction.get_debug_loc(),
            Instruction::MovAbs(instruction) => instruction.get_debug_loc(),
            Instruction::Mul(instruction) => instruction.get_debug_loc(),
            Instruction::CMov(instruction) => instruction.get_debug_loc(),
            Instruction::Push(instruction) => instruction.get_debug_loc(),
            Instruction::Pop(instruction) => instruction.get_debug_loc(),
            Instruction::Ret(instruction) => instruction.get_debug_loc(),
            Instruction::Sub(instruction) => instruction.get_debug_loc(),
            Instruction::Unreachable(instruction) => instruction.get_debug_loc(),
            Instruction::Shift(instruction) => instruction.get_debug_loc(),
        }
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        match self {
            Instruction::Add(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::And(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Xor(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Or(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Call(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Cmp(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::AtomicExchange(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::AtomicFence(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::AtomicCompareExchange(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::AtomicExchangeAdd(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::AtomicExchangeSub(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::AtomicExchangeOr(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::AtomicExchangeAnd(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::AtomicLoad(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::AtomicStore(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::UDiv(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::SDiv(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Jmp(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Lea(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Mov(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::MovSx(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::MovZx(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::MovAbs(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Mul(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::CMov(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Push(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Pop(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Ret(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Sub(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Unreachable(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Shift(instruction) => instruction.set_debug_loc(debug_loc),
        }
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        match self {
            Instruction::Add(instruction) => instruction.for_each_input_operand(f),
            Instruction::And(instruction) => instruction.for_each_input_operand(f),
            Instruction::Call(instruction) => instruction.for_each_input_operand(f),
            Instruction::Cmp(instruction) => instruction.for_each_input_operand(f),
            Instruction::AtomicExchange(instruction) => instruction.for_each_input_operand(f),
            Instruction::AtomicFence(instruction) => instruction.for_each_input_operand(f),
            Instruction::AtomicCompareExchange(instruction) => {
                instruction.for_each_input_operand(f)
            }
            Instruction::AtomicExchangeAdd(instruction) => instruction.for_each_input_operand(f),
            Instruction::AtomicExchangeSub(instruction) => instruction.for_each_input_operand(f),
            Instruction::AtomicExchangeOr(instruction) => instruction.for_each_input_operand(f),
            Instruction::AtomicExchangeAnd(instruction) => instruction.for_each_input_operand(f),
            Instruction::AtomicLoad(instruction) => instruction.for_each_input_operand(f),
            Instruction::AtomicStore(instruction) => instruction.for_each_input_operand(f),
            Instruction::UDiv(instruction) => instruction.for_each_input_operand(f),
            Instruction::SDiv(instruction) => instruction.for_each_input_operand(f),
            Instruction::Jmp(instruction) => instruction.for_each_input_operand(f),
            Instruction::Lea(instruction) => instruction.for_each_input_operand(f),
            Instruction::Mov(instruction) => instruction.for_each_input_operand(f),
            Instruction::MovSx(instruction) => instruction.for_each_input_operand(f),
            Instruction::CMov(instruction) => instruction.for_each_input_operand(f),
            Instruction::MovZx(instruction) => instruction.for_each_input_operand(f),
            Instruction::MovAbs(instruction) => instruction.for_each_input_operand(f),
            Instruction::Mul(instruction) => instruction.for_each_input_operand(f),
            Instruction::Or(instruction) => instruction.for_each_input_operand(f),
            Instruction::Push(instruction) => instruction.for_each_input_operand(f),
            Instruction::Pop(instruction) => instruction.for_each_input_operand(f),
            Instruction::Ret(instruction) => instruction.for_each_input_operand(f),
            Instruction::Shift(instruction) => instruction.for_each_input_operand(f),
            Instruction::Sub(instruction) => instruction.for_each_input_operand(f),
            Instruction::Unreachable(instruction) => instruction.for_each_input_operand(f),
            Instruction::Xor(instruction) => instruction.for_each_input_operand(f),
        }
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        match self {
            Instruction::Add(instruction) => instruction.for_each_output_operand(f),
            Instruction::And(instruction) => instruction.for_each_output_operand(f),
            Instruction::Call(instruction) => instruction.for_each_output_operand(f),
            Instruction::Cmp(instruction) => instruction.for_each_output_operand(f),
            Instruction::AtomicExchange(instruction) => instruction.for_each_output_operand(f),
            Instruction::AtomicFence(instruction) => instruction.for_each_output_operand(f),
            Instruction::AtomicCompareExchange(instruction) => {
                instruction.for_each_output_operand(f)
            }
            Instruction::AtomicExchangeAdd(instruction) => instruction.for_each_output_operand(f),
            Instruction::AtomicExchangeSub(instruction) => instruction.for_each_output_operand(f),
            Instruction::AtomicExchangeOr(instruction) => instruction.for_each_output_operand(f),
            Instruction::AtomicExchangeAnd(instruction) => instruction.for_each_output_operand(f),
            Instruction::AtomicLoad(instruction) => instruction.for_each_output_operand(f),
            Instruction::AtomicStore(instruction) => instruction.for_each_output_operand(f),
            Instruction::UDiv(instruction) => instruction.for_each_output_operand(f),
            Instruction::SDiv(instruction) => instruction.for_each_output_operand(f),
            Instruction::Jmp(instruction) => instruction.for_each_output_operand(f),
            Instruction::Lea(instruction) => instruction.for_each_output_operand(f),
            Instruction::Mov(instruction) => instruction.for_each_output_operand(f),
            Instruction::MovSx(instruction) => instruction.for_each_output_operand(f),
            Instruction::CMov(instruction) => instruction.for_each_output_operand(f),
            Instruction::MovZx(instruction) => instruction.for_each_output_operand(f),
            Instruction::MovAbs(instruction) => instruction.for_each_output_operand(f),
            Instruction::Mul(instruction) => instruction.for_each_output_operand(f),
            Instruction::Or(instruction) => instruction.for_each_output_operand(f),
            Instruction::Push(instruction) => instruction.for_each_output_operand(f),
            Instruction::Pop(instruction) => instruction.for_each_output_operand(f),
            Instruction::Ret(instruction) => instruction.for_each_output_operand(f),
            Instruction::Shift(instruction) => instruction.for_each_output_operand(f),
            Instruction::Sub(instruction) => instruction.for_each_output_operand(f),
            Instruction::Unreachable(instruction) => instruction.for_each_output_operand(f),
            Instruction::Xor(instruction) => instruction.for_each_output_operand(f),
        }
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        match self {
            Instruction::Add(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::And(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Call(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Cmp(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::AtomicExchange(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::AtomicFence(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::AtomicCompareExchange(instruction) => {
                instruction.for_each_input_operand_mut(f)
            }
            Instruction::AtomicExchangeAdd(instruction) => {
                instruction.for_each_input_operand_mut(f)
            }
            Instruction::AtomicExchangeSub(instruction) => {
                instruction.for_each_input_operand_mut(f)
            }
            Instruction::AtomicExchangeOr(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::AtomicExchangeAnd(instruction) => {
                instruction.for_each_input_operand_mut(f)
            }
            Instruction::AtomicLoad(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::AtomicStore(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::UDiv(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::SDiv(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Jmp(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Lea(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Mov(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::MovSx(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::CMov(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::MovZx(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::MovAbs(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Mul(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Or(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Push(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Pop(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Ret(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Shift(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Sub(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Unreachable(instruction) => instruction.for_each_input_operand_mut(f),
            Instruction::Xor(instruction) => instruction.for_each_input_operand_mut(f),
        }
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        match self {
            Instruction::Add(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::And(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Call(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Cmp(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::AtomicExchange(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::AtomicFence(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::AtomicCompareExchange(instruction) => {
                instruction.for_each_output_operand_mut(f)
            }
            Instruction::AtomicExchangeAdd(instruction) => {
                instruction.for_each_output_operand_mut(f)
            }
            Instruction::AtomicExchangeSub(instruction) => {
                instruction.for_each_output_operand_mut(f)
            }
            Instruction::AtomicExchangeOr(instruction) => {
                instruction.for_each_output_operand_mut(f)
            }
            Instruction::AtomicExchangeAnd(instruction) => {
                instruction.for_each_output_operand_mut(f)
            }
            Instruction::AtomicLoad(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::AtomicStore(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::UDiv(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::SDiv(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Jmp(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Lea(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Mov(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::MovSx(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::CMov(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::MovZx(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::MovAbs(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Mul(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Or(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Push(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Pop(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Ret(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Shift(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Sub(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Unreachable(instruction) => instruction.for_each_output_operand_mut(f),
            Instruction::Xor(instruction) => instruction.for_each_output_operand_mut(f),
        }
    }

    fn assign_physical_register(&mut self, assignment: &RegisterAssignment) {
        match self {
            Instruction::Add(instruction) => instruction.assign_physical_register(assignment),
            Instruction::And(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Call(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Cmp(instruction) => instruction.assign_physical_register(assignment),
            Instruction::AtomicExchange(instruction) => {
                instruction.assign_physical_register(assignment)
            }
            Instruction::AtomicFence(instruction) => {
                instruction.assign_physical_register(assignment)
            }
            Instruction::AtomicCompareExchange(instruction) => {
                instruction.assign_physical_register(assignment)
            }
            Instruction::AtomicExchangeAdd(instruction) => {
                instruction.assign_physical_register(assignment)
            }
            Instruction::AtomicExchangeSub(instruction) => {
                instruction.assign_physical_register(assignment)
            }
            Instruction::AtomicExchangeOr(instruction) => {
                instruction.assign_physical_register(assignment)
            }
            Instruction::AtomicExchangeAnd(instruction) => {
                instruction.assign_physical_register(assignment)
            }
            Instruction::AtomicLoad(instruction) => {
                instruction.assign_physical_register(assignment)
            }
            Instruction::AtomicStore(instruction) => {
                instruction.assign_physical_register(assignment)
            }
            Instruction::UDiv(instruction) => instruction.assign_physical_register(assignment),
            Instruction::SDiv(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Jmp(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Lea(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Mov(instruction) => instruction.assign_physical_register(assignment),
            Instruction::MovSx(instruction) => instruction.assign_physical_register(assignment),
            Instruction::CMov(instruction) => instruction.assign_physical_register(assignment),
            Instruction::MovZx(instruction) => instruction.assign_physical_register(assignment),
            Instruction::MovAbs(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Mul(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Or(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Push(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Pop(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Ret(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Shift(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Sub(instruction) => instruction.assign_physical_register(assignment),
            Instruction::Unreachable(instruction) => {
                instruction.assign_physical_register(assignment)
            }
            Instruction::Xor(instruction) => instruction.assign_physical_register(assignment),
        }
    }
}
