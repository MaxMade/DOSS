//! x86_64 Operands

use core::borrow::Borrow;
use core::fmt::Display;
use core::num::TryFromIntError;
use core::sync::atomic::AtomicU64;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

use super::instruction::Prefix;

/// Generic abstraction
pub trait Operand {
    /// Get size of Operands in bytes.
    fn size(&self) -> usize;
}
/// x86_64 General purpose registers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Register {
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
    ///WThe 16-bit `R11W` register.
    R11W,
    ///WThe 16-bit `R12W` register.
    R12W,
    ///WThe 16-bit `R13W` register.
    R13W,
    ///WThe 16-bit `R14W` register.
    R14W,
    ///WThe 16-bit `R15W` register.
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

impl Register {
    /// Return equivalent register of appropriate size.
    pub fn resize(self, size: usize) -> Register {
        match size {
            1 => match self {
                Register::RAX | Register::EAX | Register::AX | Register::AH | Register::AL => {
                    Register::AL
                }
                Register::RBX | Register::EBX | Register::BX | Register::BH | Register::BL => {
                    Register::BL
                }
                Register::RCX | Register::ECX | Register::CX | Register::CH | Register::CL => {
                    Register::CL
                }
                Register::RDX | Register::EDX | Register::DX | Register::DH | Register::DL => {
                    Register::DL
                }
                Register::RDI | Register::EDI | Register::DI | Register::DIL => Register::DL,
                Register::RSI | Register::ESI | Register::SI | Register::SIL => Register::SIL,
                Register::RBP | Register::EBP | Register::BP | Register::BPL => Register::BPL,
                Register::RSP | Register::ESP | Register::SP | Register::SPL => Register::SPL,
                Register::R8 | Register::R8D | Register::R8W | Register::R8B => Register::R8B,
                Register::R9 | Register::R9D | Register::R9W | Register::R9B => Register::R9B,
                Register::R10 | Register::R10D | Register::R10W | Register::R10B => Register::R10B,
                Register::R11 | Register::R11D | Register::R11W | Register::R11B => Register::R11B,
                Register::R12 | Register::R12D | Register::R12W | Register::R12B => Register::R12B,
                Register::R13 | Register::R13D | Register::R13W | Register::R13B => Register::R13B,
                Register::R14 | Register::R14D | Register::R14W | Register::R14B => Register::R14B,
                Register::R15 | Register::R15D | Register::R15W | Register::R15B => Register::R15B,
                Register::RIP | Register::EIP | Register::IP => {
                    panic!("Unable to convert {} to 8-bit equivalent register", self)
                }
                Register::RFLAGS | Register::EFLAGS | Register::FLAGS => {
                    // There is no need to resize the %rflags/%eflags/%flags register
                    self
                }
            },
            2 => match self {
                Register::RAX | Register::EAX | Register::AX | Register::AH | Register::AL => {
                    Register::AX
                }
                Register::RBX | Register::EBX | Register::BX | Register::BH | Register::BL => {
                    Register::BX
                }
                Register::RCX | Register::ECX | Register::CX | Register::CH | Register::CL => {
                    Register::CX
                }
                Register::RDX | Register::EDX | Register::DX | Register::DH | Register::DL => {
                    Register::DX
                }
                Register::RDI | Register::EDI | Register::DI | Register::DIL => Register::DI,
                Register::RSI | Register::ESI | Register::SI | Register::SIL => Register::SI,
                Register::RBP | Register::EBP | Register::BP | Register::BPL => Register::BP,
                Register::RSP | Register::ESP | Register::SP | Register::SPL => Register::SP,
                Register::R8 | Register::R8D | Register::R8W | Register::R8B => Register::R8W,
                Register::R9 | Register::R9D | Register::R9W | Register::R9B => Register::R9W,
                Register::R10 | Register::R10D | Register::R10W | Register::R10B => Register::R10W,
                Register::R11 | Register::R11D | Register::R11W | Register::R11B => Register::R11W,
                Register::R12 | Register::R12D | Register::R12W | Register::R12B => Register::R12W,
                Register::R13 | Register::R13D | Register::R13W | Register::R13B => Register::R13W,
                Register::R14 | Register::R14D | Register::R14W | Register::R14B => Register::R14W,
                Register::R15 | Register::R15D | Register::R15W | Register::R15B => Register::R15W,
                Register::RIP | Register::EIP | Register::IP => Register::IP,
                Register::RFLAGS | Register::EFLAGS | Register::FLAGS => {
                    // There is no need to resize the %rflags/%eflags/%flags register
                    self
                }
            },

            4 => match self {
                Register::RAX | Register::EAX | Register::AX | Register::AH | Register::AL => {
                    Register::EAX
                }
                Register::RBX | Register::EBX | Register::BX | Register::BH | Register::BL => {
                    Register::EBX
                }
                Register::RCX | Register::ECX | Register::CX | Register::CH | Register::CL => {
                    Register::ECX
                }
                Register::RDX | Register::EDX | Register::DX | Register::DH | Register::DL => {
                    Register::EDX
                }
                Register::RDI | Register::EDI | Register::DI | Register::DIL => Register::EDI,
                Register::RSI | Register::ESI | Register::SI | Register::SIL => Register::ESI,
                Register::RBP | Register::EBP | Register::BP | Register::BPL => Register::EBP,
                Register::RSP | Register::ESP | Register::SP | Register::SPL => Register::ESP,
                Register::R8 | Register::R8D | Register::R8W | Register::R8B => Register::R8D,
                Register::R9 | Register::R9D | Register::R9W | Register::R9B => Register::R9D,
                Register::R10 | Register::R10D | Register::R10W | Register::R10B => Register::R10D,
                Register::R11 | Register::R11D | Register::R11W | Register::R11B => Register::R11D,
                Register::R12 | Register::R12D | Register::R12W | Register::R12B => Register::R12D,
                Register::R13 | Register::R13D | Register::R13W | Register::R13B => Register::R13D,
                Register::R14 | Register::R14D | Register::R14W | Register::R14B => Register::R14D,
                Register::R15 | Register::R15D | Register::R15W | Register::R15B => Register::R15D,
                Register::RIP | Register::EIP | Register::IP => Register::EIP,
                Register::RFLAGS | Register::EFLAGS | Register::FLAGS => {
                    // There is no need to resize the %rflags/%eflags/%flags register
                    self
                }
            },
            8 => match self {
                Register::RAX | Register::EAX | Register::AX | Register::AH | Register::AL => {
                    Register::RAX
                }
                Register::RBX | Register::EBX | Register::BX | Register::BH | Register::BL => {
                    Register::RBX
                }
                Register::RCX | Register::ECX | Register::CX | Register::CH | Register::CL => {
                    Register::RCX
                }
                Register::RDX | Register::EDX | Register::DX | Register::DH | Register::DL => {
                    Register::RDX
                }
                Register::RDI | Register::EDI | Register::DI | Register::DIL => Register::RDI,
                Register::RSI | Register::ESI | Register::SI | Register::SIL => Register::RSI,
                Register::RBP | Register::EBP | Register::BP | Register::BPL => Register::RBP,
                Register::RSP | Register::ESP | Register::SP | Register::SPL => Register::RSP,
                Register::R8 | Register::R8D | Register::R8W | Register::R8B => Register::R8,
                Register::R9 | Register::R9D | Register::R9W | Register::R9B => Register::R9,
                Register::R10 | Register::R10D | Register::R10W | Register::R10B => Register::R10,
                Register::R11 | Register::R11D | Register::R11W | Register::R11B => Register::R11,
                Register::R12 | Register::R12D | Register::R12W | Register::R12B => Register::R12,
                Register::R13 | Register::R13D | Register::R13W | Register::R13B => Register::R13,
                Register::R14 | Register::R14D | Register::R14W | Register::R14B => Register::R14,
                Register::R15 | Register::R15D | Register::R15W | Register::R15B => Register::R15,
                Register::RIP | Register::EIP | Register::IP => Register::RIP,
                Register::RFLAGS | Register::EFLAGS | Register::FLAGS => {
                    // There is no need to resize the %rflags/%eflags/%flags register
                    self
                }
            },

            size => panic!("Unable to convert {} to {}-bit register", self, size * 8),
        }
    }

    /// Check if two registers belong to the same group, e.g. [`Register::RAX`], [`Register::EAX`], etc.
    pub fn in_group(reg_a: Register, reg_b: Register) -> bool {
        reg_a.resize(8) == reg_b.resize(8)
    }
}

impl Display for Register {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Register::RAX => write!(f, "%rax"),
            Register::RBX => write!(f, "%rbx"),
            Register::RCX => write!(f, "%rcx"),
            Register::RDX => write!(f, "%rdx"),
            Register::RDI => write!(f, "%rdi"),
            Register::RSI => write!(f, "%rsi"),
            Register::RBP => write!(f, "%rbp"),
            Register::RSP => write!(f, "%rsp"),
            Register::R8 => write!(f, "%r8"),
            Register::R9 => write!(f, "%r9"),
            Register::R10 => write!(f, "%r10"),
            Register::R11 => write!(f, "%r11"),
            Register::R12 => write!(f, "%r12"),
            Register::R13 => write!(f, "%r13"),
            Register::R14 => write!(f, "%r14"),
            Register::R15 => write!(f, "%r15"),
            Register::RIP => write!(f, "%rip"),
            Register::RFLAGS => write!(f, "%rflags"),
            Register::EAX => write!(f, "%eax"),
            Register::EBX => write!(f, "%ebx"),
            Register::ECX => write!(f, "%ecx"),
            Register::EDX => write!(f, "%edx"),
            Register::EDI => write!(f, "%edi"),
            Register::ESI => write!(f, "%esi"),
            Register::EBP => write!(f, "%ebp"),
            Register::ESP => write!(f, "%esp"),
            Register::R8D => write!(f, "%r8d"),
            Register::R9D => write!(f, "%r9d"),
            Register::R10D => write!(f, "%r10d"),
            Register::R11D => write!(f, "%r11d"),
            Register::R12D => write!(f, "%r12d"),
            Register::R13D => write!(f, "%r13d"),
            Register::R14D => write!(f, "%r14d"),
            Register::R15D => write!(f, "%r15d"),
            Register::EIP => write!(f, "%eip"),
            Register::EFLAGS => write!(f, "%eflags"),
            Register::AX => write!(f, "%ax"),
            Register::BX => write!(f, "%bx"),
            Register::CX => write!(f, "%cx"),
            Register::DX => write!(f, "%dx"),
            Register::DI => write!(f, "%di"),
            Register::SI => write!(f, "%si"),
            Register::BP => write!(f, "%bp"),
            Register::SP => write!(f, "%sp"),
            Register::R8W => write!(f, "%r8w"),
            Register::R9W => write!(f, "%r9w"),
            Register::R10W => write!(f, "%r10w"),
            Register::R11W => write!(f, "%r11w"),
            Register::R12W => write!(f, "%r12w"),
            Register::R13W => write!(f, "%r13w"),
            Register::R14W => write!(f, "%r14w"),
            Register::R15W => write!(f, "%r15w"),
            Register::IP => write!(f, "%ip"),
            Register::FLAGS => write!(f, "%flags"),
            Register::AH => write!(f, "%ah"),
            Register::BH => write!(f, "%bh"),
            Register::CH => write!(f, "%ch"),
            Register::DH => write!(f, "%dh"),
            Register::AL => write!(f, "%al"),
            Register::BL => write!(f, "%bl"),
            Register::CL => write!(f, "%cl"),
            Register::DL => write!(f, "%dl"),
            Register::SIL => write!(f, "%sil"),
            Register::DIL => write!(f, "%dil"),
            Register::BPL => write!(f, "%bpl"),
            Register::SPL => write!(f, "%spl"),
            Register::R8B => write!(f, "%r8b"),
            Register::R9B => write!(f, "%r9b"),
            Register::R10B => write!(f, "%r10b"),
            Register::R11B => write!(f, "%r11b"),
            Register::R12B => write!(f, "%r12b"),
            Register::R13B => write!(f, "%r13b"),
            Register::R14B => write!(f, "%r14b"),
            Register::R15B => write!(f, "%r15b"),
        }
    }
}

impl Operand for Register {
    fn size(&self) -> usize {
        match self {
            Register::RAX => 8,
            Register::RBX => 8,
            Register::RCX => 8,
            Register::RDX => 8,
            Register::RDI => 8,
            Register::RSI => 8,
            Register::RBP => 8,
            Register::RSP => 8,
            Register::R8 => 8,
            Register::R9 => 8,
            Register::R10 => 8,
            Register::R11 => 8,
            Register::R12 => 8,
            Register::R13 => 8,
            Register::R14 => 8,
            Register::R15 => 8,
            Register::RIP => 8,
            Register::RFLAGS => 8,

            Register::EAX => 4,
            Register::EBX => 4,
            Register::ECX => 4,
            Register::EDX => 4,
            Register::EDI => 4,
            Register::ESI => 4,
            Register::EBP => 4,
            Register::ESP => 4,
            Register::R8D => 4,
            Register::R9D => 4,
            Register::R10D => 4,
            Register::R11D => 4,
            Register::R12D => 4,
            Register::R13D => 4,
            Register::R14D => 4,
            Register::R15D => 4,
            Register::EIP => 4,
            Register::EFLAGS => 4,

            Register::AX => 2,
            Register::BX => 2,
            Register::CX => 2,
            Register::DX => 2,
            Register::DI => 2,
            Register::SI => 2,
            Register::BP => 2,
            Register::SP => 2,
            Register::R8W => 2,
            Register::R9W => 2,
            Register::R10W => 2,
            Register::R11W => 2,
            Register::R12W => 2,
            Register::R13W => 2,
            Register::R14W => 2,
            Register::R15W => 2,
            Register::IP => 2,
            Register::FLAGS => 2,

            Register::AH => 1,
            Register::BH => 1,
            Register::CH => 1,
            Register::DH => 1,
            Register::AL => 1,
            Register::BL => 1,
            Register::CL => 1,
            Register::DL => 1,
            Register::SIL => 1,
            Register::DIL => 1,
            Register::BPL => 1,
            Register::SPL => 1,
            Register::R8B => 1,
            Register::R9B => 1,
            Register::R10B => 1,
            Register::R11B => 1,
            Register::R12B => 1,
            Register::R13B => 1,
            Register::R14B => 1,
            Register::R15B => 1,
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

impl Immediate {
    /// Convert `i64` to smallest possible `Immediate`.
    pub fn smallest_imm(value: i64) -> Self {
        if let Ok(imm) = i8::try_from(value) {
            return Immediate::Immediate8(imm);
        }

        if let Ok(imm) = i16::try_from(value) {
            return Immediate::Immediate16(imm);
        }

        if let Ok(imm) = i32::try_from(value) {
            return Immediate::Immediate32(imm);
        }

        Immediate::Immediate64(value)
    }

    /// Return equivalent [`Immediate`] of appropriate size.
    pub fn resize(self, size: usize) -> Immediate {
        match (self, size) {
            (Immediate::Immediate8(_), 1) => self,
            (Immediate::Immediate8(immediate), 2) => {
                Immediate::Immediate16(i16::try_from(immediate).unwrap())
            }
            (Immediate::Immediate8(immediate), 4) => {
                Immediate::Immediate32(i32::try_from(immediate).unwrap())
            }
            (Immediate::Immediate8(immediate), 8) => {
                Immediate::Immediate64(i64::try_from(immediate).unwrap())
            }

            (Immediate::Immediate16(immediate), 1) => {
                Immediate::Immediate8(i8::try_from(immediate).unwrap())
            }
            (Immediate::Immediate16(_), 2) => self,
            (Immediate::Immediate16(immediate), 4) => {
                Immediate::Immediate32(i32::try_from(immediate).unwrap())
            }
            (Immediate::Immediate16(immediate), 8) => {
                Immediate::Immediate64(i64::try_from(immediate).unwrap())
            }

            (Immediate::Immediate32(immediate), 1) => {
                Immediate::Immediate8(i8::try_from(immediate).unwrap())
            }
            (Immediate::Immediate32(immediate), 2) => {
                Immediate::Immediate16(i16::try_from(immediate).unwrap())
            }
            (Immediate::Immediate32(_), 4) => self,
            (Immediate::Immediate32(immediate), 8) => {
                Immediate::Immediate64(i64::try_from(immediate).unwrap())
            }

            (Immediate::Immediate64(immediate), 1) => {
                Immediate::Immediate8(i8::try_from(immediate).unwrap())
            }
            (Immediate::Immediate64(immediate), 2) => {
                Immediate::Immediate16(i16::try_from(immediate).unwrap())
            }
            (Immediate::Immediate64(immediate), 4) => {
                Immediate::Immediate32(i32::try_from(immediate).unwrap())
            }
            (Immediate::Immediate64(_), 8) => self,
            _ => panic!("Unable to resize {} to {} byte(s)", self, size),
        }
    }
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

impl TryInto<i8> for Immediate {
    type Error = TryFromIntError;

    fn try_into(self) -> Result<i8, Self::Error> {
        match self {
            Immediate::Immediate8(imm) => Ok(imm),
            Immediate::Immediate16(imm) => i8::try_from(imm),
            Immediate::Immediate32(imm) => i8::try_from(imm),
            Immediate::Immediate64(imm) => i8::try_from(imm),
        }
    }
}

impl TryInto<i16> for Immediate {
    type Error = TryFromIntError;

    fn try_into(self) -> Result<i16, Self::Error> {
        match self {
            Immediate::Immediate8(imm) => Ok(imm as i16),
            Immediate::Immediate16(imm) => Ok(imm),
            Immediate::Immediate32(imm) => i16::try_from(imm),
            Immediate::Immediate64(imm) => i16::try_from(imm),
        }
    }
}

impl TryInto<i32> for Immediate {
    type Error = TryFromIntError;

    fn try_into(self) -> Result<i32, Self::Error> {
        match self {
            Immediate::Immediate8(imm) => Ok(imm as i32),
            Immediate::Immediate16(imm) => Ok(imm as i32),
            Immediate::Immediate32(imm) => Ok(imm),
            Immediate::Immediate64(imm) => i32::try_from(imm),
        }
    }
}

impl TryInto<i64> for Immediate {
    type Error = TryFromIntError;

    fn try_into(self) -> Result<i64, Self::Error> {
        match self {
            Immediate::Immediate8(imm) => Ok(imm as i64),
            Immediate::Immediate16(imm) => Ok(imm as i64),
            Immediate::Immediate32(imm) => Ok(imm as i64),
            Immediate::Immediate64(imm) => Ok(imm),
        }
    }
}

/// Scaling factor for memory operands
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

impl TryFrom<i8> for Scale {
    type Error = ();

    fn try_from(value: i8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Scale1),
            2 => Ok(Self::Scale2),
            4 => Ok(Self::Scale4),
            8 => Ok(Self::Scale8),
            _ => Err(()),
        }
    }
}

impl TryFrom<i16> for Scale {
    type Error = ();

    fn try_from(value: i16) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Scale1),
            2 => Ok(Self::Scale2),
            4 => Ok(Self::Scale4),
            8 => Ok(Self::Scale8),
            _ => Err(()),
        }
    }
}

impl TryFrom<i32> for Scale {
    type Error = ();

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Scale1),
            2 => Ok(Self::Scale2),
            4 => Ok(Self::Scale4),
            8 => Ok(Self::Scale8),
            _ => Err(()),
        }
    }
}

impl TryFrom<i64> for Scale {
    type Error = ();

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Scale1),
            2 => Ok(Self::Scale2),
            4 => Ok(Self::Scale4),
            8 => Ok(Self::Scale8),
            _ => Err(()),
        }
    }
}

/// Memory operand
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Memory {
    pub(crate) size: usize,
    pub(crate) base: Option<Register>,
    pub(crate) symbol: Option<Symbol>,
    pub(crate) index: Option<Register>,
    pub(crate) scale: Option<Scale>,
    pub(crate) displacement: Option<Immediate>,
}

impl Operand for Memory {
    fn size(&self) -> usize {
        self.size
    }
}

impl Memory {
    /// Convert `displacement` to [`Immediate8`](Immediate) or [`Immediate32`](Immediate).
    fn fixup_displacement(displacement: Immediate) -> Immediate {
        match displacement {
            Immediate::Immediate8(imm) => Immediate::Immediate8(imm),
            Immediate::Immediate16(imm) => match i8::try_from(imm) {
                Ok(imm) => Immediate::Immediate8(imm),
                Err(_) => Immediate::Immediate32(imm as i32),
            },
            Immediate::Immediate32(imm) => match i8::try_from(imm) {
                Ok(imm) => Immediate::Immediate8(imm),
                Err(_) => Immediate::Immediate32(imm),
            },
            Immediate::Immediate64(imm) => match i8::try_from(imm) {
                Ok(imm) => Immediate::Immediate8(imm),
                Err(_) => Immediate::Immediate32(i32::try_from(imm).unwrap()),
            },
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, (foo)`.
    pub fn symbol(size: usize, symbol: Symbol) -> Memory {
        Self {
            size,
            base: None,
            symbol: Some(symbol),
            index: None,
            scale: None,
            displacement: None,
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, ($42)`.
    pub fn displacement(size: usize, displacement: Immediate) -> Memory {
        Self {
            size,
            base: None,
            symbol: None,
            index: None,
            scale: None,
            displacement: Some(Self::fixup_displacement(displacement)),
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, (%ebx)`.
    pub fn base(size: usize, base: Register) -> Memory {
        Self {
            size,
            base: Some(base),
            symbol: None,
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
            symbol: None,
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
            symbol: None,
            index: None,
            scale: Some(Scale::Scale1),
            displacement: Some(Self::fixup_displacement(displacement)),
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
            symbol: None,
            index: Some(index),
            scale: Some(Scale::Scale1),
            displacement: Some(Self::fixup_displacement(displacement)),
        }
    }

    /// Get [`Memory`] operand for e.g. `mov %eax, (%ebx, %ecx, 8)`.
    pub fn base_index_scale(size: usize, base: Register, index: Register, scale: Scale) -> Memory {
        Self {
            size,
            base: Some(base),
            symbol: None,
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
            symbol: None,
            index: Some(index),
            scale: Some(scale),
            displacement: Some(Self::fixup_displacement(displacement)),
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
            symbol: None,
            index: Some(index),
            scale: Some(scale),
            displacement: Some(Self::fixup_displacement(displacement)),
        }
    }
}

impl Display for Memory {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(symbol) = &self.symbol {
            return write!(f, "{}(%rip)", symbol.identifier);
        }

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Label(usize);

impl Label {
    /// Create a new label from unique identifier (in scope of current function).
    pub const fn new(identifier: usize) -> Self {
        Self(identifier)
    }
}

impl Into<usize> for Label {
    fn into(self) -> usize {
        self.0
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

impl AssemblyInstruction for Label {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        None
    }

    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        panic!();
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        let _ = debug_loc;
        panic!();
    }
}
/// Globally unique Symbol index.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct SymbolID(u64);

impl SymbolID {
    /// Minimal [`SymbolID`] possible.
    pub const MIN: Self = Self(u64::MIN);

    /// Maximal [`SymbolID`] possible.
    pub const MAX: Self = Self(u64::MAX);

    /// Create a new, unique [`SymbolID`].
    pub fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        Self(COUNTER.fetch_add(1, AtomicOrdering::Relaxed))
    }

    /// Get raw numberic value from [`SymbolID`].
    pub fn raw(&self) -> u64 {
        self.0
    }

    /// Create a new [`SymbolID`].
    ///
    /// # Unsafe
    ///  Each assigned [`SymbolID`] must be unique. [`new_from_raw`](Self::new_from_raw) allows
    ///  interchangability with `C` or `Assembly` code by 'ex-/importing' the underlying value.
    ///  Callers must ensure, that only valid [`SymbolID`] which were generated by
    ///  [`new`](Self::new) are used.
    pub unsafe fn new_from_raw(id: u64) -> Self {
        Self(id)
    }
}

impl Display for SymbolID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Type of a [`Symbol`].
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum SymbolType {
    /// Type for global variables.
    GlobalVariable,
    /// Type for functions.
    Function,
}

impl Display for SymbolType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SymbolType::GlobalVariable => write!(f, "Global Variable"),
            SymbolType::Function => write!(f, "Function"),
        }
    }
}

/// Symbolic operand
#[derive(Debug, Clone)]
pub struct Symbol {
    id: SymbolID,
    ty: SymbolType,
    identifier: String,
    alignment: usize,
    size: usize,
    initializer: Box<Operands>,
    constant: bool,
    global: bool,
    external: bool,
}

impl Symbol {
    /// Create a new fixed-sized symbol (suitable for global variables).
    pub fn new_global_var(
        identifier: String,
        size: usize,
        alignment: usize,
        initializer: Operands,
        constant: bool,
        global: bool,
        external: bool,
    ) -> Symbol {
        Self {
            id: SymbolID::new(),
            ty: SymbolType::GlobalVariable,
            identifier,
            alignment,
            size,
            initializer: Box::new(initializer),
            constant,
            global,
            external,
        }
    }

    /// Create a new function symbol.
    pub fn new_function(
        identifier: String,
        alignment: usize,
        global: bool,
        external: bool,
    ) -> Symbol {
        Self {
            id: SymbolID::new(),
            ty: SymbolType::Function,
            identifier,
            alignment,
            size: 8,
            initializer: Box::new(Operands::Null(0)),
            constant: true,
            global,
            external,
        }
    }

    /// Get [`SymbolID`] of [`Symbol`].
    pub fn id(&self) -> SymbolID {
        self.id
    }

    /// Get alignment of [`Symbol`]
    pub fn alignment(&self) -> usize {
        self.alignment
    }

    /// Get size of [`Symbol`]
    pub fn size(&self) -> usize {
        self.size
    }

    /// Get idententifier of [`Symbol`]
    pub fn identifier(&self) -> &str {
        self.identifier.as_ref()
    }

    /// Get initializer values of [`Symbol`]
    pub fn initializer(&self) -> &Operands {
        self.initializer.as_ref()
    }

    /// Get (mutable) initializer values of [`Symbol`]
    pub fn initializer_mut(&mut self) -> &mut Operands {
        self.initializer.as_mut()
    }

    /// Check if [`Symbol`] is constant.
    pub fn constant(&self) -> bool {
        self.constant
    }

    /// Check if [`Symbol`] is externally defined.
    pub fn external(&self) -> bool {
        self.external
    }

    /// Check if [`Symbol`] is globally defined.
    pub fn global(&self) -> bool {
        self.global
    }

    /// Check if [`Symbol`] belongs to [`Function`](crate::assembly::function::Function).
    pub fn is_function(&self) -> bool {
        self.ty == SymbolType::Function
    }

    /// Check if [`Symbol`] belongs to a global variable.
    pub fn is_global_var(&self) -> bool {
        self.ty == SymbolType::GlobalVariable
    }
}

impl Display for Symbol {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.identifier)
    }
}

impl Borrow<str> for Symbol {
    fn borrow(&self) -> &str {
        self.identifier.as_str()
    }
}

impl Eq for Symbol {}

impl PartialEq for Symbol {
    fn eq(&self, other: &Self) -> bool {
        self.identifier == other.identifier
    }
}

impl Ord for Symbol {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.identifier.cmp(&other.identifier)
    }
}

impl PartialOrd for Symbol {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.identifier.partial_cmp(&other.identifier)
    }
}

impl Operand for Symbol {
    fn size(&self) -> usize {
        self.size
    }
}

/// Scaling factor for memory operands
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operands {
    /// General-purpose register.
    Register(Register),
    /// Immediate value.
    Immediate(Immediate),
    /// Memory operand
    Memory(Memory),
    /// Label Pseudo-Operand
    Label(Label),
    /// Symbol operand
    Symbol(Symbol),
    /// Blob Pseudo-Operand.
    Blob(Vec<Operands>),
    /// Null Pseudo-Operand.
    Null(usize),
    /// String Pseudo-Operand.
    String(String),
}

impl Operands {
    /// Get instruction suffix for binary operations (if needed)
    pub fn binary_instruction_suffix(src: &Operands, dst: &Operands) -> &'static str {
        if let Operands::Memory(_) = dst {
            if let Operands::Immediate(_) = src {
                match src.size() {
                    1 => return "b",
                    2 => return "w",
                    4 => return "l",
                    8 => return "q",
                    x => panic!("Unexpected Immediate Size: {x:#x}"),
                }
            }
        }

        // Otherwise, no suffix is needed
        ""
    }

    /// Get instruction suffix for unary operations (if needed)
    pub fn unary_instruction_suffix(operand: &Operands) -> &'static str {
        if matches!(operand, Operands::Memory(_) | Operands::Immediate(_)) {
            match operand.size() {
                1 => return "b",
                2 => return "w",
                4 => return "l",
                8 => return "q",
                x => panic!("Unexpected Operand Size: {x:#x}"),
            }
        }

        // Otherwise, no suffix is needed
        ""
    }
}

impl Display for Operands {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Operands::Register(register) => write!(f, "{}", register),
            Operands::Immediate(immediate) => write!(f, "{}", immediate),
            Operands::Memory(memory) => write!(f, "{}", memory),
            Operands::Label(label) => write!(f, "{}", label),
            Operands::Symbol(symbol) => write!(f, "{}", symbol),
            Operands::Blob(operands) => {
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
            Operands::Null(size) => {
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
            Operands::String(string) => {
                write!(f, "\"{}\"", string)
            }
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
            Operands::Symbol(operand) => operand.size(),
            Operands::Blob(operands) => operands.iter().map(|operand| operand.size()).sum(),
            Operands::Null(size) => *size,
            Operands::String(string) => string.bytes().len(),
        }
    }
}
