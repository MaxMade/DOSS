//! Abstraction of a x86_64 instruction.

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::operand::Label;
use crate::assembly::operand::Operand;

use crate::assembly::add::Add;
use crate::assembly::and::And;
use crate::assembly::bsf::BSF;
use crate::assembly::bsr::BSR;
use crate::assembly::call::Call;
use crate::assembly::cmov::CMov;
use crate::assembly::cmp::Cmp;
use crate::assembly::cmpxchg::CmpXChg;
use crate::assembly::convert::CDQ;
use crate::assembly::convert::CQO;
use crate::assembly::convert::CWD;
use crate::assembly::div::Div;
use crate::assembly::div::IDiv;
use crate::assembly::imul::IMul;
use crate::assembly::int::{Int, Int0, Int1, Int3};
use crate::assembly::jmp::Jmp;
use crate::assembly::lea::Lea;
use crate::assembly::lfence::LFence;
use crate::assembly::mfence::MFence;
use crate::assembly::mov::Mov;
use crate::assembly::mov::MovSB;
use crate::assembly::mov::MovSD;
use crate::assembly::mov::MovSQ;
use crate::assembly::mov::MovSW;
use crate::assembly::mov::MovSX;
use crate::assembly::mov::MovZX;
use crate::assembly::mov::StoSB;
use crate::assembly::mov::StoSD;
use crate::assembly::mov::StoSQ;
use crate::assembly::mov::StoSW;
use crate::assembly::neg::Neg;
use crate::assembly::or::Or;
use crate::assembly::pop::Pop;
use crate::assembly::push::Push;
use crate::assembly::ret::Ret;
use crate::assembly::setcc::SetCC;
use crate::assembly::shift::SAL;
use crate::assembly::shift::SAR;
use crate::assembly::shift::SHL;
use crate::assembly::shift::SHR;
use crate::assembly::sub::Sub;
use crate::assembly::test::Test;
use crate::assembly::xadd::XAdd;
use crate::assembly::xchg::XChg;
use crate::assembly::xor::Xor;
use crate::debug::location::Location;

use crate::assembly::nop::Nop;
use crate::assembly::status_flags::StatusFlags;

/// Abstraction of a x86_64 instruction.
#[derive(Debug, Clone)]
pub enum Instruction {
    /// `Label` pseudo-instruction.
    Label(Label),
    /// `ADD` instruction.
    Add(Add),
    /// `AND` instruction.
    And(And),
    /// `BSF` instruction.
    BSF(BSF),
    /// `BSR` instruction.
    BSR(BSR),
    /// `CALL` instruction.
    Call(Call),
    /// `CMP` instruction.
    Cmp(Cmp),
    /// `Test` instruction.
    Test(Test),
    /// `CWD` instruction.
    CWD(CWD),
    /// `CDQ` instruction.
    CDQ(CDQ),
    /// `CQO` instruction.
    CQO(CQO),
    /// `DIV` instruction.
    Div(Div),
    /// `IDIV` instruction.
    IDiv(IDiv),
    /// `IMUL` instruction.
    IMul(IMul),
    /// `JMP`/`JMPcc` instruction.
    Jmp(Jmp),
    /// `INT` instruction.
    Int(Int),
    /// `INT0` instruction.
    Int0(Int0),
    /// `INT1` instruction.
    Int1(Int1),
    /// `INT3` instruction.
    Int3(Int3),
    /// `LEA` instruction.
    Lea(Lea),
    /// `MFENCE` instruction.
    MFence(MFence),
    /// `LFENCE` instruction.
    LFence(LFence),
    /// `MOV` instruction.
    Mov(Mov),
    /// `MOVSX` instruction.
    MovSX(MovSX),
    /// `MOVZX` instruction.
    MovZX(MovZX),
    /// `CMOVcc` instruction.
    CMov(CMov),
    /// `MOVSB` instruction.
    MovSB(MovSB),
    /// `MOVSW` instruction.
    MovSW(MovSW),
    /// `MOVSD` instruction.
    MovSD(MovSD),
    /// `MOVSQ` instruction.
    MovSQ(MovSQ),
    /// `STOSB` instruction.
    StoSB(StoSB),
    /// `STOSW` instruction.
    StoSW(StoSW),
    /// `STOSD` instruction.
    StoSD(StoSD),
    /// `STOSQ` instruction.
    StoSQ(StoSQ),
    /// `OR` instruction.
    Or(Or),
    /// `XOR` instruction.
    Xor(Xor),
    /// `NEG` instruction.
    Neg(Neg),
    /// `POP` instruction.
    Pop(Pop),
    /// `PUSH` instruction.
    Push(Push),
    /// `RET` instruction.
    Ret(Ret),
    /// `SUB` instruction.
    Sub(Sub),
    /// `SAL` instruction.
    SAL(SAL),
    /// `SAR` instruction.
    SAR(SAR),
    /// `SETcc` instruction.
    SetCC(SetCC),
    /// `SHL` instruction.
    SHL(SHL),
    /// `SHR` instruction.
    SHR(SHR),
    /// `XCHG` instruction.
    XChg(XChg),
    /// `XADD` instruction.
    XAdd(XAdd),
    /// `CMPXCHG` instruction.
    CmpXChg(CmpXChg),
    /// `NOP` instruction.
    Nop(Nop),
}

impl Display for Instruction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Instruction::Label(instruction) => write!(f, "{}", instruction),
            Instruction::Add(instruction) => write!(f, "{}", instruction),
            Instruction::And(instruction) => write!(f, "{}", instruction),
            Instruction::BSF(instruction) => write!(f, "{}", instruction),
            Instruction::BSR(instruction) => write!(f, "{}", instruction),
            Instruction::Xor(instruction) => write!(f, "{}", instruction),
            Instruction::Or(instruction) => write!(f, "{}", instruction),
            Instruction::Cmp(instruction) => write!(f, "{}", instruction),
            Instruction::Test(instruction) => write!(f, "{}", instruction),
            Instruction::CWD(instruction) => write!(f, "{}", instruction),
            Instruction::CDQ(instruction) => write!(f, "{}", instruction),
            Instruction::CQO(instruction) => write!(f, "{}", instruction),
            Instruction::Div(instruction) => write!(f, "{}", instruction),
            Instruction::IDiv(instruction) => write!(f, "{}", instruction),
            Instruction::Call(instruction) => write!(f, "{}", instruction),
            Instruction::IMul(instruction) => write!(f, "{}", instruction),
            Instruction::Jmp(instruction) => write!(f, "{}", instruction),
            Instruction::Int(instruction) => write!(f, "{}", instruction),
            Instruction::Int0(instruction) => write!(f, "{}", instruction),
            Instruction::Int1(instruction) => write!(f, "{}", instruction),
            Instruction::Int3(instruction) => write!(f, "{}", instruction),
            Instruction::Lea(instruction) => write!(f, "{}", instruction),
            Instruction::MFence(instruction) => write!(f, "{}", instruction),
            Instruction::LFence(instruction) => write!(f, "{}", instruction),
            Instruction::Mov(instruction) => write!(f, "{}", instruction),
            Instruction::MovSX(instruction) => write!(f, "{}", instruction),
            Instruction::MovZX(instruction) => write!(f, "{}", instruction),
            Instruction::CMov(instruction) => write!(f, "{}", instruction),
            Instruction::MovSB(instruction) => write!(f, "{}", instruction),
            Instruction::MovSW(instruction) => write!(f, "{}", instruction),
            Instruction::MovSD(instruction) => write!(f, "{}", instruction),
            Instruction::MovSQ(instruction) => write!(f, "{}", instruction),
            Instruction::StoSB(instruction) => write!(f, "{}", instruction),
            Instruction::StoSW(instruction) => write!(f, "{}", instruction),
            Instruction::StoSD(instruction) => write!(f, "{}", instruction),
            Instruction::StoSQ(instruction) => write!(f, "{}", instruction),
            Instruction::Pop(instruction) => write!(f, "{}", instruction),
            Instruction::Neg(instruction) => write!(f, "{}", instruction),
            Instruction::Push(instruction) => write!(f, "{}", instruction),
            Instruction::Ret(instruction) => write!(f, "{}", instruction),
            Instruction::Nop(instruction) => write!(f, "{}", instruction),
            Instruction::Sub(instruction) => write!(f, "{}", instruction),
            Instruction::SAL(instruction) => write!(f, "{}", instruction),
            Instruction::SAR(instruction) => write!(f, "{}", instruction),
            Instruction::SetCC(instruction) => write!(f, "{}", instruction),
            Instruction::SHL(instruction) => write!(f, "{}", instruction),
            Instruction::SHR(instruction) => write!(f, "{}", instruction),
            Instruction::XChg(instruction) => write!(f, "{}", instruction),
            Instruction::XAdd(instruction) => write!(f, "{}", instruction),
            Instruction::CmpXChg(instruction) => write!(f, "{}", instruction),
        }
    }
}

/// Common helper functions for assembly instruction.
pub trait AssemblyInstruction {
    /// Get modified flags.
    fn modifies_flags(&self) -> StatusFlags;

    /// Get required flags.
    fn requires_flags(&self) -> StatusFlags;

    /// Get [`Location`] (if available).
    fn get_debug_loc(&self) -> Option<&Location>;

    /// Set [`Location`].
    fn set_debug_loc(&mut self, debug_loc: Option<Location>);

    /// Get [`Condition`].
    fn get_condition(&self) -> Option<Condition>;

    /// Get [`Prefix`].
    fn get_prefix(&self) -> Option<Prefix>;

    /// Get destintation operand.
    fn get_dst(&self) -> Option<&Operand>;

    /// Get source operand.
    fn get_src(&self) -> Option<&Operand>;
}

impl AssemblyInstruction for Instruction {
    fn modifies_flags(&self) -> StatusFlags {
        match self {
            Instruction::Label(instruction) => instruction.modifies_flags(),
            Instruction::Add(instruction) => instruction.modifies_flags(),
            Instruction::And(instruction) => instruction.modifies_flags(),
            Instruction::BSF(instruction) => instruction.modifies_flags(),
            Instruction::BSR(instruction) => instruction.modifies_flags(),
            Instruction::Call(instruction) => instruction.modifies_flags(),
            Instruction::Cmp(instruction) => instruction.modifies_flags(),
            Instruction::Test(instruction) => instruction.modifies_flags(),
            Instruction::CWD(instruction) => instruction.modifies_flags(),
            Instruction::CDQ(instruction) => instruction.modifies_flags(),
            Instruction::CQO(instruction) => instruction.modifies_flags(),
            Instruction::Div(instruction) => instruction.modifies_flags(),
            Instruction::IDiv(instruction) => instruction.modifies_flags(),
            Instruction::IMul(instruction) => instruction.modifies_flags(),
            Instruction::Jmp(instruction) => instruction.modifies_flags(),
            Instruction::Int(instruction) => instruction.modifies_flags(),
            Instruction::Int0(instruction) => instruction.modifies_flags(),
            Instruction::Int1(instruction) => instruction.modifies_flags(),
            Instruction::Int3(instruction) => instruction.modifies_flags(),
            Instruction::Lea(instruction) => instruction.modifies_flags(),
            Instruction::MFence(instruction) => instruction.modifies_flags(),
            Instruction::LFence(instruction) => instruction.modifies_flags(),
            Instruction::Mov(instruction) => instruction.modifies_flags(),
            Instruction::MovSX(instruction) => instruction.modifies_flags(),
            Instruction::MovZX(instruction) => instruction.modifies_flags(),
            Instruction::CMov(instruction) => instruction.modifies_flags(),
            Instruction::MovSB(instruction) => instruction.modifies_flags(),
            Instruction::MovSW(instruction) => instruction.modifies_flags(),
            Instruction::MovSD(instruction) => instruction.modifies_flags(),
            Instruction::MovSQ(instruction) => instruction.modifies_flags(),
            Instruction::StoSB(instruction) => instruction.modifies_flags(),
            Instruction::StoSW(instruction) => instruction.modifies_flags(),
            Instruction::StoSD(instruction) => instruction.modifies_flags(),
            Instruction::StoSQ(instruction) => instruction.modifies_flags(),
            Instruction::Or(instruction) => instruction.modifies_flags(),
            Instruction::Xor(instruction) => instruction.modifies_flags(),
            Instruction::Pop(instruction) => instruction.modifies_flags(),
            Instruction::Neg(instruction) => instruction.modifies_flags(),
            Instruction::Push(instruction) => instruction.modifies_flags(),
            Instruction::Ret(instruction) => instruction.modifies_flags(),
            Instruction::Nop(instruction) => instruction.modifies_flags(),
            Instruction::Sub(instruction) => instruction.modifies_flags(),
            Instruction::SAL(instruction) => instruction.modifies_flags(),
            Instruction::SAR(instruction) => instruction.modifies_flags(),
            Instruction::SetCC(instruction) => instruction.modifies_flags(),
            Instruction::SHL(instruction) => instruction.modifies_flags(),
            Instruction::SHR(instruction) => instruction.modifies_flags(),
            Instruction::XChg(instruction) => instruction.modifies_flags(),
            Instruction::XAdd(instruction) => instruction.modifies_flags(),
            Instruction::CmpXChg(instruction) => instruction.modifies_flags(),
        }
    }

    fn requires_flags(&self) -> StatusFlags {
        match self {
            Instruction::Label(instruction) => instruction.requires_flags(),
            Instruction::Add(instruction) => instruction.requires_flags(),
            Instruction::And(instruction) => instruction.requires_flags(),
            Instruction::BSF(instruction) => instruction.requires_flags(),
            Instruction::BSR(instruction) => instruction.modifies_flags(),
            Instruction::Call(instruction) => instruction.requires_flags(),
            Instruction::Cmp(instruction) => instruction.requires_flags(),
            Instruction::Test(instruction) => instruction.requires_flags(),
            Instruction::Div(instruction) => instruction.requires_flags(),
            Instruction::CWD(instruction) => instruction.requires_flags(),
            Instruction::CDQ(instruction) => instruction.requires_flags(),
            Instruction::CQO(instruction) => instruction.requires_flags(),
            Instruction::IDiv(instruction) => instruction.requires_flags(),
            Instruction::IMul(instruction) => instruction.requires_flags(),
            Instruction::Jmp(instruction) => instruction.requires_flags(),
            Instruction::Int(instruction) => instruction.requires_flags(),
            Instruction::Int0(instruction) => instruction.requires_flags(),
            Instruction::Int1(instruction) => instruction.requires_flags(),
            Instruction::Int3(instruction) => instruction.requires_flags(),
            Instruction::Lea(instruction) => instruction.requires_flags(),
            Instruction::MFence(instruction) => instruction.requires_flags(),
            Instruction::LFence(instruction) => instruction.requires_flags(),
            Instruction::Mov(instruction) => instruction.requires_flags(),
            Instruction::MovSX(instruction) => instruction.requires_flags(),
            Instruction::MovZX(instruction) => instruction.requires_flags(),
            Instruction::CMov(instruction) => instruction.requires_flags(),
            Instruction::MovSB(instruction) => instruction.requires_flags(),
            Instruction::MovSW(instruction) => instruction.requires_flags(),
            Instruction::MovSD(instruction) => instruction.requires_flags(),
            Instruction::MovSQ(instruction) => instruction.requires_flags(),
            Instruction::StoSB(instruction) => instruction.requires_flags(),
            Instruction::StoSW(instruction) => instruction.requires_flags(),
            Instruction::StoSD(instruction) => instruction.requires_flags(),
            Instruction::StoSQ(instruction) => instruction.requires_flags(),
            Instruction::Or(instruction) => instruction.requires_flags(),
            Instruction::Xor(instruction) => instruction.requires_flags(),
            Instruction::Pop(instruction) => instruction.requires_flags(),
            Instruction::Neg(instruction) => instruction.requires_flags(),
            Instruction::Push(instruction) => instruction.requires_flags(),
            Instruction::Ret(instruction) => instruction.requires_flags(),
            Instruction::Nop(instruction) => instruction.requires_flags(),
            Instruction::Sub(instruction) => instruction.requires_flags(),
            Instruction::SAL(instruction) => instruction.requires_flags(),
            Instruction::SAR(instruction) => instruction.requires_flags(),
            Instruction::SetCC(instruction) => instruction.requires_flags(),
            Instruction::SHL(instruction) => instruction.requires_flags(),
            Instruction::SHR(instruction) => instruction.requires_flags(),
            Instruction::XChg(instruction) => instruction.requires_flags(),
            Instruction::XAdd(instruction) => instruction.requires_flags(),
            Instruction::CmpXChg(instruction) => instruction.requires_flags(),
        }
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        match self {
            Instruction::Label(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Add(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::And(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::BSF(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::BSR(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Call(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Cmp(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Test(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::CWD(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::CDQ(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::CQO(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Div(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::IDiv(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::IMul(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Jmp(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Int(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Int0(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Int1(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Int3(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Lea(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::MFence(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::LFence(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Mov(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::MovSX(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::MovZX(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::CMov(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::MovSB(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::MovSW(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::MovSD(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::MovSQ(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::StoSB(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::StoSW(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::StoSD(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::StoSQ(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Or(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Xor(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Pop(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Neg(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Push(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Ret(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Nop(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::Sub(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::SAL(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::SAR(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::SetCC(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::SHL(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::SHR(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::XChg(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::XAdd(instruction) => instruction.set_debug_loc(debug_loc),
            Instruction::CmpXChg(instruction) => instruction.set_debug_loc(debug_loc),
        }
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        match self {
            Instruction::Label(instruction) => instruction.get_debug_loc(),
            Instruction::Add(instruction) => instruction.get_debug_loc(),
            Instruction::And(instruction) => instruction.get_debug_loc(),
            Instruction::BSF(instruction) => instruction.get_debug_loc(),
            Instruction::BSR(instruction) => instruction.get_debug_loc(),
            Instruction::Call(instruction) => instruction.get_debug_loc(),
            Instruction::Cmp(instruction) => instruction.get_debug_loc(),
            Instruction::Test(instruction) => instruction.get_debug_loc(),
            Instruction::CWD(instruction) => instruction.get_debug_loc(),
            Instruction::CDQ(instruction) => instruction.get_debug_loc(),
            Instruction::CQO(instruction) => instruction.get_debug_loc(),
            Instruction::Div(instruction) => instruction.get_debug_loc(),
            Instruction::IDiv(instruction) => instruction.get_debug_loc(),
            Instruction::IMul(instruction) => instruction.get_debug_loc(),
            Instruction::Jmp(instruction) => instruction.get_debug_loc(),
            Instruction::Int(instruction) => instruction.get_debug_loc(),
            Instruction::Int0(instruction) => instruction.get_debug_loc(),
            Instruction::Int1(instruction) => instruction.get_debug_loc(),
            Instruction::Int3(instruction) => instruction.get_debug_loc(),
            Instruction::Lea(instruction) => instruction.get_debug_loc(),
            Instruction::MFence(instruction) => instruction.get_debug_loc(),
            Instruction::LFence(instruction) => instruction.get_debug_loc(),
            Instruction::Mov(instruction) => instruction.get_debug_loc(),
            Instruction::MovSX(instruction) => instruction.get_debug_loc(),
            Instruction::MovZX(instruction) => instruction.get_debug_loc(),
            Instruction::CMov(instruction) => instruction.get_debug_loc(),
            Instruction::MovSB(instruction) => instruction.get_debug_loc(),
            Instruction::MovSW(instruction) => instruction.get_debug_loc(),
            Instruction::MovSD(instruction) => instruction.get_debug_loc(),
            Instruction::MovSQ(instruction) => instruction.get_debug_loc(),
            Instruction::StoSB(instruction) => instruction.get_debug_loc(),
            Instruction::StoSW(instruction) => instruction.get_debug_loc(),
            Instruction::StoSD(instruction) => instruction.get_debug_loc(),
            Instruction::StoSQ(instruction) => instruction.get_debug_loc(),
            Instruction::Or(instruction) => instruction.get_debug_loc(),
            Instruction::Xor(instruction) => instruction.get_debug_loc(),
            Instruction::Pop(instruction) => instruction.get_debug_loc(),
            Instruction::Neg(instruction) => instruction.get_debug_loc(),
            Instruction::Push(instruction) => instruction.get_debug_loc(),
            Instruction::Ret(instruction) => instruction.get_debug_loc(),
            Instruction::Nop(instruction) => instruction.get_debug_loc(),
            Instruction::Sub(instruction) => instruction.get_debug_loc(),
            Instruction::SAL(instruction) => instruction.get_debug_loc(),
            Instruction::SAR(instruction) => instruction.get_debug_loc(),
            Instruction::SetCC(instruction) => instruction.get_debug_loc(),
            Instruction::SHL(instruction) => instruction.get_debug_loc(),
            Instruction::SHR(instruction) => instruction.get_debug_loc(),
            Instruction::XChg(instruction) => instruction.get_debug_loc(),
            Instruction::XAdd(instruction) => instruction.get_debug_loc(),
            Instruction::CmpXChg(instruction) => instruction.get_debug_loc(),
        }
    }

    fn get_condition(&self) -> Option<Condition> {
        match self {
            Instruction::Label(instruction) => instruction.get_condition(),
            Instruction::Add(instruction) => instruction.get_condition(),
            Instruction::And(instruction) => instruction.get_condition(),
            Instruction::BSF(instruction) => instruction.get_condition(),
            Instruction::BSR(instruction) => instruction.get_condition(),
            Instruction::Call(instruction) => instruction.get_condition(),
            Instruction::Cmp(instruction) => instruction.get_condition(),
            Instruction::Test(instruction) => instruction.get_condition(),
            Instruction::CWD(instruction) => instruction.get_condition(),
            Instruction::CDQ(instruction) => instruction.get_condition(),
            Instruction::CQO(instruction) => instruction.get_condition(),
            Instruction::Div(instruction) => instruction.get_condition(),
            Instruction::IDiv(instruction) => instruction.get_condition(),
            Instruction::IMul(instruction) => instruction.get_condition(),
            Instruction::Jmp(instruction) => instruction.get_condition(),
            Instruction::Int(instruction) => instruction.get_condition(),
            Instruction::Int0(instruction) => instruction.get_condition(),
            Instruction::Int1(instruction) => instruction.get_condition(),
            Instruction::Int3(instruction) => instruction.get_condition(),
            Instruction::Lea(instruction) => instruction.get_condition(),
            Instruction::MFence(instruction) => instruction.get_condition(),
            Instruction::LFence(instruction) => instruction.get_condition(),
            Instruction::Mov(instruction) => instruction.get_condition(),
            Instruction::MovSX(instruction) => instruction.get_condition(),
            Instruction::MovZX(instruction) => instruction.get_condition(),
            Instruction::CMov(instruction) => instruction.get_condition(),
            Instruction::MovSB(instruction) => instruction.get_condition(),
            Instruction::MovSW(instruction) => instruction.get_condition(),
            Instruction::MovSD(instruction) => instruction.get_condition(),
            Instruction::MovSQ(instruction) => instruction.get_condition(),
            Instruction::StoSB(instruction) => instruction.get_condition(),
            Instruction::StoSW(instruction) => instruction.get_condition(),
            Instruction::StoSD(instruction) => instruction.get_condition(),
            Instruction::StoSQ(instruction) => instruction.get_condition(),
            Instruction::Or(instruction) => instruction.get_condition(),
            Instruction::Xor(instruction) => instruction.get_condition(),
            Instruction::Pop(instruction) => instruction.get_condition(),
            Instruction::Neg(instruction) => instruction.get_condition(),
            Instruction::Push(instruction) => instruction.get_condition(),
            Instruction::Ret(instruction) => instruction.get_condition(),
            Instruction::Nop(instruction) => instruction.get_condition(),
            Instruction::Sub(instruction) => instruction.get_condition(),
            Instruction::SAL(instruction) => instruction.get_condition(),
            Instruction::SAR(instruction) => instruction.get_condition(),
            Instruction::SetCC(instruction) => instruction.get_condition(),
            Instruction::SHL(instruction) => instruction.get_condition(),
            Instruction::SHR(instruction) => instruction.get_condition(),
            Instruction::XChg(instruction) => instruction.get_condition(),
            Instruction::XAdd(instruction) => instruction.get_condition(),
            Instruction::CmpXChg(instruction) => instruction.get_condition(),
        }
    }

    fn get_dst(&self) -> Option<&Operand> {
        match self {
            Instruction::Label(instruction) => instruction.get_dst(),
            Instruction::Add(instruction) => instruction.get_dst(),
            Instruction::And(instruction) => instruction.get_dst(),
            Instruction::BSF(instruction) => instruction.get_dst(),
            Instruction::BSR(instruction) => instruction.get_dst(),
            Instruction::Call(instruction) => instruction.get_dst(),
            Instruction::Cmp(instruction) => instruction.get_dst(),
            Instruction::Test(instruction) => instruction.get_dst(),
            Instruction::CWD(instruction) => instruction.get_dst(),
            Instruction::CDQ(instruction) => instruction.get_dst(),
            Instruction::CQO(instruction) => instruction.get_dst(),
            Instruction::Div(instruction) => instruction.get_dst(),
            Instruction::IDiv(instruction) => instruction.get_dst(),
            Instruction::IMul(instruction) => instruction.get_dst(),
            Instruction::Jmp(instruction) => instruction.get_dst(),
            Instruction::Int(instruction) => instruction.get_dst(),
            Instruction::Int0(instruction) => instruction.get_dst(),
            Instruction::Int1(instruction) => instruction.get_dst(),
            Instruction::Int3(instruction) => instruction.get_dst(),
            Instruction::Lea(instruction) => instruction.get_dst(),
            Instruction::MFence(instruction) => instruction.get_dst(),
            Instruction::LFence(instruction) => instruction.get_dst(),
            Instruction::Mov(instruction) => instruction.get_dst(),
            Instruction::MovSX(instruction) => instruction.get_dst(),
            Instruction::MovZX(instruction) => instruction.get_dst(),
            Instruction::CMov(instruction) => instruction.get_dst(),
            Instruction::MovSB(instruction) => instruction.get_dst(),
            Instruction::MovSW(instruction) => instruction.get_dst(),
            Instruction::MovSD(instruction) => instruction.get_dst(),
            Instruction::MovSQ(instruction) => instruction.get_dst(),
            Instruction::StoSB(instruction) => instruction.get_dst(),
            Instruction::StoSW(instruction) => instruction.get_dst(),
            Instruction::StoSD(instruction) => instruction.get_dst(),
            Instruction::StoSQ(instruction) => instruction.get_dst(),
            Instruction::Or(instruction) => instruction.get_dst(),
            Instruction::Xor(instruction) => instruction.get_dst(),
            Instruction::Pop(instruction) => instruction.get_dst(),
            Instruction::Neg(instruction) => instruction.get_dst(),
            Instruction::Push(instruction) => instruction.get_dst(),
            Instruction::Ret(instruction) => instruction.get_dst(),
            Instruction::Nop(instruction) => instruction.get_dst(),
            Instruction::Sub(instruction) => instruction.get_dst(),
            Instruction::SAL(instruction) => instruction.get_dst(),
            Instruction::SAR(instruction) => instruction.get_dst(),
            Instruction::SetCC(instruction) => instruction.get_dst(),
            Instruction::SHL(instruction) => instruction.get_dst(),
            Instruction::SHR(instruction) => instruction.get_dst(),
            Instruction::XChg(instruction) => instruction.get_dst(),
            Instruction::XAdd(instruction) => instruction.get_dst(),
            Instruction::CmpXChg(instruction) => instruction.get_dst(),
        }
    }

    fn get_src(&self) -> Option<&Operand> {
        match self {
            Instruction::Label(instruction) => instruction.get_src(),
            Instruction::Add(instruction) => instruction.get_src(),
            Instruction::And(instruction) => instruction.get_src(),
            Instruction::BSF(instruction) => instruction.get_src(),
            Instruction::BSR(instruction) => instruction.get_src(),
            Instruction::Call(instruction) => instruction.get_src(),
            Instruction::Cmp(instruction) => instruction.get_src(),
            Instruction::Test(instruction) => instruction.get_src(),
            Instruction::CWD(instruction) => instruction.get_src(),
            Instruction::CDQ(instruction) => instruction.get_src(),
            Instruction::CQO(instruction) => instruction.get_src(),
            Instruction::Div(instruction) => instruction.get_src(),
            Instruction::IDiv(instruction) => instruction.get_src(),
            Instruction::IMul(instruction) => instruction.get_src(),
            Instruction::Jmp(instruction) => instruction.get_src(),
            Instruction::Int(instruction) => instruction.get_src(),
            Instruction::Int0(instruction) => instruction.get_src(),
            Instruction::Int1(instruction) => instruction.get_src(),
            Instruction::Int3(instruction) => instruction.get_src(),
            Instruction::Lea(instruction) => instruction.get_src(),
            Instruction::MFence(instruction) => instruction.get_src(),
            Instruction::LFence(instruction) => instruction.get_src(),
            Instruction::Mov(instruction) => instruction.get_src(),
            Instruction::MovSX(instruction) => instruction.get_src(),
            Instruction::MovZX(instruction) => instruction.get_src(),
            Instruction::CMov(instruction) => instruction.get_src(),
            Instruction::MovSB(instruction) => instruction.get_src(),
            Instruction::MovSW(instruction) => instruction.get_src(),
            Instruction::MovSD(instruction) => instruction.get_src(),
            Instruction::MovSQ(instruction) => instruction.get_src(),
            Instruction::StoSB(instruction) => instruction.get_src(),
            Instruction::StoSW(instruction) => instruction.get_src(),
            Instruction::StoSD(instruction) => instruction.get_src(),
            Instruction::StoSQ(instruction) => instruction.get_src(),
            Instruction::Or(instruction) => instruction.get_src(),
            Instruction::Xor(instruction) => instruction.get_src(),
            Instruction::Pop(instruction) => instruction.get_src(),
            Instruction::Neg(instruction) => instruction.get_src(),
            Instruction::Push(instruction) => instruction.get_src(),
            Instruction::Ret(instruction) => instruction.get_src(),
            Instruction::Nop(instruction) => instruction.get_src(),
            Instruction::Sub(instruction) => instruction.get_src(),
            Instruction::SAL(instruction) => instruction.get_src(),
            Instruction::SAR(instruction) => instruction.get_src(),
            Instruction::SetCC(instruction) => instruction.get_src(),
            Instruction::SHL(instruction) => instruction.get_src(),
            Instruction::SHR(instruction) => instruction.get_src(),
            Instruction::XChg(instruction) => instruction.get_src(),
            Instruction::XAdd(instruction) => instruction.get_src(),
            Instruction::CmpXChg(instruction) => instruction.get_src(),
        }
    }

    fn get_prefix(&self) -> Option<Prefix> {
        match self {
            Instruction::Label(instruction) => instruction.get_prefix(),
            Instruction::Add(instruction) => instruction.get_prefix(),
            Instruction::And(instruction) => instruction.get_prefix(),
            Instruction::BSF(instruction) => instruction.get_prefix(),
            Instruction::BSR(instruction) => instruction.get_prefix(),
            Instruction::Call(instruction) => instruction.get_prefix(),
            Instruction::Cmp(instruction) => instruction.get_prefix(),
            Instruction::Test(instruction) => instruction.get_prefix(),
            Instruction::CWD(instruction) => instruction.get_prefix(),
            Instruction::CDQ(instruction) => instruction.get_prefix(),
            Instruction::CQO(instruction) => instruction.get_prefix(),
            Instruction::Div(instruction) => instruction.get_prefix(),
            Instruction::IDiv(instruction) => instruction.get_prefix(),
            Instruction::IMul(instruction) => instruction.get_prefix(),
            Instruction::Jmp(instruction) => instruction.get_prefix(),
            Instruction::Int(instruction) => instruction.get_prefix(),
            Instruction::Int0(instruction) => instruction.get_prefix(),
            Instruction::Int1(instruction) => instruction.get_prefix(),
            Instruction::Int3(instruction) => instruction.get_prefix(),
            Instruction::Lea(instruction) => instruction.get_prefix(),
            Instruction::MFence(instruction) => instruction.get_prefix(),
            Instruction::LFence(instruction) => instruction.get_prefix(),
            Instruction::Mov(instruction) => instruction.get_prefix(),
            Instruction::MovSX(instruction) => instruction.get_prefix(),
            Instruction::MovZX(instruction) => instruction.get_prefix(),
            Instruction::CMov(instruction) => instruction.get_prefix(),
            Instruction::MovSB(instruction) => instruction.get_prefix(),
            Instruction::MovSW(instruction) => instruction.get_prefix(),
            Instruction::MovSD(instruction) => instruction.get_prefix(),
            Instruction::MovSQ(instruction) => instruction.get_prefix(),
            Instruction::StoSB(instruction) => instruction.get_prefix(),
            Instruction::StoSW(instruction) => instruction.get_prefix(),
            Instruction::StoSD(instruction) => instruction.get_prefix(),
            Instruction::StoSQ(instruction) => instruction.get_prefix(),
            Instruction::Or(instruction) => instruction.get_prefix(),
            Instruction::Xor(instruction) => instruction.get_prefix(),
            Instruction::Pop(instruction) => instruction.get_prefix(),
            Instruction::Neg(instruction) => instruction.get_prefix(),
            Instruction::Push(instruction) => instruction.get_prefix(),
            Instruction::Ret(instruction) => instruction.get_prefix(),
            Instruction::Nop(instruction) => instruction.get_prefix(),
            Instruction::Sub(instruction) => instruction.get_prefix(),
            Instruction::SAL(instruction) => instruction.get_prefix(),
            Instruction::SAR(instruction) => instruction.get_prefix(),
            Instruction::SetCC(instruction) => instruction.get_prefix(),
            Instruction::SHL(instruction) => instruction.get_prefix(),
            Instruction::SHR(instruction) => instruction.get_prefix(),
            Instruction::XChg(instruction) => instruction.get_prefix(),
            Instruction::XAdd(instruction) => instruction.get_prefix(),
            Instruction::CmpXChg(instruction) => instruction.get_prefix(),
        }
    }
}

/// Instruction Prefix
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prefix {
    /// Assert `LOCK#` signal prefix
    Lock,
    /// Repeat for string input operation
    Rep,
}

impl Display for Prefix {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Prefix::Lock => write!(f, "lock"),
            Prefix::Rep => write!(f, "rep"),
        }
    }
}
