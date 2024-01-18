//! x86_64 `JMP`/`JMPcc` instruction

use core::fmt::Display;

use crate::assembly::operand::Operands;

/// (Optional) Condition Flag for [`Jmp`].
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum Condition {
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
        }
    }
}

/// `JMP`/`JMPcc` instruction
#[derive(Debug, Clone)]
pub struct Jmp {
    operand: Operands,
    condition: Option<Condition>,
}

impl Jmp {
    /// Create a new `JMP` instruction.
    pub const fn new(operand: Operands, condition: Option<Condition>) -> Self {
        Self { operand, condition }
    }
}

impl Display for Jmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(condition) = self.condition {
            write!(f, "jmp{} {}", condition, self.operand)
        } else {
            write!(f, "jmp {}", self.operand)
        }
    }
}
