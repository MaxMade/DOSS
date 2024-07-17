//! `UDIV`, `SDIV` instructions

use core::fmt::Display;

use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;

/// `UDIV` instructions
#[derive(Debug, Clone)]
pub struct UDiv {
    idx: InstructionIndex,

    /// Dividend operand.
    dividend: Operand,

    // Divisor operand.
    divisor: Operand,

    /// Quotient operand.
    quotient: Operand,
    /// Remainder operand.
    remainder: Operand,
}

impl Display for UDiv {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "udiv {}, {}, {}:{}",
            self.dividend, self.divisor, self.quotient, self.remainder
        )
    }
}

impl UDiv {
    /// Create a new lowered `UDiv` instruction.
    pub const fn new(
        dividend: Operand,
        divisor: Operand,
        quotient: Operand,
        remainder: Operand,
    ) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            dividend,
            divisor,
            quotient,
            remainder,
        }
    }

    /// Get dividend
    pub fn get_dividend(&self) -> &Operand {
        &self.dividend
    }

    /// Set dividend
    pub fn set_dividend(&mut self, operand: Operand) {
        self.dividend = operand;
    }

    /// Get divisor
    pub fn get_divisor(&self) -> &Operand {
        &self.divisor
    }

    /// Set divisor
    pub fn set_divisor(&mut self, operand: Operand) {
        self.divisor = operand;
    }

    /// Get quotient
    pub fn get_quotient(&self) -> &Operand {
        &self.quotient
    }

    /// Set quotient
    pub fn set_quotient(&mut self, operand: Operand) {
        self.quotient = operand;
    }

    /// Get remainder
    pub fn get_remainder(&self) -> &Operand {
        &self.remainder
    }

    /// Set remainder
    pub fn set_remainder(&mut self, operand: Operand) {
        self.remainder = operand;
    }
}

impl LoweredInstruction for UDiv {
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
        None
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        None
    }
}

/// `SDIV` instructions
#[derive(Debug, Clone)]
pub struct SDiv {
    idx: InstructionIndex,

    /// Dividend operand.
    dividend: Operand,

    // Divisor operand.
    divisor: Operand,

    /// Quotient operand.
    quotient: Operand,
    /// Remainder operand.
    remainder: Operand,
}

impl Display for SDiv {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "udiv {}, {}, {}:{}",
            self.dividend, self.divisor, self.quotient, self.remainder
        )
    }
}

impl SDiv {
    /// Create a new lowered `SDiv` instruction.
    pub const fn new(
        dividend: Operand,
        divisor: Operand,
        quotient: Operand,
        remainder: Operand,
    ) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            dividend,
            divisor,
            quotient,
            remainder,
        }
    }
    /// Get  dividend
    pub fn get_dividend(&self) -> &Operand {
        &self.dividend
    }

    /// Set  dividend
    pub fn set_dividend(&mut self, operand: Operand) {
        self.dividend = operand;
    }

    /// Get divisor
    pub fn get_divisor(&self) -> &Operand {
        &self.divisor
    }

    /// Set divisor
    pub fn set_divisor(&mut self, operand: Operand) {
        self.divisor = operand;
    }

    /// Get quotient
    pub fn get_quotient(&self) -> &Operand {
        &self.quotient
    }

    /// Set quotient
    pub fn set_quotient(&mut self, operand: Operand) {
        self.quotient = operand;
    }

    /// Get remainder
    pub fn get_remainder(&self) -> &Operand {
        &self.remainder
    }

    /// Set remainder
    pub fn set_remainder(&mut self, operand: Operand) {
        self.remainder = operand;
    }
}

impl LoweredInstruction for SDiv {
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
        None
    }

    fn get_left_src(&self) -> Option<Operand> {
        None
    }

    fn get_right_src(&self) -> Option<Operand> {
        None
    }

    fn get_src(&self) -> Option<Operand> {
        None
    }
}
