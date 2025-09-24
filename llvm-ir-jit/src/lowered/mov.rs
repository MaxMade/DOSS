//! `MOV` instructions

use core::fmt::Display;

use crate::debug::location::Location;
use crate::lowered::instruction::InstructionIndex;
use crate::lowered::instruction::LoweredInstruction;
use crate::lowered::operand::Operand;
use crate::lowered::predicate::Predicate;

/// `MOV` instructions
#[derive(Debug, Clone)]
pub struct Mov {
    idx: InstructionIndex,

    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,

    debug_loc: Option<Location>,
}

impl Display for Mov {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(f, "mov {}, {}", self.src, self.dst)
    }
}

impl Mov {
    /// Create a new lowered `Mov` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for Mov {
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
        f(&self.src);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}

/// `MOVSX` instructions
#[derive(Debug, Clone)]
pub struct MovSx {
    idx: InstructionIndex,

    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,

    debug_loc: Option<Location>,
}

impl Display for MovSx {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(f, "movsx {}, {}", self.src, self.dst)
    }
}

impl MovSx {
    /// Create a new lowered `MovSx` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for MovSx {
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
        f(&self.src);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}

/// `MOVZX` instructions
#[derive(Debug, Clone)]
pub struct MovZx {
    idx: InstructionIndex,

    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,

    debug_loc: Option<Location>,
}

impl Display for MovZx {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(f, "movzx {}, {}", self.src, self.dst)
    }
}

impl MovZx {
    /// Create a new lowered `MovZx` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for MovZx {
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
        f(&self.src);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}

/// `CMOVcc` instructions
#[derive(Debug, Clone)]
pub struct CMov {
    idx: InstructionIndex,

    /// Condition operand.
    condition: Operand,
    /// Predicate for conditional execution
    predicate: Predicate,
    /// Source operand.
    src: Operand,
    /// Destination operand.
    dst: Operand,

    debug_loc: Option<Location>,
}

impl Display for CMov {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(f, "cmov{} {}, {}", self.predicate, self.src, self.dst)
    }
}

impl CMov {
    /// Create a new lowered `CMov` instruction.
    pub const fn new(condition: Operand, predicate: Predicate, src: Operand, dst: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            condition,
            predicate,
            src,
            dst,
            debug_loc: None,
        }
    }

    /// Get condition operand
    pub fn get_condition(&self) -> Operand {
        self.condition.clone()
    }

    /// Set condition operand
    pub fn set_condition(&mut self, condition: Operand) {
        self.condition = condition;
    }

    /// Set predicate
    pub fn set_predicate(&mut self, predicate: Predicate) {
        self.predicate = predicate;
    }

    /// Get predicate
    pub fn get_predicate(&self) -> Predicate {
        self.predicate
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for CMov {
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
        f(&self.src);
        f(&self.condition);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
        f(&mut self.condition);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}

/// `MOVABS` instructions
#[derive(Debug, Clone)]
pub struct MovAbs {
    idx: InstructionIndex,

    /// Source operand.
    src: Operand,

    /// Destination operand.
    dst: Operand,

    debug_loc: Option<Location>,
}

impl Display for MovAbs {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(debug_loc) = &self.debug_loc {
            write!(f, "{}; ", debug_loc)?;
        }
        write!(f, "movabs {}, {}", self.src, self.dst)
    }
}

impl MovAbs {
    /// Create a new lowered `MovAbs` instruction.
    pub const fn new(src: Operand, dst: Operand) -> Self {
        Self {
            idx: InstructionIndex::new(0),
            src,
            dst,
            debug_loc: None,
        }
    }

    /// Get destination [`Operand`].
    pub fn get_dst(&self) -> &Operand {
        &self.dst
    }

    /// Set destination [`Operand`].
    pub fn set_dst(&mut self, dst: Operand) {
        self.dst = dst;
    }

    /// Get source [`Operand`].
    pub fn get_src(&self) -> &Operand {
        &self.src
    }

    /// Set source [`Operand`].
    pub fn set_src(&mut self, src: Operand) {
        self.src = src;
    }
}

impl LoweredInstruction for MovAbs {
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
        f(&self.src);
    }

    fn for_each_output_operand<F: FnMut(&Operand)>(&self, f: F) {
        let mut f = f;
        f(&self.dst);
    }

    fn for_each_input_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.src);
    }

    fn for_each_output_operand_mut<F: FnMut(&mut Operand)>(&mut self, f: F) {
        let mut f = f;
        f(&mut self.dst);
    }
}
