//! `UDIV`, `SDIV` instructions

use core::fmt::Display;

use crate::debug::location::Location;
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

    debug_loc: Option<Location>,
}

impl Display for UDiv {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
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
            debug_loc: None,
        }
    }

    /// Get dividend [`Operand`].
    pub fn get_dividend(&self) -> &Operand {
        &self.dividend
    }

    /// Set dividend [`Operand`].
    pub fn set_dividend(&mut self, operand: Operand) {
        self.dividend = operand;
    }

    /// Get divisor [`Operand`].
    pub fn get_divisor(&self) -> &Operand {
        &self.divisor
    }

    /// Set divisor [`Operand`].
    pub fn set_divisor(&mut self, operand: Operand) {
        self.divisor = operand;
    }

    /// Get quotient [`Operand`].
    pub fn get_quotient(&self) -> &Operand {
        &self.quotient
    }

    /// Set quotient [`Operand`].
    pub fn set_quotient(&mut self, operand: Operand) {
        self.quotient = operand;
    }

    /// Get remainder [`Operand`].
    pub fn get_remainder(&self) -> &Operand {
        &self.remainder
    }

    /// Set remainder [`Operand`].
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

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dividend);
        f(&self.divisor);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.quotient);
        f(&self.remainder);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dividend);
        f(&mut self.divisor);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.quotient);
        f(&mut self.remainder);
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

    debug_loc: Option<Location>,
}

impl Display for SDiv {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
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
            debug_loc: None,
        }
    }

    /// Get dividend [`Operand`].
    pub fn get_dividend(&self) -> &Operand {
        &self.dividend
    }

    /// Set dividend [`Operand`].
    pub fn set_dividend(&mut self, operand: Operand) {
        self.dividend = operand;
    }

    /// Get divisor [`Operand`].
    pub fn get_divisor(&self) -> &Operand {
        &self.divisor
    }

    /// Set divisor [`Operand`].
    pub fn set_divisor(&mut self, operand: Operand) {
        self.divisor = operand;
    }

    /// Get quotient [`Operand`].
    pub fn get_quotient(&self) -> &Operand {
        &self.quotient
    }

    /// Set quotient [`Operand`].
    pub fn set_quotient(&mut self, operand: Operand) {
        self.quotient = operand;
    }

    /// Get remainder [`Operand`].
    pub fn get_remainder(&self) -> &Operand {
        &self.remainder
    }

    /// Set remainder [`Operand`].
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

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    fn for_each_input_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dividend);
        f(&self.divisor);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.quotient);
        f(&self.remainder);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dividend);
        f(&mut self.divisor);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.quotient);
        f(&mut self.remainder);
    }
}
