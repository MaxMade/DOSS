//! Lowered instructions.

use alloc::{boxed::Box, string::String, vec::Vec};

use crate::lowered::label::Label;

use core::{borrow::Borrow, fmt::Display, hash::Hash};

use super::function::FunctionIndex;

/// Generic operand.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operand {
    /// Unresolved memory operand in the scope of the function.
    LocalVariable(LocalVariable),
    /// Unresolved memory operand in the scope of the compilation unit.
    GlobalVariable(GlobalVariableID),
    /// Unresolved memory operand in the scope of the compilation unit with Offset (e.g., due to
    /// constant getelementptr expression within initializer).
    GlobalVariableWithOffset(GlobalVariableID, isize),
    /// Unresolved function operand in the scope of the compilation unit.
    Function(FunctionIndex),
    /// Label pseudo-operand.
    Label(Label),
    /// Immediate value.
    Immediate(Immediate),
    /// Virtual Register.
    VirtualRegister(VirtualRegister),
    /// Virtual Register Pair.
    VirtualRegisterPair(VirtualRegister, VirtualRegister),
    /// Physical Register.
    PhysicalRegister(PhysicalRegister),
    /// Physical Register Pair.
    PhysicalRegisterPair(PhysicalRegister, PhysicalRegister),
    /// Indirect Virtual Register
    VirtualRegisterIndirect(VirtualRegisterIndirect),
    /// Indirect Physical Register
    PhysicalRegisterIndirect(PhysicalRegisterIndirect),
    /// Blob operand for composite operands (e.g. array initializer of global variables).
    Blob(Vec<Operand>),
    /// Null operand.
    Null(usize),
    /// String operand.
    String(String),
}

impl Operand {
    /// Get size of [`Operand`] in bytes.
    pub fn try_size(&self) -> Result<usize, ()> {
        match self {
            Operand::LocalVariable(symbol) => Ok(symbol.size()),
            Operand::GlobalVariable(_) => Err(()),
            Operand::GlobalVariableWithOffset(_, _) => Err(()),
            Operand::Function(_) => Err(()),
            Operand::Label(_) => Err(()),
            Operand::Immediate(immediate) => Ok(immediate.size()),
            Operand::VirtualRegister(virt_reg) => Ok(virt_reg.size()),
            Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                Ok(virt_reg_a.size() + virt_reg_b.size())
            }
            Operand::PhysicalRegisterPair(phys_reg_a, phys_reg_b) => {
                Ok(phys_reg_a.size() + phys_reg_b.size())
            }
            Operand::PhysicalRegister(phs_reg) => Ok(phs_reg.size()),
            Operand::VirtualRegisterIndirect(virt_reg_indirect) => Ok(virt_reg_indirect.size()),
            Operand::PhysicalRegisterIndirect(phys_reg_indirect) => Ok(phys_reg_indirect.size()),
            Operand::Blob(_) => Err(()),
            Operand::Null(_) => Err(()),
            Operand::String(_) => Err(()),
        }
    }

    /// Get alignment of [`Operand`].
    pub fn try_alignment(&self) -> Result<usize, ()> {
        match self {
            Operand::LocalVariable(symbol) => Ok(symbol.alignment()),
            Operand::GlobalVariable(_) => Err(()),
            Operand::GlobalVariableWithOffset(_, _) => Err(()),
            Operand::Function(_) => Err(()),
            Operand::Label(_) => Err(()),
            Operand::Immediate(immediate) => Ok(immediate.size()),
            Operand::VirtualRegister(virt_reg) => Ok(virt_reg.size()),
            Operand::VirtualRegisterPair(virt_reg_a, virt_reg_b) => {
                Ok(virt_reg_a.size() + virt_reg_b.size())
            }
            Operand::PhysicalRegisterPair(phys_reg_a, phys_reg_b) => {
                Ok(phys_reg_a.size() + phys_reg_b.size())
            }
            Operand::PhysicalRegister(phs_reg) => Ok(phs_reg.size()),
            Operand::VirtualRegisterIndirect(_) => Err(()),
            Operand::PhysicalRegisterIndirect(_) => Err(()),
            Operand::Blob(_) => Err(()),
            Operand::Null(_) => Err(()),
            Operand::String(_) => Err(()),
        }
    }
}

impl Display for Operand {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Operand::LocalVariable(operand) => write!(f, "{}", operand),
            Operand::GlobalVariable(operand) => write!(f, "{}", operand),
            Operand::GlobalVariableWithOffset(operand, offset) => {
                write!(f, "{}{:+}", operand, offset)
            }
            Operand::Function(operand) => write!(f, "{}", operand),
            Operand::Label(operand) => write!(f, "{}", operand),
            Operand::Immediate(operand) => write!(f, "{}", operand),
            Operand::VirtualRegister(operand) => write!(f, "{}", operand),
            Operand::VirtualRegisterPair(operand_a, operand_b) => {
                write!(f, "{}:{}", operand_a, operand_b)
            }
            Operand::PhysicalRegisterPair(operand_a, operand_b) => {
                write!(f, "{}:{}", operand_a, operand_b)
            }
            Operand::PhysicalRegister(operand) => write!(f, "{}", operand),
            Operand::VirtualRegisterIndirect(operand) => write!(f, "{}", operand),
            Operand::PhysicalRegisterIndirect(operand) => write!(f, "{}", operand),
            Operand::Blob(operands) => {
                write!(f, "[")?;
                let len = operands.len();
                for (i, operand) in operands.iter().enumerate() {
                    write!(f, "{}", operand)?;
                    if i + 1 < len {
                        write!(f, ", ")?;
                    }
                }
                write!(f, "]")
            }
            Operand::Null(size) => {
                let size = *size;
                write!(f, "[")?;
                for i in 0..size {
                    write!(f, "0x0")?;
                    if i + 1 < size {
                        write!(f, " ")?;
                    }
                }
                write!(f, "]")
            }
            Operand::String(string) => {
                write!(f, "\"{}\"", string)
            }
        }
    }
}

/// Unresolved memory operand in the scope of the function.
#[derive(Debug, Clone)]
pub struct LocalVariable {
    /// Actual symbol of the register.
    pub identifier: u32,
    /// Size of symbol in bytes.
    pub size: u32,
    /// Alignment of symbol in bytes.
    pub alignment: u32,
}

impl LocalVariable {
    /// Get size of [`LocalVariable`] in bytes.
    pub fn size(&self) -> usize {
        self.size as usize
    }

    /// Get alignment of [`LocalVariable`].
    pub fn alignment(&self) -> usize {
        self.alignment as usize
    }
}

impl TryFrom<Operand> for LocalVariable {
    type Error = ();

    fn try_from(value: Operand) -> Result<Self, Self::Error> {
        match value {
            Operand::LocalVariable(local_symbol) => Ok(local_symbol.clone()),
            Operand::GlobalVariable(_) => Err(()),
            Operand::GlobalVariableWithOffset(_, _) => Err(()),
            Operand::Function(_) => Err(()),
            Operand::Label(_) => Err(()),
            Operand::Immediate(_) => Err(()),
            Operand::VirtualRegister(_) => Err(()),
            Operand::VirtualRegisterPair(_, _) => Err(()),
            Operand::PhysicalRegister(_) => Err(()),
            Operand::PhysicalRegisterPair(_, _) => Err(()),
            Operand::VirtualRegisterIndirect(_) => Err(()),
            Operand::PhysicalRegisterIndirect(_) => Err(()),
            Operand::Blob(_) => Err(()),
            Operand::Null(_) => Err(()),
            Operand::String(_) => Err(()),
        }
    }
}

impl Display for LocalVariable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, ".local_{}", self.identifier)
    }
}

impl PartialEq for LocalVariable {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Eq for LocalVariable {}

impl PartialOrd for LocalVariable {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Ord for LocalVariable {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

impl Hash for LocalVariable {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identifier.hash(state)
    }
}

/// Globally unique Global Variable ID.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct GlobalVariableID(usize);

impl GlobalVariableID {
    /// Minimal [`GlobalVariableID`] possible.
    pub const MIN: Self = Self(usize::MIN);

    /// Maximal [`GlobalVariableID`] possible.
    pub const MAX: Self = Self(usize::MAX);

    /// Create a new [`GlobalVariableID`].
    pub const fn new(index: usize) -> Self {
        Self(index)
    }
}

impl Display for GlobalVariableID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "GlobalVariableIndex({})", self.0)
    }
}

/// Unresolved memory operand in the scope of the compilation unit.
#[derive(Debug, Clone)]
pub struct GlobalVariable {
    /// Identifier of global variable.
    identifier: String,
    /// Unique ID of global variable.
    id: GlobalVariableID,
    /// Size of symbol in bytes.
    size: u32,
    /// Alignment of symbol in bytes.
    alignment: u32,
    /// Initializer
    initializer: Box<Operand>,
    /// Constant Symbol.
    constant: bool,
    /// Global Symbol.
    global: bool,
    /// External Symbol.
    external: bool,
}

impl GlobalVariable {
    /// Create a new [`GlobalVariable`].
    pub fn new(
        identifier: String,
        id: GlobalVariableID,
        size: u32,
        alignment: u32,
        initializer: Box<Operand>,
        constant: bool,
        global: bool,
        external: bool,
    ) -> Self {
        Self {
            identifier,
            id,
            size,
            alignment,
            initializer,
            constant,
            global,
            external,
        }
    }

    /// Get identifier of [`GlobalVariable`].
    pub fn identifier(&self) -> &str {
        self.identifier.as_str()
    }

    /// Get [`GlobalVariableID`] of [`GlobalVariable`].
    pub fn id(&self) -> GlobalVariableID {
        self.id
    }

    /// Get size of [`GlobalVariable`] in bytes.
    pub fn size(&self) -> usize {
        self.size as usize
    }

    /// Get alignment of [`GlobalVariable`].
    pub fn alignment(&self) -> usize {
        self.alignment as usize
    }

    /// Get initializer op [`GlobalVariable`].
    pub fn initializer(&self) -> &Operand {
        self.initializer.as_ref()
    }

    /// Check if [`GlobalVariable`] is constant.
    pub fn constant(&self) -> bool {
        self.constant
    }

    /// Check if [`GlobalVariable`] is globally visibile.
    pub fn global(&self) -> bool {
        self.global
    }

    /// Check if [`GlobalVariable`] is exernaliy defined.
    pub fn external(&self) -> bool {
        self.external
    }
}

impl TryFrom<Operand> for GlobalVariableID {
    type Error = ();

    fn try_from(value: Operand) -> Result<Self, Self::Error> {
        match value {
            Operand::LocalVariable(_) => Err(()),
            Operand::GlobalVariable(global_variable) => Ok(global_variable),
            Operand::GlobalVariableWithOffset(_, _) => Err(()),
            Operand::Function(_) => Err(()),
            Operand::Label(_) => Err(()),
            Operand::Immediate(_) => Err(()),
            Operand::VirtualRegister(_) => Err(()),
            Operand::VirtualRegisterPair(_, _) => Err(()),
            Operand::PhysicalRegister(_) => Err(()),
            Operand::PhysicalRegisterPair(_, _) => Err(()),
            Operand::VirtualRegisterIndirect(_) => Err(()),
            Operand::PhysicalRegisterIndirect(_) => Err(()),
            Operand::Blob(_) => Err(()),
            Operand::Null(_) => Err(()),
            Operand::String(_) => Err(()),
        }
    }
}

impl Display for GlobalVariable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.identifier)
    }
}

impl Borrow<GlobalVariableID> for GlobalVariable {
    fn borrow(&self) -> &GlobalVariableID {
        &self.id
    }
}

impl PartialEq for GlobalVariable {
    fn eq(&self, other: &Self) -> bool {
        self.id.eq(&other.id)
    }
}

impl Eq for GlobalVariable {}

impl PartialOrd for GlobalVariable {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.id.partial_cmp(&other.id)
    }
}

impl Ord for GlobalVariable {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.id.cmp(&other.id)
    }
}

impl Hash for GlobalVariable {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state)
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

impl Immediate {
    /// Get size of [`Immediate`] in bytes.
    pub fn size(&self) -> usize {
        match self {
            Immediate::Imm8(_) => 1,
            Immediate::Imm16(_) => 2,
            Immediate::Imm32(_) => 4,
            Immediate::Imm64(_) => 8,
        }
    }
}

impl TryFrom<Operand> for Immediate {
    type Error = ();

    fn try_from(value: Operand) -> Result<Self, Self::Error> {
        match value {
            Operand::LocalVariable(_) => Err(()),
            Operand::GlobalVariable(_) => Err(()),
            Operand::GlobalVariableWithOffset(_, _) => Err(()),
            Operand::Function(_) => Err(()),
            Operand::Label(_) => Err(()),
            Operand::Immediate(immediate) => Ok(immediate.clone()),
            Operand::VirtualRegister(_) => Err(()),
            Operand::VirtualRegisterPair(_, _) => Err(()),
            Operand::PhysicalRegister(_) => Err(()),
            Operand::PhysicalRegisterPair(_, _) => Err(()),
            Operand::VirtualRegisterIndirect(_) => Err(()),
            Operand::PhysicalRegisterIndirect(_) => Err(()),
            Operand::Blob(_) => Err(()),
            Operand::Null(_) => Err(()),
            Operand::String(_) => Err(()),
        }
    }
}

impl From<usize> for Immediate {
    fn from(value: usize) -> Self {
        if value <= u8::MAX as usize {
            return Immediate::Imm8(u8::try_from(value).unwrap());
        } else if value <= u16::MAX as usize {
            return Immediate::Imm16(u16::try_from(value).unwrap());
        } else if value <= u32::MAX as usize {
            return Immediate::Imm32(u32::try_from(value).unwrap());
        } else if value < u64::MAX as usize {
            return Immediate::Imm64(u64::try_from(value).unwrap());
        }

        panic!("Unable to convert {} to Immediate", value);
    }
}

impl TryFrom<isize> for Immediate {
    type Error = ();

    fn try_from(value: isize) -> Result<Self, Self::Error> {
        if value.is_negative() {
            return Err(());
        }
        if (value as usize) < u8::MAX as usize {
            return Ok(Immediate::Imm8(value as u8));
        } else if (value as usize) < u16::MAX as usize {
            return Ok(Immediate::Imm16(value as u16));
        } else if (value as usize) < u32::MAX as usize {
            return Ok(Immediate::Imm32(value as u32));
        } else if (value as usize) < u64::MAX as usize {
            return Ok(Immediate::Imm64(value as u64));
        }

        panic!("Unable to convert {} to Immediate", value);
    }
}

impl Display for Immediate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Immediate::Imm8(value) => write!(f, "${}", value),
            Immediate::Imm16(value) => write!(f, "${}", value),
            Immediate::Imm32(value) => write!(f, "${}", value),
            Immediate::Imm64(value) => write!(f, "${}", value),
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
    /// The 32-bit `R8D` register.
    R8D,
    /// The 32-bit `R9D` register.
    R9D,
    /// The 32-bit `R10D` register.
    R10D,
    /// The 32-bit `R11D` register.
    R11D,
    /// The 32-bit `R12D` register.
    R12D,
    /// The 32-bit `R13D` register.
    R13D,
    /// The 32-bit `R14D` register.
    R14D,
    /// The 32-bit `R15D` register.
    R15D,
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
    /// The 16-bit `R8W` register.
    R8W,
    /// The 16-bit `R9W` register.
    R9W,
    /// The 16-bit `R10W` register.
    R10W,
    /// The 16-bit `R11W` register.
    R11W,
    /// The 16-bit `R12W` register.
    R12W,
    /// The 16-bit `R13W` register.
    R13W,
    /// The 16-bit `R14W` register.
    R14W,
    /// The 16-bit `R15W` register.
    R15W,
    /// The 16-bit `IP` register.
    IP,
    /// The 16-bit `FLAGS` register.
    FLAGS,

    /// The 8-bit `AH` register (upper 8-bit).
    AH,
    /// The 8-bit `BH` register (upper 8-bit).
    BH,
    /// The 8-bit `CH` register (upper 8-bit).
    CH,
    /// The 8-bit `DH` register (upper 8-bit).
    DH,
    /// The 8-bit `AL` register (lower 8-bit).
    AL,
    /// The 8-bit `BL` register (lower 8-bit).
    BL,
    /// The 8-bit `CL` register (lower 8-bit).
    CL,
    /// The 8-bit `DL` register (lower 8-bit).
    DL,
    /// The 8-bit `SIL` register (lower 8-bit).
    SIL,
    /// The 8-bit `DIL` register (lower 8-bit).
    DIL,
    /// The 8-bit `BPL` register (lower 8-bit).
    BPL,
    /// The 8-bit `SPL` register (lower 8-bit).
    SPL,
    /// The 8-bit `R8B` register (lower 8-bit).
    R8B,
    /// The 8-bit `R9B` register (lower 8-bit).
    R9B,
    /// The 8-bit `R10B` register (lower 8-bit).
    R10B,
    /// The 8-bit `R11B` register (lower 8-bit).
    R11B,
    /// The 8-bit `R12B` register (lower 8-bit).
    R12B,
    /// The 8-bit `R13B` register (lower 8-bit).
    R13B,
    /// The 8-bit `R14B` register (lower 8-bit).
    R14B,
    /// The 8-bit `R15B` register (lower 8-bit).
    R15B,
}

impl PhysicalRegister {
    /// Return size of register.
    pub fn size(&self) -> usize {
        match self {
            PhysicalRegister::RAX => 8,
            PhysicalRegister::RBX => 8,
            PhysicalRegister::RCX => 8,
            PhysicalRegister::RDX => 8,
            PhysicalRegister::RDI => 8,
            PhysicalRegister::RSI => 8,
            PhysicalRegister::RBP => 8,
            PhysicalRegister::RSP => 8,
            PhysicalRegister::R8 => 8,
            PhysicalRegister::R9 => 8,
            PhysicalRegister::R10 => 8,
            PhysicalRegister::R11 => 8,
            PhysicalRegister::R12 => 8,
            PhysicalRegister::R13 => 8,
            PhysicalRegister::R14 => 8,
            PhysicalRegister::R15 => 8,
            PhysicalRegister::RIP => 8,
            PhysicalRegister::RFLAGS => 8,
            PhysicalRegister::EAX => 4,
            PhysicalRegister::EBX => 4,
            PhysicalRegister::ECX => 4,
            PhysicalRegister::EDX => 4,
            PhysicalRegister::EDI => 4,
            PhysicalRegister::ESI => 4,
            PhysicalRegister::EBP => 4,
            PhysicalRegister::ESP => 4,
            PhysicalRegister::R8D => 4,
            PhysicalRegister::R9D => 4,
            PhysicalRegister::R10D => 4,
            PhysicalRegister::R11D => 4,
            PhysicalRegister::R12D => 4,
            PhysicalRegister::R13D => 4,
            PhysicalRegister::R14D => 4,
            PhysicalRegister::R15D => 4,
            PhysicalRegister::EIP => 4,
            PhysicalRegister::EFLAGS => 4,
            PhysicalRegister::AX => 2,
            PhysicalRegister::BX => 2,
            PhysicalRegister::CX => 2,
            PhysicalRegister::DX => 2,
            PhysicalRegister::DI => 2,
            PhysicalRegister::SI => 2,
            PhysicalRegister::BP => 2,
            PhysicalRegister::SP => 2,
            PhysicalRegister::R8W => 2,
            PhysicalRegister::R9W => 2,
            PhysicalRegister::R10W => 2,
            PhysicalRegister::R11W => 2,
            PhysicalRegister::R12W => 2,
            PhysicalRegister::R13W => 2,
            PhysicalRegister::R14W => 2,
            PhysicalRegister::R15W => 2,
            PhysicalRegister::IP => 2,
            PhysicalRegister::FLAGS => 2,
            PhysicalRegister::AH => 1,
            PhysicalRegister::BH => 1,
            PhysicalRegister::CH => 1,
            PhysicalRegister::DH => 1,
            PhysicalRegister::AL => 1,
            PhysicalRegister::BL => 1,
            PhysicalRegister::CL => 1,
            PhysicalRegister::DL => 1,
            PhysicalRegister::SIL => 1,
            PhysicalRegister::DIL => 1,
            PhysicalRegister::BPL => 1,
            PhysicalRegister::SPL => 1,
            PhysicalRegister::R8B => 1,
            PhysicalRegister::R9B => 1,
            PhysicalRegister::R10B => 1,
            PhysicalRegister::R11B => 1,
            PhysicalRegister::R12B => 1,
            PhysicalRegister::R13B => 1,
            PhysicalRegister::R14B => 1,
            PhysicalRegister::R15B => 1,
        }
    }

    /// Return equivalent register of appropriate size.
    pub fn resize(self, size: usize) -> PhysicalRegister {
        match size {
            1 => match self {
                PhysicalRegister::RAX
                | PhysicalRegister::EAX
                | PhysicalRegister::AX
                | PhysicalRegister::AH
                | PhysicalRegister::AL => PhysicalRegister::AL,
                PhysicalRegister::RBX
                | PhysicalRegister::EBX
                | PhysicalRegister::BX
                | PhysicalRegister::BH
                | PhysicalRegister::BL => PhysicalRegister::BL,
                PhysicalRegister::RCX
                | PhysicalRegister::ECX
                | PhysicalRegister::CX
                | PhysicalRegister::CH
                | PhysicalRegister::CL => PhysicalRegister::CL,
                PhysicalRegister::RDX
                | PhysicalRegister::EDX
                | PhysicalRegister::DX
                | PhysicalRegister::DH
                | PhysicalRegister::DL => PhysicalRegister::DL,
                PhysicalRegister::RDI
                | PhysicalRegister::EDI
                | PhysicalRegister::DI
                | PhysicalRegister::DIL => PhysicalRegister::DIL,
                PhysicalRegister::RSI
                | PhysicalRegister::ESI
                | PhysicalRegister::SI
                | PhysicalRegister::SIL => PhysicalRegister::SIL,
                PhysicalRegister::RBP
                | PhysicalRegister::EBP
                | PhysicalRegister::BP
                | PhysicalRegister::BPL => PhysicalRegister::BPL,
                PhysicalRegister::RSP
                | PhysicalRegister::ESP
                | PhysicalRegister::SP
                | PhysicalRegister::SPL => PhysicalRegister::SPL,
                PhysicalRegister::R8
                | PhysicalRegister::R8D
                | PhysicalRegister::R8W
                | PhysicalRegister::R8B => PhysicalRegister::R8B,
                PhysicalRegister::R9
                | PhysicalRegister::R9D
                | PhysicalRegister::R9W
                | PhysicalRegister::R9B => PhysicalRegister::R9B,
                PhysicalRegister::R10
                | PhysicalRegister::R10D
                | PhysicalRegister::R10W
                | PhysicalRegister::R10B => PhysicalRegister::R10B,
                PhysicalRegister::R11
                | PhysicalRegister::R11D
                | PhysicalRegister::R11W
                | PhysicalRegister::R11B => PhysicalRegister::R11B,
                PhysicalRegister::R12
                | PhysicalRegister::R12D
                | PhysicalRegister::R12W
                | PhysicalRegister::R12B => PhysicalRegister::R12B,
                PhysicalRegister::R13
                | PhysicalRegister::R13D
                | PhysicalRegister::R13W
                | PhysicalRegister::R13B => PhysicalRegister::R13B,
                PhysicalRegister::R14
                | PhysicalRegister::R14D
                | PhysicalRegister::R14W
                | PhysicalRegister::R14B => PhysicalRegister::R14B,
                PhysicalRegister::R15
                | PhysicalRegister::R15D
                | PhysicalRegister::R15W
                | PhysicalRegister::R15B => PhysicalRegister::R15B,
                PhysicalRegister::RIP | PhysicalRegister::EIP | PhysicalRegister::IP => {
                    panic!("Unable to convert {} to 8-bit equivalent register", self)
                }
                PhysicalRegister::RFLAGS | PhysicalRegister::EFLAGS | PhysicalRegister::FLAGS => {
                    // There is no need to resize the %rflags/%eflags/%flags register
                    self
                }
            },
            2 => match self {
                PhysicalRegister::RAX
                | PhysicalRegister::EAX
                | PhysicalRegister::AX
                | PhysicalRegister::AH
                | PhysicalRegister::AL => PhysicalRegister::AX,
                PhysicalRegister::RBX
                | PhysicalRegister::EBX
                | PhysicalRegister::BX
                | PhysicalRegister::BH
                | PhysicalRegister::BL => PhysicalRegister::BX,
                PhysicalRegister::RCX
                | PhysicalRegister::ECX
                | PhysicalRegister::CX
                | PhysicalRegister::CH
                | PhysicalRegister::CL => PhysicalRegister::CX,
                PhysicalRegister::RDX
                | PhysicalRegister::EDX
                | PhysicalRegister::DX
                | PhysicalRegister::DH
                | PhysicalRegister::DL => PhysicalRegister::DX,
                PhysicalRegister::RDI
                | PhysicalRegister::EDI
                | PhysicalRegister::DI
                | PhysicalRegister::DIL => PhysicalRegister::DI,
                PhysicalRegister::RSI
                | PhysicalRegister::ESI
                | PhysicalRegister::SI
                | PhysicalRegister::SIL => PhysicalRegister::SI,
                PhysicalRegister::RBP
                | PhysicalRegister::EBP
                | PhysicalRegister::BP
                | PhysicalRegister::BPL => PhysicalRegister::BP,
                PhysicalRegister::RSP
                | PhysicalRegister::ESP
                | PhysicalRegister::SP
                | PhysicalRegister::SPL => PhysicalRegister::SP,
                PhysicalRegister::R8
                | PhysicalRegister::R8D
                | PhysicalRegister::R8W
                | PhysicalRegister::R8B => PhysicalRegister::R8W,
                PhysicalRegister::R9
                | PhysicalRegister::R9D
                | PhysicalRegister::R9W
                | PhysicalRegister::R9B => PhysicalRegister::R9W,
                PhysicalRegister::R10
                | PhysicalRegister::R10D
                | PhysicalRegister::R10W
                | PhysicalRegister::R10B => PhysicalRegister::R10W,
                PhysicalRegister::R11
                | PhysicalRegister::R11D
                | PhysicalRegister::R11W
                | PhysicalRegister::R11B => PhysicalRegister::R11W,
                PhysicalRegister::R12
                | PhysicalRegister::R12D
                | PhysicalRegister::R12W
                | PhysicalRegister::R12B => PhysicalRegister::R12W,
                PhysicalRegister::R13
                | PhysicalRegister::R13D
                | PhysicalRegister::R13W
                | PhysicalRegister::R13B => PhysicalRegister::R13W,
                PhysicalRegister::R14
                | PhysicalRegister::R14D
                | PhysicalRegister::R14W
                | PhysicalRegister::R14B => PhysicalRegister::R14W,
                PhysicalRegister::R15
                | PhysicalRegister::R15D
                | PhysicalRegister::R15W
                | PhysicalRegister::R15B => PhysicalRegister::R15W,
                PhysicalRegister::RIP | PhysicalRegister::EIP | PhysicalRegister::IP => {
                    PhysicalRegister::IP
                }
                PhysicalRegister::RFLAGS | PhysicalRegister::EFLAGS | PhysicalRegister::FLAGS => {
                    // There is no need to resize the %rflags/%eflags/%flags register
                    self
                }
            },

            4 => match self {
                PhysicalRegister::RAX
                | PhysicalRegister::EAX
                | PhysicalRegister::AX
                | PhysicalRegister::AH
                | PhysicalRegister::AL => PhysicalRegister::EAX,
                PhysicalRegister::RBX
                | PhysicalRegister::EBX
                | PhysicalRegister::BX
                | PhysicalRegister::BH
                | PhysicalRegister::BL => PhysicalRegister::EBX,
                PhysicalRegister::RCX
                | PhysicalRegister::ECX
                | PhysicalRegister::CX
                | PhysicalRegister::CH
                | PhysicalRegister::CL => PhysicalRegister::ECX,
                PhysicalRegister::RDX
                | PhysicalRegister::EDX
                | PhysicalRegister::DX
                | PhysicalRegister::DH
                | PhysicalRegister::DL => PhysicalRegister::EDX,
                PhysicalRegister::RDI
                | PhysicalRegister::EDI
                | PhysicalRegister::DI
                | PhysicalRegister::DIL => PhysicalRegister::EDI,
                PhysicalRegister::RSI
                | PhysicalRegister::ESI
                | PhysicalRegister::SI
                | PhysicalRegister::SIL => PhysicalRegister::ESI,
                PhysicalRegister::RBP
                | PhysicalRegister::EBP
                | PhysicalRegister::BP
                | PhysicalRegister::BPL => PhysicalRegister::EBP,
                PhysicalRegister::RSP
                | PhysicalRegister::ESP
                | PhysicalRegister::SP
                | PhysicalRegister::SPL => PhysicalRegister::ESP,
                PhysicalRegister::R8
                | PhysicalRegister::R8D
                | PhysicalRegister::R8W
                | PhysicalRegister::R8B => PhysicalRegister::R8D,
                PhysicalRegister::R9
                | PhysicalRegister::R9D
                | PhysicalRegister::R9W
                | PhysicalRegister::R9B => PhysicalRegister::R9D,
                PhysicalRegister::R10
                | PhysicalRegister::R10D
                | PhysicalRegister::R10W
                | PhysicalRegister::R10B => PhysicalRegister::R10D,
                PhysicalRegister::R11
                | PhysicalRegister::R11D
                | PhysicalRegister::R11W
                | PhysicalRegister::R11B => PhysicalRegister::R11D,
                PhysicalRegister::R12
                | PhysicalRegister::R12D
                | PhysicalRegister::R12W
                | PhysicalRegister::R12B => PhysicalRegister::R12D,
                PhysicalRegister::R13
                | PhysicalRegister::R13D
                | PhysicalRegister::R13W
                | PhysicalRegister::R13B => PhysicalRegister::R13D,
                PhysicalRegister::R14
                | PhysicalRegister::R14D
                | PhysicalRegister::R14W
                | PhysicalRegister::R14B => PhysicalRegister::R14D,
                PhysicalRegister::R15
                | PhysicalRegister::R15D
                | PhysicalRegister::R15W
                | PhysicalRegister::R15B => PhysicalRegister::R15D,
                PhysicalRegister::RIP | PhysicalRegister::EIP | PhysicalRegister::IP => {
                    PhysicalRegister::EIP
                }
                PhysicalRegister::RFLAGS | PhysicalRegister::EFLAGS | PhysicalRegister::FLAGS => {
                    // There is no need to resize the %rflags/%eflags/%flags register
                    self
                }
            },
            8 => match self {
                PhysicalRegister::RAX
                | PhysicalRegister::EAX
                | PhysicalRegister::AX
                | PhysicalRegister::AH
                | PhysicalRegister::AL => PhysicalRegister::RAX,
                PhysicalRegister::RBX
                | PhysicalRegister::EBX
                | PhysicalRegister::BX
                | PhysicalRegister::BH
                | PhysicalRegister::BL => PhysicalRegister::RBX,
                PhysicalRegister::RCX
                | PhysicalRegister::ECX
                | PhysicalRegister::CX
                | PhysicalRegister::CH
                | PhysicalRegister::CL => PhysicalRegister::RCX,
                PhysicalRegister::RDX
                | PhysicalRegister::EDX
                | PhysicalRegister::DX
                | PhysicalRegister::DH
                | PhysicalRegister::DL => PhysicalRegister::RDX,
                PhysicalRegister::RDI
                | PhysicalRegister::EDI
                | PhysicalRegister::DI
                | PhysicalRegister::DIL => PhysicalRegister::RDI,
                PhysicalRegister::RSI
                | PhysicalRegister::ESI
                | PhysicalRegister::SI
                | PhysicalRegister::SIL => PhysicalRegister::RSI,
                PhysicalRegister::RBP
                | PhysicalRegister::EBP
                | PhysicalRegister::BP
                | PhysicalRegister::BPL => PhysicalRegister::RBP,
                PhysicalRegister::RSP
                | PhysicalRegister::ESP
                | PhysicalRegister::SP
                | PhysicalRegister::SPL => PhysicalRegister::RSP,
                PhysicalRegister::R8
                | PhysicalRegister::R8D
                | PhysicalRegister::R8W
                | PhysicalRegister::R8B => PhysicalRegister::R8,
                PhysicalRegister::R9
                | PhysicalRegister::R9D
                | PhysicalRegister::R9W
                | PhysicalRegister::R9B => PhysicalRegister::R9,
                PhysicalRegister::R10
                | PhysicalRegister::R10D
                | PhysicalRegister::R10W
                | PhysicalRegister::R10B => PhysicalRegister::R10,
                PhysicalRegister::R11
                | PhysicalRegister::R11D
                | PhysicalRegister::R11W
                | PhysicalRegister::R11B => PhysicalRegister::R11,
                PhysicalRegister::R12
                | PhysicalRegister::R12D
                | PhysicalRegister::R12W
                | PhysicalRegister::R12B => PhysicalRegister::R12,
                PhysicalRegister::R13
                | PhysicalRegister::R13D
                | PhysicalRegister::R13W
                | PhysicalRegister::R13B => PhysicalRegister::R13,
                PhysicalRegister::R14
                | PhysicalRegister::R14D
                | PhysicalRegister::R14W
                | PhysicalRegister::R14B => PhysicalRegister::R14,
                PhysicalRegister::R15
                | PhysicalRegister::R15D
                | PhysicalRegister::R15W
                | PhysicalRegister::R15B => PhysicalRegister::R15,
                PhysicalRegister::RIP | PhysicalRegister::EIP | PhysicalRegister::IP => {
                    PhysicalRegister::RIP
                }
                PhysicalRegister::RFLAGS | PhysicalRegister::EFLAGS | PhysicalRegister::FLAGS => {
                    // There is no need to resize the %rflags/%eflags/%flags register
                    self
                }
            },

            size => panic!("Unable to convert {} to {}-bit register", self, size * 8),
        }
    }

    /// Check if two registers belong to the same group, e.g. [`PhysicalRegister::RAX`], [`PhysicalRegister::EAX`], etc.
    pub fn in_group(reg_a: PhysicalRegister, reg_b: PhysicalRegister) -> bool {
        reg_a.resize(8) == reg_b.resize(8)
    }
}

impl TryFrom<Operand> for PhysicalRegister {
    type Error = ();

    fn try_from(value: Operand) -> Result<Self, Self::Error> {
        match value {
            Operand::LocalVariable(_) => Err(()),
            Operand::GlobalVariable(_) => Err(()),
            Operand::GlobalVariableWithOffset(_, _) => Err(()),
            Operand::Function(_) => Err(()),
            Operand::Label(_) => Err(()),
            Operand::Immediate(_) => Err(()),
            Operand::VirtualRegister(_) => Err(()),
            Operand::VirtualRegisterPair(_, _) => Err(()),
            Operand::PhysicalRegister(phys_reg) => Ok(phys_reg),
            Operand::PhysicalRegisterPair(_, _) => Err(()),
            Operand::VirtualRegisterIndirect(_) => Err(()),
            Operand::PhysicalRegisterIndirect(_) => Err(()),
            Operand::Blob(_) => Err(()),
            Operand::Null(_) => Err(()),
            Operand::String(_) => Err(()),
        }
    }
}

impl Display for PhysicalRegister {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PhysicalRegister::RAX => write!(f, "%rax"),
            PhysicalRegister::RBX => write!(f, "%rbx"),
            PhysicalRegister::RCX => write!(f, "%rcx"),
            PhysicalRegister::RDX => write!(f, "%rdx"),
            PhysicalRegister::RDI => write!(f, "%rdi"),
            PhysicalRegister::RSI => write!(f, "%rsi"),
            PhysicalRegister::RBP => write!(f, "%rbp"),
            PhysicalRegister::RSP => write!(f, "%rsp"),
            PhysicalRegister::R8 => write!(f, "%r8"),
            PhysicalRegister::R9 => write!(f, "%r9"),
            PhysicalRegister::R10 => write!(f, "%r10"),
            PhysicalRegister::R11 => write!(f, "%r11"),
            PhysicalRegister::R12 => write!(f, "%r12"),
            PhysicalRegister::R13 => write!(f, "%r13"),
            PhysicalRegister::R14 => write!(f, "%r14"),
            PhysicalRegister::R15 => write!(f, "%r15"),
            PhysicalRegister::RIP => write!(f, "%rip"),
            PhysicalRegister::RFLAGS => write!(f, "%rflags"),
            PhysicalRegister::EAX => write!(f, "%eax"),
            PhysicalRegister::EBX => write!(f, "%ebx"),
            PhysicalRegister::ECX => write!(f, "%ecx"),
            PhysicalRegister::EDX => write!(f, "%edx"),
            PhysicalRegister::EDI => write!(f, "%edi"),
            PhysicalRegister::ESI => write!(f, "%esi"),
            PhysicalRegister::EBP => write!(f, "%ebp"),
            PhysicalRegister::ESP => write!(f, "%esp"),
            PhysicalRegister::R8D => write!(f, "%r8d"),
            PhysicalRegister::R9D => write!(f, "%r9d"),
            PhysicalRegister::R10D => write!(f, "%r10d"),
            PhysicalRegister::R11D => write!(f, "%r11d"),
            PhysicalRegister::R12D => write!(f, "%r12d"),
            PhysicalRegister::R13D => write!(f, "%r13d"),
            PhysicalRegister::R14D => write!(f, "%r14d"),
            PhysicalRegister::R15D => write!(f, "%r15d"),
            PhysicalRegister::EIP => write!(f, "%eip"),
            PhysicalRegister::EFLAGS => write!(f, "%eflags"),
            PhysicalRegister::AX => write!(f, "%ax"),
            PhysicalRegister::BX => write!(f, "%bx"),
            PhysicalRegister::CX => write!(f, "%cx"),
            PhysicalRegister::DX => write!(f, "%dx"),
            PhysicalRegister::DI => write!(f, "%di"),
            PhysicalRegister::SI => write!(f, "%si"),
            PhysicalRegister::BP => write!(f, "%bp"),
            PhysicalRegister::SP => write!(f, "%sp"),
            PhysicalRegister::R8W => write!(f, "%r8w"),
            PhysicalRegister::R9W => write!(f, "%r9w"),
            PhysicalRegister::R10W => write!(f, "%r10w"),
            PhysicalRegister::R11W => write!(f, "%r11w"),
            PhysicalRegister::R12W => write!(f, "%r12w"),
            PhysicalRegister::R13W => write!(f, "%r13w"),
            PhysicalRegister::R14W => write!(f, "%r14w"),
            PhysicalRegister::R15W => write!(f, "%r15w"),
            PhysicalRegister::IP => write!(f, "%ip"),
            PhysicalRegister::FLAGS => write!(f, "%flags"),
            PhysicalRegister::AH => write!(f, "%ah"),
            PhysicalRegister::BH => write!(f, "%bh"),
            PhysicalRegister::CH => write!(f, "%ch"),
            PhysicalRegister::DH => write!(f, "%dh"),
            PhysicalRegister::AL => write!(f, "%al"),
            PhysicalRegister::BL => write!(f, "%bl"),
            PhysicalRegister::CL => write!(f, "%cl"),
            PhysicalRegister::DL => write!(f, "%dl"),
            PhysicalRegister::SIL => write!(f, "%sil"),
            PhysicalRegister::DIL => write!(f, "%dil"),
            PhysicalRegister::BPL => write!(f, "%bpl"),
            PhysicalRegister::SPL => write!(f, "%spl"),
            PhysicalRegister::R8B => write!(f, "%r8b"),
            PhysicalRegister::R9B => write!(f, "%r9b"),
            PhysicalRegister::R10B => write!(f, "%r10b"),
            PhysicalRegister::R11B => write!(f, "%r11b"),
            PhysicalRegister::R12B => write!(f, "%r12b"),
            PhysicalRegister::R13B => write!(f, "%r13b"),
            PhysicalRegister::R14B => write!(f, "%r14b"),
            PhysicalRegister::R15B => write!(f, "%r15b"),
        }
    }
}

impl PhysicalRegister {
    /// Check if a register is `callee-saved` (`rbx, rsp, rbp, r12, r13, r14, r15`).
    pub fn is_callee_saved(&self) -> bool {
        match self {
            PhysicalRegister::RAX => false,
            PhysicalRegister::RBX => true,
            PhysicalRegister::RCX => false,
            PhysicalRegister::RDX => false,
            PhysicalRegister::RDI => false,
            PhysicalRegister::RSI => false,
            PhysicalRegister::RBP => true,
            PhysicalRegister::RSP => true,
            PhysicalRegister::R8 => false,
            PhysicalRegister::R9 => false,
            PhysicalRegister::R10 => false,
            PhysicalRegister::R11 => false,
            PhysicalRegister::R12 => true,
            PhysicalRegister::R13 => true,
            PhysicalRegister::R14 => true,
            PhysicalRegister::R15 => true,
            PhysicalRegister::RIP => false,
            PhysicalRegister::RFLAGS => false,
            PhysicalRegister::EAX => false,
            PhysicalRegister::EBX => true,
            PhysicalRegister::ECX => false,
            PhysicalRegister::EDX => false,
            PhysicalRegister::EDI => false,
            PhysicalRegister::ESI => false,
            PhysicalRegister::EBP => true,
            PhysicalRegister::ESP => true,
            PhysicalRegister::R8D => false,
            PhysicalRegister::R9D => false,
            PhysicalRegister::R10D => false,
            PhysicalRegister::R11D => false,
            PhysicalRegister::R12D => true,
            PhysicalRegister::R13D => true,
            PhysicalRegister::R14D => true,
            PhysicalRegister::R15D => true,
            PhysicalRegister::EIP => false,
            PhysicalRegister::EFLAGS => false,
            PhysicalRegister::AX => false,
            PhysicalRegister::BX => true,
            PhysicalRegister::CX => false,
            PhysicalRegister::DX => false,
            PhysicalRegister::DI => false,
            PhysicalRegister::SI => false,
            PhysicalRegister::BP => true,
            PhysicalRegister::SP => true,
            PhysicalRegister::R8W => false,
            PhysicalRegister::R9W => false,
            PhysicalRegister::R10W => false,
            PhysicalRegister::R11W => false,
            PhysicalRegister::R12W => true,
            PhysicalRegister::R13W => true,
            PhysicalRegister::R14W => true,
            PhysicalRegister::R15W => true,
            PhysicalRegister::IP => false,
            PhysicalRegister::FLAGS => false,
            PhysicalRegister::AH => false,
            PhysicalRegister::BH => true,
            PhysicalRegister::CH => false,
            PhysicalRegister::DH => false,
            PhysicalRegister::AL => false,
            PhysicalRegister::BL => true,
            PhysicalRegister::CL => false,
            PhysicalRegister::DL => false,
            PhysicalRegister::SIL => false,
            PhysicalRegister::DIL => false,
            PhysicalRegister::BPL => false,
            PhysicalRegister::SPL => false,
            PhysicalRegister::R8B => false,
            PhysicalRegister::R9B => false,
            PhysicalRegister::R10B => false,
            PhysicalRegister::R11B => false,
            PhysicalRegister::R12B => true,
            PhysicalRegister::R13B => true,
            PhysicalRegister::R14B => true,
            PhysicalRegister::R15B => true,
        }
    }

    /// Check if a register is `caller-saved` (`rax, rdi, rsi, rdx, rcx, r8, r9, r10, r11`).
    pub fn is_caller_saved(&self) -> bool {
        match self {
            PhysicalRegister::RAX => true,
            PhysicalRegister::RBX => false,
            PhysicalRegister::RCX => true,
            PhysicalRegister::RDX => true,
            PhysicalRegister::RDI => true,
            PhysicalRegister::RSI => true,
            PhysicalRegister::RBP => false,
            PhysicalRegister::RSP => false,
            PhysicalRegister::R8 => true,
            PhysicalRegister::R9 => true,
            PhysicalRegister::R10 => true,
            PhysicalRegister::R11 => true,
            PhysicalRegister::R12 => false,
            PhysicalRegister::R13 => false,
            PhysicalRegister::R14 => false,
            PhysicalRegister::R15 => false,
            PhysicalRegister::RIP => false,
            PhysicalRegister::RFLAGS => false,
            PhysicalRegister::EAX => true,
            PhysicalRegister::EBX => false,
            PhysicalRegister::ECX => true,
            PhysicalRegister::EDX => true,
            PhysicalRegister::EDI => true,
            PhysicalRegister::ESI => true,
            PhysicalRegister::EBP => false,
            PhysicalRegister::ESP => false,
            PhysicalRegister::R8D => true,
            PhysicalRegister::R9D => true,
            PhysicalRegister::R10D => true,
            PhysicalRegister::R11D => true,
            PhysicalRegister::R12D => false,
            PhysicalRegister::R13D => false,
            PhysicalRegister::R14D => false,
            PhysicalRegister::R15D => false,
            PhysicalRegister::EIP => false,
            PhysicalRegister::EFLAGS => false,
            PhysicalRegister::AX => true,
            PhysicalRegister::BX => false,
            PhysicalRegister::CX => true,
            PhysicalRegister::DX => true,
            PhysicalRegister::DI => true,
            PhysicalRegister::SI => true,
            PhysicalRegister::BP => false,
            PhysicalRegister::SP => false,
            PhysicalRegister::R8W => true,
            PhysicalRegister::R9W => true,
            PhysicalRegister::R10W => true,
            PhysicalRegister::R11W => true,
            PhysicalRegister::R12W => false,
            PhysicalRegister::R13W => false,
            PhysicalRegister::R14W => false,
            PhysicalRegister::R15W => false,
            PhysicalRegister::IP => false,
            PhysicalRegister::FLAGS => false,
            PhysicalRegister::AH => true,
            PhysicalRegister::BH => false,
            PhysicalRegister::CH => true,
            PhysicalRegister::DH => true,
            PhysicalRegister::AL => true,
            PhysicalRegister::BL => false,
            PhysicalRegister::CL => true,
            PhysicalRegister::DL => true,
            PhysicalRegister::SIL => true,
            PhysicalRegister::DIL => true,
            PhysicalRegister::BPL => false,
            PhysicalRegister::SPL => false,
            PhysicalRegister::R8B => true,
            PhysicalRegister::R9B => true,
            PhysicalRegister::R10B => true,
            PhysicalRegister::R11B => true,
            PhysicalRegister::R12B => false,
            PhysicalRegister::R13B => false,
            PhysicalRegister::R14B => false,
            PhysicalRegister::R15B => false,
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

impl VirtualRegister {
    /// Get size of [`VirtualRegister`] in bytes.
    pub fn size(&self) -> usize {
        self.size as usize
    }

    /// Resize [`VirtualRegister`].
    pub fn resize(&self, size: usize) -> Self {
        Self {
            identifier: self.identifier,
            size: size as _,
        }
    }
}

impl TryFrom<Operand> for VirtualRegister {
    type Error = ();

    fn try_from(value: Operand) -> Result<Self, Self::Error> {
        match value {
            Operand::LocalVariable(_) => Err(()),
            Operand::GlobalVariable(_) => Err(()),
            Operand::GlobalVariableWithOffset(_, _) => Err(()),
            Operand::Function(_) => Err(()),
            Operand::Label(_) => Err(()),
            Operand::Immediate(_) => Err(()),
            Operand::VirtualRegister(virt_reg) => Ok(virt_reg),
            Operand::VirtualRegisterPair(_, _) => Err(()),
            Operand::PhysicalRegister(_) => Err(()),
            Operand::PhysicalRegisterPair(_, _) => Err(()),
            Operand::VirtualRegisterIndirect(_) => Err(()),
            Operand::PhysicalRegisterIndirect(_) => Err(()),
            Operand::Blob(_) => Err(()),
            Operand::Null(_) => Err(()),
            Operand::String(_) => Err(()),
        }
    }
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

/// Memory accessed by virtual register.
#[derive(Debug, Clone)]
pub struct VirtualRegisterIndirect {
    /// Virtual Register
    pub virt_reg: VirtualRegister,
    /// Size of .
    pub size: u32,
}

impl VirtualRegisterIndirect {
    /// Get size of [`VirtualRegisterIndirect`] in bytes.
    pub fn size(&self) -> usize {
        self.size as usize
    }
}

impl TryFrom<Operand> for VirtualRegisterIndirect {
    type Error = ();

    fn try_from(value: Operand) -> Result<Self, Self::Error> {
        match value {
            Operand::LocalVariable(_) => Err(()),
            Operand::GlobalVariable(_) => Err(()),
            Operand::GlobalVariableWithOffset(_, _) => Err(()),
            Operand::Function(_) => Err(()),
            Operand::Label(_) => Err(()),
            Operand::Immediate(_) => Err(()),
            Operand::VirtualRegister(_) => Err(()),
            Operand::VirtualRegisterPair(_, _) => Err(()),
            Operand::PhysicalRegister(_) => Err(()),
            Operand::PhysicalRegisterPair(_, _) => Err(()),
            Operand::VirtualRegisterIndirect(virt_reg_indir) => Ok(virt_reg_indir),
            Operand::PhysicalRegisterIndirect(_) => Err(()),
            Operand::Blob(_) => Err(()),
            Operand::Null(_) => Err(()),
            Operand::String(_) => Err(()),
        }
    }
}

impl Display for VirtualRegisterIndirect {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "({})", self.virt_reg)
    }
}

impl PartialEq for VirtualRegisterIndirect {
    fn eq(&self, _other: &Self) -> bool {
        panic!("PartialEq is not supported by VirtualRegisterIndirect");
    }
}

impl Eq for VirtualRegisterIndirect {}

impl PartialOrd for VirtualRegisterIndirect {
    fn partial_cmp(&self, _other: &Self) -> Option<core::cmp::Ordering> {
        panic!("PartialEq is not supported by VirtualRegisterIndirect");
    }
}

impl Ord for VirtualRegisterIndirect {
    fn cmp(&self, _other: &Self) -> core::cmp::Ordering {
        panic!("PartialEq is not supported by VirtualRegisterIndirect");
    }
}

impl Hash for VirtualRegisterIndirect {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.virt_reg.hash(state)
    }
}

/// Memory accessed by physical register.
#[derive(Debug, Clone)]
pub struct PhysicalRegisterIndirect {
    /// Physical Register
    pub phys_reg: PhysicalRegister,
    /// Size of .
    pub size: u32,
}

impl PhysicalRegisterIndirect {
    /// Get size of [`PhysicalRegisterIndirect`] in bytes.
    pub fn size(&self) -> usize {
        self.size as usize
    }
}

impl TryFrom<Operand> for PhysicalRegisterIndirect {
    type Error = ();

    fn try_from(value: Operand) -> Result<Self, Self::Error> {
        match value {
            Operand::LocalVariable(_) => Err(()),
            Operand::GlobalVariable(_) => Err(()),
            Operand::GlobalVariableWithOffset(_, _) => Err(()),
            Operand::Function(_) => Err(()),
            Operand::Label(_) => Err(()),
            Operand::Immediate(_) => Err(()),
            Operand::VirtualRegister(_) => Err(()),
            Operand::VirtualRegisterPair(_, _) => Err(()),
            Operand::PhysicalRegister(_) => Err(()),
            Operand::PhysicalRegisterPair(_, _) => Err(()),
            Operand::VirtualRegisterIndirect(_) => Err(()),
            Operand::PhysicalRegisterIndirect(phys_reg_indir) => Ok(phys_reg_indir.clone()),
            Operand::Blob(_) => Err(()),
            Operand::Null(_) => Err(()),
            Operand::String(_) => Err(()),
        }
    }
}

impl Display for PhysicalRegisterIndirect {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "({})", self.phys_reg)
    }
}

impl PartialEq for PhysicalRegisterIndirect {
    fn eq(&self, _other: &Self) -> bool {
        panic!("PartialEq is not supported by PhysicalRegisterIndirect");
    }
}

impl Eq for PhysicalRegisterIndirect {}

impl PartialOrd for PhysicalRegisterIndirect {
    fn partial_cmp(&self, _other: &Self) -> Option<core::cmp::Ordering> {
        panic!("PartialEq is not supported by PhysicalRegisterIndirect");
    }
}

impl Ord for PhysicalRegisterIndirect {
    fn cmp(&self, _other: &Self) -> core::cmp::Ordering {
        panic!("PartialEq is not supported by PhysicalRegisterIndirect");
    }
}

impl Hash for PhysicalRegisterIndirect {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.phys_reg.hash(state)
    }
}
