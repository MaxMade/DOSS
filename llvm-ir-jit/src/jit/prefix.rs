//! Instruction Prefix
//!
//! For details, see:
//! - Sektion `2.1.1 Instruction Prefixes` of `Intel® 64 and IA-32 Architectures Software
//! Developer’s Manual Volume 2`

use core::fmt::Display;

/// Optional Instruction Prefixes
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Prefix {
    /// `LOCK` Prefix.
    Lock = 0xf0,
    /// `REPNE`/`REPNZ` Prefix.
    RepNERepNZ = 0xf2,
    /// `REP` or `REPE`/`REPZ` Prefix.
    PepRepERepZ = 0xf3,
    /// Operand-size overwrite
    OperandSizeOverwrite = 0x66,
}

impl Display for Prefix {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Prefix::Lock => write!(f, "LOCK"),
            Prefix::RepNERepNZ => write!(f, "REPNE/REPNZ"),
            Prefix::PepRepERepZ => write!(f, "REP/REPE/REPZ"),
            Prefix::OperandSizeOverwrite => write!(f, ""),
        }
    }
}

impl From<crate::assembly::instruction::Prefix> for Prefix {
    fn from(value: crate::assembly::instruction::Prefix) -> Self {
        match value {
            crate::assembly::instruction::Prefix::Lock => Self::Lock,
            crate::assembly::instruction::Prefix::Rep => Self::PepRepERepZ,
        }
    }
}

impl From<Prefix> for u8 {
    fn from(value: Prefix) -> Self {
        value as u8
    }
}

/// `REX` Prefix
pub struct REX {
    /// 64-bit operand size if set, otherwise operand size determined by `CS.D`.
    pub w: bool,
    /// Extension of the `ModR/M.reg` field.
    pub r: bool,
    /// Extension of the `SIB.index` field.
    pub x: bool,
    /// Extension of the `ModR/M.r/m` field, `SIB.base` field, or `Opcode.reg` field.
    pub b: bool,
}

impl REX {
    /// Merge two [`REX`] prefixes.
    pub fn merge(a: Self, b: Self) -> Self {
        Self {
            w: a.w || b.w,
            r: a.r || b.r,
            x: a.x || b.x,
            b: a.b || b.b,
        }
    }
}

impl Display for REX {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "REX")?;
        if self.w {
            write!(f, ".W")?;
        }
        if self.r {
            write!(f, ".R")?;
        }
        if self.x {
            write!(f, ".X")?;
        }
        if self.b {
            write!(f, ".B")?;
        }

        Ok(())
    }
}

impl From<REX> for u8 {
    fn from(value: REX) -> Self {
        let mut ret = 0b01000000;
        if value.w {
            ret |= 1 << 3;
        }
        if value.r {
            ret |= 1 << 2;
        }
        if value.x {
            ret |= 1 << 1;
        }
        if value.b {
            ret |= 1 << 0;
        }

        ret
    }
}
