//! x86_64 `CALL` instruction

use core::fmt::Display;

use crate::assembly::condition::Condition;
use crate::assembly::instruction::AssemblyInstruction;
use crate::assembly::instruction::Prefix;
use crate::assembly::operand::Operand;
use crate::assembly::operand::Register;
use crate::assembly::status_flags::StatusFlags;
use crate::compiler::symbol::TemporarySymbol;
use crate::debug::location::Location;

/// `CALL` instruction
#[derive(Debug, Clone)]
pub struct Call {
    target: Operand,
    prefix: Option<Prefix>,

    debug_loc: Option<Location>,
    static_call: Option<StaticCallSource>,
}

impl Call {
    /// Create a new `CALL` instruction.
    pub const fn new(target: Operand) -> Self {
        Self {
            target,
            prefix: None,
            debug_loc: None,
            static_call: None,
        }
    }

    /// Create a new `Call` instruction with [`Prefix`].
    pub const fn new_with_prefix(target: Operand, prefix: Prefix) -> Self {
        Self {
            target,
            prefix: Some(prefix),
            debug_loc: None,
            static_call: None,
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

    /// Get [`StaticCallSource`].
    pub fn get_static_call_info(&self) -> Option<&StaticCallSource> {
        self.static_call.as_ref()
    }

    /// Set [`StaticCallSource`].
    pub fn set_static_call_info(&mut self, src: Option<StaticCallSource>) {
        self.static_call = src;
    }
}

/// Source Operand (parameter) for static call
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StaticCallSource {
    parameter: Register,
    base_offset: usize,
    callback_offset: usize,
    symbol: TemporarySymbol,
}

impl StaticCallSource {
    /// Create a new [`StaticCallSource`].
    pub fn new(
        parameter: Register,
        base_offset: usize,
        callback_offset: usize,
        symbol: TemporarySymbol,
    ) -> Self {
        Self {
            parameter,
            base_offset,
            callback_offset,
            symbol,
        }
    }

    /// Get [`TemporarySymbol`].
    pub fn symbol(&self) -> &TemporarySymbol {
        &self.symbol
    }

    /// Get source parameter.
    pub fn paramter(&self) -> &Register {
        &self.parameter
    }

    /// Get byte offset of callback structure relative to beginning.
    ///
    /// # Example
    /// ```c
    /// struct ops {
    ///     void (*foo)(void);
    ///     void (*bar)(void);
    /// };
    ///
    /// struct state {
    ///     int x;
    ///     int y;
    ///     struct ops ops;
    /// };
    ///
    /// struct state *state = ...;
    ///
    /// // Base Offset: offsetof(typeof(*state), ops)
    /// ```
    pub fn base_offset(&self) -> usize {
        self.base_offset
    }

    /// Get byte offset of callback relative to struct beginning.
    ///
    /// # Example
    /// ```c
    /// struct ops {
    ///     void (*foo)(void);
    ///     void (*bar)(void);
    /// };
    ///
    /// struct state {
    ///     int x;
    ///     int y;
    ///     struct ops ops;
    /// };
    ///
    /// struct state *state = ...;
    ///
    /// // Callback Offset: offsetof(struct ops, bar)
    /// ```
    pub fn callback_offset(&self) -> usize {
        self.callback_offset
    }
}

impl Display for Call {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if let Some(prefix) = self.prefix {
            write!(f, "{} ", prefix)?;
        }
        if let Operand::Register(phys_reg) = self.target {
            write!(f, "call *{}", phys_reg)
        } else {
            write!(f, "call {}", self.target)
        }
    }
}

impl AssemblyInstruction for Call {
    fn modifies_flags(&self) -> StatusFlags {
        StatusFlags::empty()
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

    fn get_dst(&self) -> Option<&Operand> {
        None
    }

    fn get_src(&self) -> Option<&Operand> {
        None
    }

    fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
