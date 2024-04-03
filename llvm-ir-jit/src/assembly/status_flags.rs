//! Status bits within the `FLAGS`/`EFLAGS`/`RFLAGS` registers

use core::fmt::Display;
use core::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Not};

use crate::assembly::condition::Condition;

/// Status bits within the `FLAGS`/`EFLAGS`/`RFLAGS` registers
#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusFlag {
    /// Carry Flag (`CF`).
    Carry = 0x0001,
    /// Parity Flag (`PF`).
    Parity = 0x0004,
    /// Auxiliary Flag (`AF`, used e.g. for BCD arithmetics).
    Auxiliary = 0x0010,
    /// Zero flag (`ZF`).
    Zero = 0x0040,
    /// Sign flag (`SF`).
    Sign = 0x0080,
    /// Overflow flag (`OF`).
    Overflow = 0x800,
}

impl BitOr<StatusFlag> for StatusFlag {
    type Output = StatusFlags;

    fn bitor(self, rhs: StatusFlag) -> Self::Output {
        StatusFlags(self as u16 | rhs as u16)
    }
}

impl BitOr<StatusFlags> for StatusFlag {
    type Output = StatusFlags;

    fn bitor(self, rhs: StatusFlags) -> Self::Output {
        StatusFlags(self as u16 | rhs.0)
    }
}

impl BitAnd<StatusFlag> for StatusFlag {
    type Output = StatusFlags;

    fn bitand(self, rhs: StatusFlag) -> Self::Output {
        StatusFlags(self as u16 & rhs as u16)
    }
}

impl BitAnd<StatusFlags> for StatusFlag {
    type Output = StatusFlags;

    fn bitand(self, rhs: StatusFlags) -> Self::Output {
        StatusFlags(self as u16 & rhs.0)
    }
}

impl Display for StatusFlag {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            StatusFlag::Carry => write!(f, "CF"),
            StatusFlag::Parity => write!(f, "PF"),
            StatusFlag::Auxiliary => write!(f, "AF"),
            StatusFlag::Zero => write!(f, "ZF"),
            StatusFlag::Sign => write!(f, "SF"),
            StatusFlag::Overflow => write!(f, "OF"),
        }
    }
}

/// Combination of status bits within the `FLAGS`/`EFLAGS`/`RFLAGS` registers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusFlags(u16);

impl Display for StatusFlags {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let flags = &[
            StatusFlag::Carry,
            StatusFlag::Parity,
            StatusFlag::Auxiliary,
            StatusFlag::Zero,
            StatusFlag::Sign,
            StatusFlag::Overflow,
        ];

        let mut not_empty = false;
        for flag in flags {
            // Skip irrelevant parts
            if *self & *flag == 0 {
                continue;
            }

            if not_empty {
                write!(f, ", ")?;
            }
            write!(f, "{}", flag)?;
            not_empty = true;
        }
        Ok(())
    }
}

impl StatusFlags {
    /// Create a new [`StatusFlags`] from [`StatusFlag`]s.
    pub fn new<Iter: Iterator<Item = StatusFlag>>(flags: Iter) -> Self {
        let mut ret = StatusFlags::empty();
        for flag in flags {
            ret |= flag;
        }
        ret
    }

    /// Create an empty `StatusFlags`.
    pub fn empty() -> Self {
        Self(0)
    }
}

impl From<StatusFlag> for StatusFlags {
    fn from(value: StatusFlag) -> Self {
        Self(value as u16)
    }
}

impl BitOr<StatusFlag> for StatusFlags {
    type Output = StatusFlags;

    fn bitor(self, rhs: StatusFlag) -> Self::Output {
        StatusFlags(self.0 | rhs as u16)
    }
}

impl BitOr<StatusFlags> for StatusFlags {
    type Output = StatusFlags;

    fn bitor(self, rhs: StatusFlags) -> Self::Output {
        StatusFlags(self.0 | rhs.0)
    }
}

impl BitAnd<StatusFlag> for StatusFlags {
    type Output = StatusFlags;

    fn bitand(self, rhs: StatusFlag) -> Self::Output {
        StatusFlags(self.0 & rhs as u16)
    }
}

impl BitAnd<StatusFlags> for StatusFlags {
    type Output = StatusFlags;

    fn bitand(self, rhs: StatusFlags) -> Self::Output {
        StatusFlags(self.0 & rhs.0)
    }
}

impl PartialEq<u16> for StatusFlags {
    fn eq(&self, other: &u16) -> bool {
        self.0 == *other
    }
}

impl BitAndAssign<StatusFlag> for StatusFlags {
    fn bitand_assign(&mut self, rhs: StatusFlag) {
        self.0 &= rhs as u16;
    }
}

impl BitAndAssign<StatusFlags> for StatusFlags {
    fn bitand_assign(&mut self, rhs: StatusFlags) {
        self.0 &= rhs.0;
    }
}

impl BitOrAssign<StatusFlag> for StatusFlags {
    fn bitor_assign(&mut self, rhs: StatusFlag) {
        self.0 |= rhs as u16;
    }
}

impl BitOrAssign<StatusFlags> for StatusFlags {
    fn bitor_assign(&mut self, rhs: StatusFlags) {
        self.0 |= rhs.0;
    }
}

impl Not for StatusFlags {
    type Output = StatusFlags;

    fn not(self) -> Self::Output {
        let mut value = self.0;
        value ^= StatusFlag::Carry as u16;
        value ^= StatusFlag::Parity as u16;
        value ^= StatusFlag::Auxiliary as u16;
        value ^= StatusFlag::Zero as u16;
        value ^= StatusFlag::Sign as u16;
        value ^= StatusFlag::Overflow as u16;
        Self(value)
    }
}

impl From<Condition> for StatusFlags {
    fn from(value: Condition) -> Self {
        match value {
            Condition::E => StatusFlags::from(StatusFlag::Zero),
            Condition::NE => StatusFlags::from(StatusFlag::Zero),
            Condition::G => StatusFlag::Zero | StatusFlag::Sign | StatusFlag::Overflow,
            Condition::GE => StatusFlag::Zero | StatusFlag::Sign | StatusFlag::Overflow,
            Condition::L => StatusFlag::Sign | StatusFlag::Overflow,
            Condition::LE => StatusFlag::Zero | StatusFlag::Sign | StatusFlag::Overflow,
            Condition::NG => StatusFlag::Sign | StatusFlag::Overflow,
            Condition::NGE => StatusFlag::Sign | StatusFlag::Overflow,
            Condition::NL => StatusFlag::Sign | StatusFlag::Overflow,
            Condition::NLE => StatusFlag::Zero | StatusFlag::Sign | StatusFlag::Overflow,
            Condition::C => StatusFlags::from(StatusFlag::Carry),
            Condition::NC => StatusFlags::from(StatusFlag::Carry),
            Condition::ECXZ => todo!(),
            Condition::RCXZ => todo!(),
            Condition::NO => StatusFlags::from(StatusFlag::Overflow),
            Condition::NP => StatusFlags::from(StatusFlag::Parity),
            Condition::NS => StatusFlags::from(StatusFlag::Sign),
            Condition::NZ => StatusFlags::from(StatusFlag::Zero),
            Condition::O => StatusFlags::from(StatusFlag::Overflow),
            Condition::PE => StatusFlags::from(StatusFlag::Parity),
            Condition::PO => StatusFlags::from(StatusFlag::Parity),
            Condition::S => StatusFlags::from(StatusFlag::Sign),
            Condition::Z => StatusFlags::from(StatusFlag::Zero),
            Condition::A => StatusFlag::Carry | StatusFlag::Zero,
            Condition::AE => StatusFlags::from(StatusFlag::Carry),
            Condition::B => StatusFlag::Carry | StatusFlag::Zero,
            Condition::BE => StatusFlags::from(StatusFlag::Carry),
        }
    }
}
