//! x86_64 `DIV`/`IDIV` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::operand::Operands;
use crate::assembly::status_flags::StatusFlag;
use crate::assembly::status_flags::StatusFlags;

/// `DIV` instruction
#[derive(Debug, Clone)]
pub struct Div {
    divisor: Operands,
}

impl Div {
    /// Create a new `DIV` instruction.
    pub const fn new(divisor: Operands) -> Self {
        Self { divisor }
    }
}

impl Display for Div {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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

    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<Operands> {
        None
    }

    fn get_src(&self) -> Option<Operands> {
        None
    }
}

/// `IDIV` instruction
#[derive(Debug, Clone)]
pub struct IDiv {
    divisor: Operands,
}

impl IDiv {
    /// Create a new `IDIV` instruction.
    pub const fn new(divisor: Operands) -> Self {
        Self { divisor }
    }
}

impl Display for IDiv {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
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

    fn get_condition(&self) -> Option<Condition> {
        None
    }

    fn get_dst(&self) -> Option<Operands> {
        None
    }

    fn get_src(&self) -> Option<Operands> {
        None
    }
}
