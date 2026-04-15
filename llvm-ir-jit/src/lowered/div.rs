//! `UDIV`, `SDIV` instructions

use core::fmt::Display;

use crate::debug::location::Location;
use crate::lowered::instruction::InstructionIndex;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::Operand;

/// `UDIV` instructions
#[derive(Debug, Clone)]
pub struct UDiv {
    idx: InstructionIndex,

    /// Dividend operand.
    dividend: Operand,
    // Divisor operand.
    divisor: Operand,

    /// Quotient operand.
    quotient: Option<Operand>,
    /// Remainder operand.
    remainder: Option<Operand>,

    debug_loc: Option<Location>,
}

impl Display for UDiv {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }

        match (&self.quotient, &self.remainder) {
            (Some(quotient), None) => {
                write!(
                    f,
                    "udiv {}, {}, {} (ignore remainder)",
                    self.dividend, self.divisor, quotient
                )
            }
            (None, Some(remainder)) => {
                write!(
                    f,
                    "udiv {}, {}, {} (ignore quotient)",
                    self.dividend, self.divisor, remainder
                )
            }
            (None, None) => panic!(),
            (Some(_), Some(_)) => panic!(),
        }
    }
}

impl UDiv {
    /// Create a new lowered `UDiv` for division instruction.
    pub const fn division(dividend: Operand, divisor: Operand, quotient: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            dividend,
            divisor,
            quotient: Some(quotient),
            remainder: None,
            debug_loc: None,
        }
    }

    /// Create a new lowered `UDiv` for calculating remainder instruction.
    pub const fn remainder(dividend: Operand, divisor: Operand, remainder: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            dividend,
            divisor,
            quotient: None,
            remainder: Some(remainder),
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
    pub fn get_quotient(&self) -> Option<&Operand> {
        self.quotient.as_ref()
    }

    /// Set quotient [`Operand`].
    pub fn set_quotient(&mut self, operand: Operand) {
        self.quotient = Some(operand);
    }

    /// Get remainder [`Operand`].
    pub fn get_remainder(&self) -> Option<&Operand> {
        self.remainder.as_ref()
    }

    /// Set remainder [`Operand`].
    pub fn set_remainder(&mut self, operand: Operand) {
        self.remainder = Some(operand);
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
        if let Some(quotient) = &self.quotient {
            f(quotient);
        }
        if let Some(remainder) = &self.remainder {
            f(remainder);
        }
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dividend);
        f(&mut self.divisor);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        if let Some(quotient) = &mut self.quotient {
            f(quotient);
        }
        if let Some(remainder) = &mut self.remainder {
            f(remainder);
        }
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
    quotient: Option<Operand>,
    /// Remainder operand.
    remainder: Option<Operand>,

    debug_loc: Option<Location>,
}

impl Display for SDiv {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }

        match (&self.quotient, &self.remainder) {
            (Some(quotient), None) => {
                write!(
                    f,
                    "sdiv {}, {}, {} (ignore remainder)",
                    self.dividend, self.divisor, quotient
                )
            }
            (None, Some(remainder)) => {
                write!(
                    f,
                    "sdiv {}, {}, {} (ignore quotient)",
                    self.dividend, self.divisor, remainder
                )
            }
            (None, None) => panic!(),
            (Some(_), Some(_)) => panic!(),
        }
    }
}

impl SDiv {
    /// Create a new lowered `SDiv` for division instruction.
    pub const fn division(dividend: Operand, divisor: Operand, quotient: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            dividend,
            divisor,
            quotient: Some(quotient),
            remainder: None,
            debug_loc: None,
        }
    }

    /// Create a new lowered `SDiv` for calculating remainder instruction.
    pub const fn remainder(dividend: Operand, divisor: Operand, remainder: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            dividend,
            divisor,
            quotient: None,
            remainder: Some(remainder),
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
    pub fn get_quotient(&self) -> Option<&Operand> {
        self.quotient.as_ref()
    }

    /// Set quotient [`Operand`].
    pub fn set_quotient(&mut self, operand: Operand) {
        self.quotient = Some(operand);
    }

    /// Get remainder [`Operand`].
    pub fn get_remainder(&self) -> Option<&Operand> {
        self.remainder.as_ref()
    }

    /// Set remainder [`Operand`].
    pub fn set_remainder(&mut self, operand: Operand) {
        self.remainder = Some(operand);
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
        if let Some(quotient) = &self.quotient {
            f(quotient);
        }
        if let Some(remainder) = &self.remainder {
            f(remainder);
        }
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dividend);
        f(&mut self.divisor);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        if let Some(quotient) = &mut self.quotient {
            f(quotient);
        }
        if let Some(remainder) = &mut self.remainder {
            f(remainder);
        }
    }
}
