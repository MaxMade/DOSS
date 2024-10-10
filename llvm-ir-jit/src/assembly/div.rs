//! x86_64 `DIV`/`IDIV` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlag;
use crate::assembly::status_flags::StatusFlags;
use crate::debug::location::Location;

/// `DIV` instruction
#[derive(Debug, Clone)]
pub struct Div {
    divisor: Operands,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl Div {
    /// Create a new `DIV` instruction.
    pub const fn new(divisor: Operands) -> Self {
        Self {
            divisor,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `DIV` instruction with [`Prefix`].
    pub const fn new_with_prefix(divisor: Operands, prefix: Prefix) -> Self {
        Self {
            divisor,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for Div {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(
            f,
            "div{} {}",
            Operands::unary_instruction_suffix(&self.divisor),
            self.divisor
        )
    }
}

impl AssemblyInstruction for Div {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlag::Overflow
            | StatusFlag::Sign
            | StatusFlag::Zero
            | StatusFlag::Auxiliary
            | StatusFlag::Carry
            | StatusFlag::Parity
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        Some(&self.divisor)
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}

/// `IDIV` instruction
#[derive(Debug, Clone)]
pub struct IDiv {
    divisor: Operands,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
}

impl IDiv {
    /// Create a new `IDIV` instruction.
    pub const fn new(divisor: Operands) -> Self {
        Self {
            divisor,
            prefix: None,
            debug_loc: None,
        }
    }

    /// Create a new `IDIV` instruction with [`Prefix`].
    pub const fn new_with_prefix(divisor: Operands, prefix: Prefix) -> Self {
        Self {
            divisor,
            prefix: Some(prefix),
            debug_loc: None,
        }
    }
}

impl Display for IDiv {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        write!(
            f,
            "idiv{} {}",
            Operands::unary_instruction_suffix(&self.divisor),
            self.divisor
        )
    }
}

impl AssemblyInstruction for IDiv {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlag::Overflow
            | StatusFlag::Sign
            | StatusFlag::Zero
            | StatusFlag::Auxiliary
            | StatusFlag::Carry
            | StatusFlag::Parity
    }

    fn requires_flags(&self) -> StatusFlags {
        StatusFlags::empty()
    }

    fn get_prefix(&self) -> Option<Prefix> {
        self.prefix.clone()
    }
    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<&Operands> {
        None
    }

    fn get_src(&self) -> Option<&Operands> {
        Some(&self.divisor)
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
