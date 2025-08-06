//! Abstraction of a function.

use core::borrow::{Borrow, BorrowMut};
use core::fmt::Display;

use alloc::vec::Vec;

use crate::assembly::basic_block::BasicBlock;
use crate::compiler::symbol::Symbol;
use crate::debug::location::Location;
use crate::debug::state::State as DebugInfo;

/// Function containing assembly instructions.
#[derive(Debug, Clone)]
pub struct Function {
    symbol: Symbol,
    basic_blocks: Vec<BasicBlock>,

    debug_info: Option<DebugInfo>,
    debug_loc: Option<Location>,
}

impl Display for Function {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.identifier())
    }
}

impl Borrow<Symbol> for Function {
    fn borrow(&self) -> &Symbol {
        self.symbol.borrow()
    }
}

impl BorrowMut<Symbol> for Function {
    fn borrow_mut(&mut self) -> &mut Symbol {
        self.symbol.borrow_mut()
    }
}

impl Eq for Function {}

impl PartialEq for Function {
    fn eq(&self, other: &Self) -> bool {
        self.symbol.eq(&other.symbol)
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
    pub fn new(symbol: Symbol) -> Self {
        Self {
            symbol,
            basic_blocks: Vec::new(),
            debug_info: None,
            debug_loc: None,
        }
    }

    /// Get [`Symbol`].
    pub fn symbol(&self) -> Symbol {
        self.symbol.clone()
    }

    /// Get function identifier.
    pub fn identifier(&self) -> &str {
        self.symbol.identifier()
    }

    /// Check if function is globally visible.
    pub fn global(&self) -> bool {
        self.symbol.global()
    }

    /// Check if function is externally visible.
    pub fn external(&self) -> bool {
        self.symbol.external()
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

    /// Insert [`BasicBlock`] at 0-indexed `position`.
    pub fn insert_basic_block(&mut self, position: usize, basic_block: BasicBlock) {
        self.basic_blocks.insert(position, basic_block);
    }

    /// Get [`Location`] (if available).
    pub fn get_debug_loc(&self) -> Option<&Location> {
        self.debug_loc.as_ref()
    }

    /// Set [`Location`].
    pub fn set_debug_loc(&mut self, debug_loc: Option<Location>) {
        self.debug_loc = debug_loc;
    }

    /// Update [`DebugInfo`].
    pub fn update_debug_info(&mut self, debug_info: DebugInfo) {
        self.debug_info = Some(debug_info);
    }

    /// Get [`DebugInfo`].
    pub fn get_debug_info(&self) -> Option<&DebugInfo> {
        self.debug_info.as_ref()
    }

    /// Get mutable [`DebugInfo`].
    pub fn get_debug_info_mut(&mut self) -> Option<&mut DebugInfo> {
        self.debug_info.as_mut()
    }
}
