//! Lowered instructions.

use alloc::string::String;

use crate::instructions::label::Label;

use core::{fmt::Display, hash::Hash};

/// Generic operand.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operand {
    /// Unresolved memory operand in the scope of the function.
    LocalSymbol(LocalSymbol),
    /// Unresolved memory operand in the scope of the compilation unit.
    GlobalSymbol(GlobalSymbol),
    /// Unresolved function operand in the scope of the compilation unit.
    FunctionSymbol(FunctionSymbol),
    /// Label pseudo-operand.
    Label(Label),
    /// Immediate value.
    Immediate(Immediate),
    /// Virtual Register.
    VirtualRegister(VirtualRegister),
    /// Physical Register.
    PhysicalRegister(PhysicalRegister),
}

impl Display for Operand {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Operand::LocalSymbol(operand) => write!(f, "{}", operand),
            Operand::GlobalSymbol(operand) => write!(f, "{}", operand),
            Operand::FunctionSymbol(operand) => write!(f, "{}", operand),
            Operand::Label(operand) => write!(f, "{}", operand),
            Operand::Immediate(operand) => write!(f, "{}", operand),
            Operand::VirtualRegister(operand) => write!(f, "{}", operand),
            Operand::PhysicalRegister(operand) => write!(f, "{}", operand),
        }
    }
}

/// Unresolved memory operand in the scope of the function.
#[derive(Debug, Clone)]
pub struct LocalSymbol {
    /// Actual symbol of the register.
    pub identifier: u32,
    /// Size of symbol in bytes.
    pub size: u32,
    /// Alignment of symbol in bytes.
    pub alignment: u32,
}

impl Display for LocalSymbol {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, ".local_{}", self.identifier)
    }
}

impl PartialEq for LocalSymbol {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Eq for LocalSymbol {}

impl PartialOrd for LocalSymbol {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Ord for LocalSymbol {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

impl Hash for LocalSymbol {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identifier.hash(state)
    }
}

/// Unresolved memory operand in the scope of the compilation unit.
#[derive(Debug, Clone)]
pub struct GlobalSymbol {
    /// Actual symbol of the register.
    pub identifier: u32,
    /// Size of symbol in bytes.
    pub size: u32,
    /// Alignment of symbol in bytes.
    pub alignment: u32,
}

impl Display for GlobalSymbol {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, ".global_{}", self.identifier)
    }
}

impl PartialEq for GlobalSymbol {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Eq for GlobalSymbol {}

impl PartialOrd for GlobalSymbol {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Ord for GlobalSymbol {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

impl Hash for GlobalSymbol {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identifier.hash(state)
    }
}

/// Unresolved function operand in the scope of the compilation unit.
#[derive(Debug, Clone)]
pub struct FunctionSymbol {
    /// Actual symbol of the register.
    pub identifier: String,
}

impl Display for FunctionSymbol {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.identifier)
    }
}

impl PartialEq for FunctionSymbol {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Eq for FunctionSymbol {}

impl PartialOrd for FunctionSymbol {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Ord for FunctionSymbol {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

impl Hash for FunctionSymbol {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identifier.hash(state)
    }
}

/// Immediate value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Immediate {
    /// 8-bit immediate value.
    Imm8(u8),
    /// 16-bit immediate value.
    Imm16(u16),
    /// 32-bit immediate value.
    Imm32(u32),
    /// 64-bit immediate value.
    Imm64(u64),
}

impl Display for Immediate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Immediate::Imm8(value) => write!(f, "$b{}", value),
            Immediate::Imm16(value) => write!(f, "$w{}", value),
            Immediate::Imm32(value) => write!(f, "$d{}", value),
            Immediate::Imm64(value) => write!(f, "$q{}", value),
        }
    }
}

/// Physical register.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhysicalRegister {
    /// The 64-bit `RAX` register.
    RAX,
    /// The 64-bit `RBX` register.
    RBX,
    /// The 64-bit `RCX` register.
    RCX,
    /// The 64-bit `RDX` register.
    RDX,
    /// The 64-bit `RDI` register.
    RDI,
    /// The 64-bit `RSI` register.
    RSI,
    /// The 64-bit `RBP` register.
    RBP,
    /// The 64-bit `RSP` register.
    RSP,
    /// The 64-bit `R8` register.
    R8,
    /// The 64-bit `R9` register.
    R9,
    /// The 64-bit `R10` register.
    R10,
    /// The 64-bit `R11` register.
    R11,
    /// The 64-bit `R12` register.
    R12,
    /// The 64-bit `R13` register.
    R13,
    /// The 64-bit `R14` register.
    R14,
    /// The 64-bit `R15` register.
    R15,
    /// The 64-bit `RIP` register.
    RIP,
    /// The 64-bit `RFLAGS` register.
    RFLAGS,

    /// The 32-bit `EAX` register.
    EAX,
    /// The 32-bit `EBX` register.
    EBX,
    /// The 32-bit `ECX` register.
    ECX,
    /// The 32-bit `EDX` register.
    EDX,
    /// The 32-bit `EDI` register.
    EDI,
    /// The 32-bit `ESI` register.
    ESI,
    /// The 32-bit `EBP` register.
    EBP,
    /// The 32-bit `ESP` register.
    ESP,
    /// The 32-bit `EIP` register.
    EIP,
    /// The 32-bit `EFLAGS` register.
    EFLAGS,

    /// The 16-bit `AX` register.
    AX,
    /// The 16-bit `BX` register.
    BX,
    /// The 16-bit `CX` register.
    CX,
    /// The 16-bit `DX` register.
    DX,
    /// The 16-bit `DI` register.
    DI,
    /// The 16-bit `SI` register.
    SI,
    /// The 16-bit `BP` register.
    BP,
    /// The 16-bit `SP` register.
    SP,
    /// The 32-bit `IP` register.
    IP,
    /// The 32-bit `FLAGS` register.
    FLAGS,

    /// The 8-bit `AL` register.
    AL,
    /// The 8-bit `BL` register.
    BL,
    /// The 8-bit `CL` register.
    CL,
    /// The 8-bit `DL` register.
    DL,
    /// The 8-bit `AH` register.
    AH,
    /// The 8-bit `BH` register.
    BH,
    /// The 8-bit `CH` register.
    CH,
    /// The 8-bit `DH` register.
    DH,
}

impl Display for PhysicalRegister {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::RAX => write!(f, "%rax"),
            Self::RBX => write!(f, "%rbx"),
            Self::RCX => write!(f, "%rcx"),
            Self::RDX => write!(f, "%rdx"),
            Self::RDI => write!(f, "%rdi"),
            Self::RSI => write!(f, "%rsi"),
            Self::RBP => write!(f, "%rbp"),
            Self::RSP => write!(f, "%rsp"),
            Self::R8 => write!(f, "%r8"),
            Self::R9 => write!(f, "%r9"),
            Self::R10 => write!(f, "%r10"),
            Self::R11 => write!(f, "%r11"),
            Self::R12 => write!(f, "%r12"),
            Self::R13 => write!(f, "%r13"),
            Self::R14 => write!(f, "%r14"),
            Self::R15 => write!(f, "%r15"),
            Self::RIP => write!(f, "%rip"),
            Self::RFLAGS => write!(f, "%rflags"),
            Self::EAX => write!(f, "%eax"),
            Self::EBX => write!(f, "%ebx"),
            Self::ECX => write!(f, "%ecx"),
            Self::EDX => write!(f, "%edx"),
            Self::EDI => write!(f, "%edi"),
            Self::ESI => write!(f, "%esi"),
            Self::EBP => write!(f, "%ebp"),
            Self::ESP => write!(f, "%esp"),
            Self::EIP => write!(f, "%eip"),
            Self::EFLAGS => write!(f, "%eflags"),
            Self::AX => write!(f, "%ax"),
            Self::BX => write!(f, "%bx"),
            Self::CX => write!(f, "%cx"),
            Self::DX => write!(f, "%dx"),
            Self::DI => write!(f, "%di"),
            Self::SI => write!(f, "%si"),
            Self::BP => write!(f, "%bp"),
            Self::SP => write!(f, "%sp"),
            Self::IP => write!(f, "%ip"),
            Self::FLAGS => write!(f, "%flags"),
            Self::AL => write!(f, "%al"),
            Self::BL => write!(f, "%bl"),
            Self::CL => write!(f, "%cl"),
            Self::DL => write!(f, "%dl"),
            Self::AH => write!(f, "%ah"),
            Self::BH => write!(f, "%bh"),
            Self::CH => write!(f, "%ch"),
            Self::DH => write!(f, "%dh"),
        }
    }
}

/// Virtual register.
#[derive(Debug, Clone)]
pub struct VirtualRegister {
    /// Identifier of virtual register.
    ///
    /// The numeric identifier of a virtual register is only valid within the scope of a single
    /// function.
    pub identifier: u32,
    /// Size of VirtualRegister in bytes.
    pub size: u32,
}

impl Display for VirtualRegister {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "%v{}", self.identifier)
    }
}

impl PartialEq for VirtualRegister {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Eq for VirtualRegister {}

impl PartialOrd for VirtualRegister {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Ord for VirtualRegister {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

impl Hash for VirtualRegister {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identifier.hash(state)
    }
}
