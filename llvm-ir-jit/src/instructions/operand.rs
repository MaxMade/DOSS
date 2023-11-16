//! Lowered instructions.

use crate::instructions::label::Label;

use core::hash::Hash;

/// Generic operand.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operand {
    /// Unresolved memory operand in the scope of the function.
    LocalSymbol(LocalSymbol),
    /// Unresolved memory operand in the scope of the compilation unit.
    GlobalSymbol(GlobalSymbol),
    /// Label pseudo-operand.
    Label(Label),
    /// Immediate value.
    Immediate(Immediate),
    /// Virtual Register.
    VirtualRegister(VirtualRegister),
    /// Physical Register.
    PhysicalRegister(PhysicalRegister),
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

/// Physical register.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PhysicalRegister {
    /// The 64-bit `RAX` register.
    RAX(u64),
    /// The 64-bit `RBX` register.
    RBX(u64),
    /// The 64-bit `RCX` register.
    RCX(u64),
    /// The 64-bit `RDX` register.
    RDX(u64),
    /// The 64-bit `RDI` register.
    RDI(u64),
    /// The 64-bit `RSI` register.
    RSI(u64),
    /// The 64-bit `RBP` register.
    RBP(u64),
    /// The 64-bit `RSP` register.
    RSP(u64),
    /// The 64-bit `R8` register.
    R8(u64),
    /// The 64-bit `R9` register.
    R9(u64),
    /// The 64-bit `R10` register.
    R10(u64),
    /// The 64-bit `R11` register.
    R11(u64),
    /// The 64-bit `R12` register.
    R12(u64),
    /// The 64-bit `R13` register.
    R13(u64),
    /// The 64-bit `R14` register.
    R14(u64),
    /// The 64-bit `R15` register.
    R15(u64),
    /// The 64-bit `RIP` register.
    RIP(u64),
    /// The 64-bit `RFLAGS` register.
    RFLAGS(u64),

    /// The 32-bit `EAX` register.
    EAX(u32),
    /// The 32-bit `EBX` register.
    EBX(u32),
    /// The 32-bit `ECX` register.
    ECX(u32),
    /// The 32-bit `EDX` register.
    EDX(u32),
    /// The 32-bit `EDI` register.
    EDI(u32),
    /// The 32-bit `ESI` register.
    ESI(u32),
    /// The 32-bit `EBP` register.
    EBP(u32),
    /// The 32-bit `ESP` register.
    ESP(u32),
    /// The 32-bit `EIP` register.
    EIP(u32),
    /// The 32-bit `EFLAGS` register.
    EFLAGS(u32),

    /// The 16-bit `AX` register.
    AX(u16),
    /// The 16-bit `BX` register.
    BX(u16),
    /// The 16-bit `CX` register.
    CX(u16),
    /// The 16-bit `DX` register.
    DX(u16),
    /// The 16-bit `DI` register.
    DI(u16),
    /// The 16-bit `SI` register.
    SI(u16),
    /// The 16-bit `BP` register.
    BP(u16),
    /// The 16-bit `SP` register.
    SP(u16),
    /// The 32-bit `IP` register.
    IP(u32),
    /// The 32-bit `FLAGS` register.
    FLAGS(u32),

    /// The 8-bit `AL` register.
    AL(u8),
    /// The 8-bit `BL` register.
    BL(u8),
    /// The 8-bit `CL` register.
    CL(u8),
    /// The 8-bit `DL` register.
    DL(u8),
    /// The 8-bit `AH` register.
    AH(u8),
    /// The 8-bit `BH` register.
    BH(u8),
    /// The 8-bit `CH` register.
    CH(u8),
    /// The 8-bit `DH` register.
    DH(u8),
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
