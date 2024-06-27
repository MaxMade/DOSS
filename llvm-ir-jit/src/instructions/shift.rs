//! `Arithmtic/Logical SHIFT Left/Right` instruction

use core::fmt::Display;

use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `SHIFT` instructions
#[derive(Debug, Clone)]
pub struct Shift {
    idx: InstructionIndex,

    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,
    // Mode of shift
    mode: Mode,
    // Direction of shift
    direction: Direction,
}

/// Shift mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Arithmtic shift.
    Arithmtic,
    /// Logical shift.
    Logical,
}

impl Display for Mode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Mode::Arithmtic => write!(f, "Arithmtic"),
            Mode::Logical => write!(f, "Logical"),
        }
    }
}

/// Shift direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Left shift.
    Left,
    /// Right shift.
    Right,
}

impl Display for Direction {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Direction::Left => write!(f, "Left"),
            Direction::Right => write!(f, "Right"),
        }
    }
}

impl Display for Shift {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.mode {
            Mode::Arithmtic => write!(f, "a")?,
            Mode::Logical => write!(f, "l")?,
        }
        write!(f, "shift")?;
        match self.direction {
            Direction::Left => write!(f, "l")?,
            Direction::Right => write!(f, "r")?,
        }
        write!(f, " {}, {}", self.src, self.dst)
    }
}

impl Shift {
    /// Create a new lowered `Shift` instruction.
    pub const fn new(mode: Mode, direction: Direction, src: Operand, dst: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            mode,
            direction,
        }
    }

    /// Set destination operand
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Set source operand
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }

    /// Set mode.
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    /// Get mode.
    pub fn get_mode(&self) -> Mode {
        self.mode
    }

    /// Set direction.
    pub fn set_direction(&mut self, direction: Direction) {
        self.direction = direction;
    }

    /// Get direction.
    pub fn get_direction(&self) -> Direction {
        self.direction
    }
}

impl LoweredInstruction for Shift {
    fn is_terminator(&self) -> bool {
        false
    }

    fn get_idx(&self) -> InstructionIndex {
        self.idx
    }

    fn set_idx(&mut self, idx: InstructionIndex) {
        self.idx = idx;
    }

    fn get_dst(&self) -> Option<Operand> {
        Some(self.dst.clone())
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        Some(self.src.clone())
    }
}
