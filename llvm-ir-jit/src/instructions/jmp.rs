//! `JMPcc` instructions

use core::fmt::Display;

use crate::debug::location::Location;
use crate::instructions::instruction::InstructionIndex;
use crate::instructions::instruction::LoweredInstruction;
use crate::instructions::operand::Operand;
use crate::instructions::predicate::Predicate;

/// `JMPcc` instructions
#[derive(Debug, Clone)]
pub struct Jmp {
    idx: InstructionIndex,

    /// Jump target
    target: Operand,
    /// Optional condition.
    condition: Option<Operand>,
    /// Jump Predicate
    predicate: Option<Predicate>,

    debug_loc: Option<Location>,
}

impl Display for Jmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        if let Some(condition) = &self.condition {
            assert!(self.predicate.is_some());
            write!(
                f,
                "j{} {} (using {})",
                self.predicate.unwrap(),
                self.target,
                condition
            )
        } else {
            assert!(self.predicate.is_none());
            write!(f, "jmp {}", self.target)
        }
    }
}

impl Jmp {
    /// Create a new lowered, unconditional `Jmp` instruction.
    pub const fn new_unconditional(target: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            target,
            condition: None,
            predicate: None,
            debug_loc: None,
        }
    }

    /// Create a new lowered, unconditional `Jmp` instruction.
    pub const fn new_conditional(
        target: Operand,
        condition: Operand,
        predicate: Predicate,
    ) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            target,
            condition: Some(condition),
            predicate: Some(predicate),
            debug_loc: None,
        }
    }

    /// Get target [`Operand`].
    pub fn get_target(&self) -> &Operand {
        &self.target
    }

    /// Set target [`Operand`].
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Get condition operand [`Operand`].
    pub fn get_condition(&self) -> Option<&Operand> {
        self.condition.as_ref()
    }

    /// Set condition [`Operand`].
    pub fn set_condition(&mut self, condition: Option<Operand>) {
        self.condition = condition;
    }

    /// Get [`Predicate`].
    pub fn get_predicate(&self) -> Option<&Predicate> {
        self.predicate.as_ref()
    }

    /// Set [`Predicate`].
    pub fn set_predicate(&mut self, predicate: Option<Predicate>) {
        self.predicate = predicate;
    }
}

impl LoweredInstruction for Jmp {
    fn is_terminator(&self) -> bool {
        true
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
        f(&self.target);
        if let Some(condition) = &self.condition {
            f(condition);
        }
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let _ = f;
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.target);
        if let Some(condition) = &mut self.condition {
            f(condition);
        }
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let _ = f;
    }
}
