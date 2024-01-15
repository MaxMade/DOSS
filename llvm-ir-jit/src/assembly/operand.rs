//! x86_64 Operands

use core::fmt::Display;

/// Generic abstraction
pub trait Operand {
    /// Get size of Operands in bytes.
    fn size(&self) -> usize;

    /// Get suitable instruction suffix, e.g. `q` for `movq $42, %(rbp)`.
    fn instruction_suffix(&self) -> &str {
        match self.size() {
            1 => "b",
            2 => "w",
            4 => "l",
            8 => "q",
            bytes => panic!("Unsupported Operand size: {} byte(s)", bytes),
        }
    }
}

/// x86_64 General purpose registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Register {
    /// 64-bit `RAX` register.
    RAX,
    /// 32-bit `EAX` register.
    EAX,
    /// 16-bit `AX` register (lower bits).
    AX,
    /// 8-bit `AH` register (Higher bits).
    AH,
    /// 8-bit `AL` register (lower bits).
    AL,
    /// 64-bit `RBX` register.
    RBX,
    /// 32-bit `EBX` register.
    EBX,
    /// 16-bit `BX` register (lower bits).
    BX,
    /// 8-bit `BH` register (Higher bits).
    BH,
    /// 8-bit `BL` register (lower bits).
    BL,
    /// 64-bit `RCX` register.
    RCX,
    /// 32-bit `ECX` register.
    ECX,
    /// 16-bit `CX` register (lower bits).
    CX,
    /// 8-bit `CH` register (Higher bits).
    CH,
    /// 8-bit `CL` register (lower bits).
    CL,
    /// 64-bit `RDX` register.
    RDX,
    /// 32-bit `EDX` register.
    EDX,
    /// 16-bit `DX` register (lower bits).
    DX,
    /// 8-bit `DH` register (Higher bits).
    DH,
    /// 8-bit `DL` register (lower bits).
    DL,
    /// 64-bit `RSI` register.
    RSI,
    /// 32-bit `ESX` register.
    ESI,
    /// 16-bit `AX` register (lower bits).
    SI,
    /// 64-bit `RDI` register.
    RDI,
    /// 32-bit `EDI` register.
    EDI,
    /// 16-bit `AX` register (lower bits).
    DI,
    /// 64-bit `RBP` register.
    RBP,
    /// 32-bit `EBP` register.
    EBP,
    /// 16-bit `AX` register (lower bits).
    BP,
    /// 64-bit `RSP` register.
    RSP,
    /// 32-bit `ESP` register.
    ESP,
    /// 16-bit `AX` register (lower bits).
    SP,
    /// 64-bit `R8` register.
    R8,
    /// 64-bit `RX` register.
    R9,
    /// 64-bit `R10` register.
    R10,
    /// 64-bit `R11` register.
    R11,
    /// 64-bit `R12` register.
    R12,
    /// 64-bit `R13` register.
    R13,
    /// 64-bit `R14` register.
    R14,
    /// 64-bit `R15` register.
    R15,
}

impl Display for Register {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Register::RAX => write!(f, "%rax"),
            Register::EAX => write!(f, "%eax"),
            Register::AX => write!(f, "%ax"),
            Register::AH => write!(f, "%ah"),
            Register::AL => write!(f, "%al"),
            Register::RBX => write!(f, "%rbx"),
            Register::EBX => write!(f, "%ebx"),
            Register::BX => write!(f, "%bx"),
            Register::BH => write!(f, "%bh"),
            Register::BL => write!(f, "%bl"),
            Register::RCX => write!(f, "%rcx"),
            Register::ECX => write!(f, "%ecx"),
            Register::CX => write!(f, "%cx"),
            Register::CH => write!(f, "%ch"),
            Register::CL => write!(f, "%cl"),
            Register::RDX => write!(f, "%rdx"),
            Register::EDX => write!(f, "%edx"),
            Register::DX => write!(f, "%dx"),
            Register::DH => write!(f, "%dh"),
            Register::DL => write!(f, "%dl"),
            Register::RSI => write!(f, "%rsi"),
            Register::ESI => write!(f, "%esi"),
            Register::SI => write!(f, "%si"),
            Register::RDI => write!(f, "%rdi"),
            Register::EDI => write!(f, "%edi"),
            Register::DI => write!(f, "%di"),
            Register::RBP => write!(f, "%rbp"),
            Register::EBP => write!(f, "%ebp"),
            Register::BP => write!(f, "%bp"),
            Register::RSP => write!(f, "%rsp"),
            Register::ESP => write!(f, "%esp"),
            Register::SP => write!(f, "%sp"),
            Register::R8 => write!(f, "%r8"),
            Register::R9 => write!(f, "%r9"),
            Register::R10 => write!(f, "%r10"),
            Register::R11 => write!(f, "%r11"),
            Register::R12 => write!(f, "%r12"),
            Register::R13 => write!(f, "%r13"),
            Register::R14 => write!(f, "%r14"),
            Register::R15 => write!(f, "%r15"),
        }
    }
}

impl Operand for Register {
    fn size(&self) -> usize {
        match self {
            Register::RAX => 8,
            Register::EAX => 4,
            Register::AX => 2,
            Register::AH => 1,
            Register::AL => 1,
            Register::RBX => 8,
            Register::EBX => 4,
            Register::BX => 2,
            Register::BH => 1,
            Register::BL => 1,
            Register::RCX => 8,
            Register::ECX => 4,
            Register::CX => 2,
            Register::CH => 1,
            Register::CL => 1,
            Register::RDX => 8,
            Register::EDX => 4,
            Register::DX => 2,
            Register::DH => 1,
            Register::DL => 1,
            Register::RSI => 8,
            Register::ESI => 4,
            Register::SI => 2,
            Register::RDI => 8,
            Register::EDI => 4,
            Register::DI => 2,
            Register::RBP => 8,
            Register::EBP => 4,
            Register::BP => 2,
            Register::RSP => 8,
            Register::ESP => 4,
            Register::SP => 2,
            Register::R8 => 8,
            Register::R9 => 8,
            Register::R10 => 8,
            Register::R11 => 8,
            Register::R12 => 8,
            Register::R13 => 8,
            Register::R14 => 8,
            Register::R15 => 8,
        }
    }
}

/// Immediate value (e.g. `$42`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Immediate {
    /// 8-bit Immediate value.
    Immediate8(i8),
    /// 16-bit Immediate value.
    Immediate16(i16),
    /// 32-bit Immediate value.
    Immediate32(i32),
    /// 64-bit Immediate value.
    Immediate64(i64),
}

impl Operand for Immediate {
    fn size(&self) -> usize {
        match self {
            Immediate::Immediate8(_) => 1,
            Immediate::Immediate16(_) => 2,
            Immediate::Immediate32(_) => 4,
            Immediate::Immediate64(_) => 8,
        }
    }
}

impl Display for Immediate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Immediate::Immediate8(value) => write!(f, "${}", value),
            Immediate::Immediate16(value) => write!(f, "${}", value),
            Immediate::Immediate32(value) => write!(f, "${}", value),
            Immediate::Immediate64(value) => write!(f, "${}", value),
        }
    }
}

/// Scaling factor for memory operands
#[derive(Debug, Clone, Copy)]
pub enum Scale {
    /// Scaling factor `1`.
    Scale1 = 1,
    /// Scaling factor `2`.
    Scale2 = 2,
    /// Scaling factor `4`.
    Scale4 = 4,
    /// Scaling factor `8`.
    Scale8 = 8,
}

impl Display for Scale {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Scale::Scale1 => write!(f, "1"),
            Scale::Scale2 => write!(f, "2"),
            Scale::Scale4 => write!(f, "4"),
            Scale::Scale8 => write!(f, "8"),
        }
    }
}

/// Memory operand
#[derive(Debug, Clone, Copy)]
pub struct Memory {
    size: usize,
    base: Option<Register>,
    index: Option<Register>,
    scale: Option<Scale>,
    displacement: Option<Immediate>,
}

impl Operand for Memory {
    fn size(&self) -> usize {
        self.size
    }
}

impl Memory {
    /// Get [`Memory`] operand for e.g. `mov %eax, ($42)`.
    pub fn displacement(size: usize, displacement: Immediate) -> Memory {
        Self {
            size,
            base: None,
            index: None,
            scale: None,
            displacement: Some(displacement),
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, (%ebx)`.
    pub fn base(size: usize, base: Register) -> Memory {
        Self {
            size,
            base: Some(base),
            index: None,
            scale: None,
            displacement: None,
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, (%ebx, %ecx)`.
    pub fn base_index(size: usize, base: Register, index: Register) -> Memory {
        Self {
            size,
            base: Some(base),
            index: Some(index),
            scale: Some(Scale::Scale1),
            displacement: None,
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, $42(%ebx)`.
    pub fn base_displacement(size: usize, base: Register, displacement: Immediate) -> Memory {
        Self {
            size,
            base: Some(base),
            index: None,
            scale: Some(Scale::Scale1),
            displacement: Some(displacement),
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, 42(%ebx, %ecx)`.
    pub fn base_index_displacement(
        size: usize,
        base: Register,
        index: Register,
        displacement: Immediate,
    ) -> Memory {
        Self {
            size,
            base: Some(base),
            index: Some(index),
            scale: Some(Scale::Scale1),
            displacement: Some(displacement),
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, (%ebx, %ecx, 8)`.
    pub fn base_index_scale(size: usize, base: Register, index: Register, scale: Scale) -> Memory {
        Self {
            size,
            base: Some(base),
            index: Some(index),
            scale: Some(scale),
            displacement: None,
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, 42(%ebx, 8)`.
    pub fn index_scale_displacement(
        size: usize,
        index: Register,
        scale: Scale,
        displacement: Immediate,
    ) -> Memory {
        Self {
            size,
            base: None,
            index: Some(index),
            scale: Some(scale),
            displacement: Some(displacement),
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, 42(%ebx, %ecx, 8)`.
    pub fn base_index_scale_displacement(
        size: usize,
        base: Register,
        index: Register,
        scale: Scale,
        displacement: Immediate,
    ) -> Memory {
        Self {
            size,
            base: Some(base),
            index: Some(index),
            scale: Some(scale),
            displacement: Some(displacement),
        }
    }
}

impl Display for Memory {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(displacement) = self.displacement {
            let value = match displacement {
                Immediate::Immediate8(value) => value as i64,
                Immediate::Immediate16(value) => value as i64,
                Immediate::Immediate32(value) => value as i64,
                Immediate::Immediate64(value) => value as i64,
            };
            write!(f, "{}", value)?;
        }

        write!(f, "(")?;

        if let Some(base) = self.base {
            write!(f, "{}", base)?;
            if self.index.is_some() || self.scale.is_some() {
                write!(f, ", ")?;
            }
        }

        if let Some(index) = self.index {
            write!(f, "{}", index)?;
            if self.scale.is_some() {
                write!(f, ", ")?;
            }
        }

        if let Some(scale) = self.scale {
            write!(f, "{}", scale)?;
        }

        write!(f, ")")?;

        Ok(())
    }
}

/// Label Pseudo-Operand
#[derive(Debug, Clone, Copy)]
pub struct Label(usize);

impl Label {
    /// Create a new label from unique identifier (in scope of current function).
    pub const fn new(identifier: usize) -> Self {
        Self(identifier)
    }
}

impl Display for Label {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, ".L{}", self.0)
    }
}

impl Operand for Label {
    fn size(&self) -> usize {
        8
    }
}

/// Scaling factor for memory operands
#[derive(Debug, Clone, Copy)]
pub enum Operands {
    /// General-purpose register.
    Register(Register),
    /// Immediate value.
    Immediate(Immediate),
    /// Memory operand
    Memory(Memory),
    /// Label Pseudo-Operand
    Label(Label),
}

impl Display for Operands {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Operands::Register(register) => write!(f, "{}", register),
            Operands::Immediate(immediate) => write!(f, "{}", immediate),
            Operands::Memory(memory) => write!(f, "{}", memory),
            Operands::Label(label) => write!(f, "{}", label),
        }
    }
}

impl Operand for Operands {
    fn size(&self) -> usize {
        match self {
            Operands::Register(operand) => operand.size(),
            Operands::Immediate(operand) => operand.size(),
            Operands::Memory(operand) => operand.size(),
            Operands::Label(operand) => operand.size(),
        }
    }
}
