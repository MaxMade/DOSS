//! Abstraction of a function.

use core::borrow::{Borrow, BorrowMut};
use core::fmt::Display;

use alloc::string::String;
use alloc::vec::Vec;

use crate::assembly::basic_block::BasicBlock;
use crate::assembly::operand::SymbolID;
use crate::debug::location::Location;

/// Function containing assembly instructions.
#[derive(Debug, Clone)]
pub struct Function {
    symbol: SymbolID,
    identifier: String,
    global: bool,
    external: bool,
    basic_blocks: Vec<BasicBlock>,
    debug_loc: Option<Location>,
}

impl Display for Function {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.identifier)
    }
}

impl Borrow<SymbolID> for Function {
    fn borrow(&self) -> &SymbolID {
        self.symbol.borrow()
    }
}

impl BorrowMut<SymbolID> for Function {
    fn borrow_mut(&mut self) -> &mut SymbolID {
        self.symbol.borrow_mut()
    }
}

impl Eq for Function {}

impl PartialEq for Function {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Ord for Function {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.symbol.cmp(&other.symbol)
    }
}

impl PartialOrd for Function {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.symbol.partial_cmp(&other.symbol)
    }
}

impl Function {
    /// Create a new [`Function`].
    pub fn new(symbol: SymbolID, identifier: String, global: bool, external: bool) -> Self {
        Self {
            symbol,
            identifier,
            global,
            external,
            basic_blocks: Vec::new(),
            debug_loc: None,
        }
    }

    /// Get [`SymbolID`].
    pub fn id(&self) -> SymbolID {
        self.symbol.clone()
    }

    /// Get function identifier.
    pub fn identifier(&self) -> &str {
        self.identifier.as_str()
    }

    /// Check if function is globally visible.
    pub fn is_global(&self) -> bool {
        self.global
    }

    /// Check if function is externally visible.
    pub fn is_external(&self) -> bool {
        self.external
    }

    /// Get an interator over all [`BasicBlock`]
    pub fn basic_blocks(&self) -> &[BasicBlock] {
        &self.basic_blocks[..]
    }

    /// Get a mutable interator over all [`BasicBlock`]
    pub fn basic_blocks_mut(&mut self) -> &mut [BasicBlock] {
        &mut self.basic_blocks[..]
    }

    /// Append a new `basic_block`.
    pub fn append_basic_block(&mut self, basic_block: BasicBlock) {
        self.basic_blocks.push(basic_block);
    }

    /// Get [`Location`] (if available).
    pub fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    /// Set [`Location`].
    pub fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }
}
