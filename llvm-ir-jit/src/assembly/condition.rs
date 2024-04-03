//! Condition Flag for e.g.
//! [`Jmp`](crate::assembly::jmp::Jmp)/[`CMov`](crate::assembly::cmov::CMov)/...

use core::fmt::Display;

/// (Optional) Condition Flag for [`Jmp`](crate::assembly::jmp::Jmp)/[`CMov`](crate::assembly::cmov::CMov)/...
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum Condition {
    /// Jump short if above (`FLAGS.CF == 0` and `FLAGS.ZF == 0`).
    A,
    /// Jump short if above or equal (`FLAGS.CF == 0`).
    AE,
    /// Jump short if below (`FLAGS.CF == 1`).
    B,
    /// Jump short if below or equal (`FLAGS.CF == 1` or `FLAGS.ZF == 1`).
    BE,
    /// Jump if equal (`FLAGS.ZF == 1`).
    E,
    /// Jump if not equal (`FLAGS.ZF == 0`).
    NE,
    /// Jump if greater (`FLAGS.ZF=0 and SF == OF`).
    G,
    /// Jump if greater or equal (`FLAGS.SF == OF`).
    GE,
    /// Jump if not greater (`FLAGS.ZF=1 or SF != OF`).
    NG,
    /// Jump if not greater or equal (`FLAGS.SF != OF`).
    NGE,
    /// Jump if less (`FLAGS.SF != OF`).
    L,
    /// Jump if less or equal (`FLAGS.ZF=1 or SF != OF`).
    LE,
    /// Jump if not less (`FLAGS.SF == OF`).
    NL,
    /// Jump if not less or equal (`FLAGS.ZF=0 and SF == OF`).
    NLE,
    /// Jump if carry (`FLAGS.CF == 1`).
    C,
    /// Jump if not carry (`FLAGS.CF == 0`).
    NC,
    /// Jump if ECX register is 0.
    ECXZ,
    /// Jump if RCX register is 0.
    RCXZ,
    /// Jump if not overflow (`FLAGS.OF == 0`).
    NO,
    /// Jump if not parity (`FLAGS.PF == 0`).
    NP,
    /// Jump if not sign (`FLAGS.SF == 0`).
    NS,
    /// Jump if not zero (`FLAGS.ZF == 0`).
    NZ,
    /// Jump if overflow (`FLAGS.OF == 1`).
    O,
    /// Jump if parity even (`FLAGS.PF == 1`).
    PE,
    /// Jump if parity odd (`FLAGS.PF == 0`).
    PO,
    /// Jump if sign (`FLAGS.SF == 1`).
    S,
    /// Jump if zero (`FLAGS.ZF == 1`).
    Z,
}

impl Condition {
    /// Negate the [`Condition`].
    pub fn negate(self) -> Self {
        match self {
            Condition::E => Condition::NE,
            Condition::NE => Condition::E,
            Condition::G => Condition::NG,
            Condition::GE => Condition::NGE,
            Condition::NG => Condition::G,
            Condition::NGE => Condition::GE,
            Condition::L => Condition::NL,
            Condition::LE => Condition::NLE,
            Condition::NL => Condition::L,
            Condition::NLE => Condition::LE,
            Condition::C => Condition::NC,
            Condition::NC => Condition::C,
            Condition::ECXZ => todo!(),
            Condition::RCXZ => todo!(),
            Condition::NO => Condition::O,
            Condition::NP => Condition::PE,
            Condition::NS => Condition::S,
            Condition::NZ => Condition::Z,
            Condition::O => Condition::NO,
            Condition::PE => Condition::PO,
            Condition::PO => Condition::PE,
            Condition::S => Condition::NS,
            Condition::Z => Condition::NZ,
            Condition::A => Condition::BE,
            Condition::AE => Condition::B,
            Condition::B => Condition::AE,
            Condition::BE => Condition::A,
        }
    }
}

impl Display for Condition {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Condition::E => write!(f, "e"),
            Condition::NE => write!(f, "ne"),
            Condition::G => write!(f, "g"),
            Condition::GE => write!(f, "ge"),
            Condition::NL => write!(f, "nl"),
            Condition::NLE => write!(f, "nle"),
            Condition::C => write!(f, "c"),
            Condition::NC => write!(f, "nc"),
            Condition::ECXZ => write!(f, "ecxz"),
            Condition::RCXZ => write!(f, "rcxz"),
            Condition::NG => write!(f, "ng"),
            Condition::NGE => write!(f, "nge"),
            Condition::NO => write!(f, "no"),
            Condition::NP => write!(f, "np"),
            Condition::NS => write!(f, "ns"),
            Condition::NZ => write!(f, "nz"),
            Condition::O => write!(f, "o"),
            Condition::PE => write!(f, "pe"),
            Condition::PO => write!(f, "po"),
            Condition::S => write!(f, "s"),
            Condition::Z => write!(f, "z"),
            Condition::L => write!(f, "l"),
            Condition::LE => write!(f, "le"),
            Condition::A => write!(f, "a"),
            Condition::AE => write!(f, "ae"),
            Condition::B => write!(f, "b"),
            Condition::BE => write!(f, "be"),
        }
    }
}
