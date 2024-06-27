//! `JMPcc` instructions

use core::fmt::Display;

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
}

impl Display for Jmp {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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
        }
    }
    /// Get target operand
    pub fn get_target(&self) -> Operand {
        self.target.clone()
    }

    /// Get condition operand
    pub fn get_condition(&self) -> Option<Operand> {
        self.condition.clone()
    }

    /// Get predicate
    pub fn get_predicate(&self) -> Option<Predicate> {
        self.predicate
    }

    /// Set target operand
    pub fn set_target(&mut self, target: Operand) {
        self.target = target;
    }

    /// Set condition operand
    pub fn set_condition(&mut self, condition: Option<Operand>) {
        self.condition = condition;
    }

    /// Set predicate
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
        self.condition.clone()
    }
}
