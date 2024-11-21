//! Abstraction of a global variable.

use core::borrow::{Borrow, BorrowMut};
use core::fmt::Display;

use alloc::string::String;

use crate::assembly::operand::Operand;
use crate::assembly::operand::SymbolID;

/// GlobalVariable containing assembly instructions.
#[derive(Debug, Clone)]
pub struct GlobalVariable {
    symbol: SymbolID,
    identifier: String,
    alignment: usize,
    size: usize,
    global: bool,
    external: bool,
    constant: bool,
    initializer: Operand,
}

impl Display for GlobalVariable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.identifier)
    }
}

impl Borrow<SymbolID> for GlobalVariable {
    fn borrow(&self) -> &SymbolID {
        self.symbol.borrow()
    }
}

impl BorrowMut<SymbolID> for GlobalVariable {
    fn borrow_mut(&mut self) -> &mut SymbolID {
        self.symbol.borrow_mut()
    }
}

impl Eq for GlobalVariable {}

impl PartialEq for GlobalVariable {
    fn eq(&self, other: &Self) -> bool {
        self.identifier.eq(&other.identifier)
    }
}

impl Ord for GlobalVariable {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.symbol.cmp(&other.symbol)
    }
}

impl PartialOrd for GlobalVariable {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.symbol.partial_cmp(&other.symbol)
    }
}

impl GlobalVariable {
    /// Create a new [`GlobalVariable`].
    pub fn new(
        symbol: SymbolID,
        identifier: String,
        initializer: Operand,
        size: usize,
        alignment: usize,
        global: bool,
        external: bool,
        constant: bool,
    ) -> Self {
        Self {
            symbol,
            identifier,
            size,
            alignment,
            global,
            external,
            constant,
            initializer,
        }
    }

    /// Get [`SymbolID`].
    pub fn id(&self) -> SymbolID {
        self.symbol.clone()
    }

    /// Get global variable identifier.
    pub fn identifier(&self) -> &str {
        self.identifier.as_str()
    }

    /// Get alignment of [`GlobalVariable`]
    pub fn alignment(&self) -> usize {
        self.alignment
    }

    /// Get size of [`GlobalVariable`]
    pub fn size(&self) -> usize {
        self.size
    }

    /// Check if global variable is globally visible.
    pub fn is_global(&self) -> bool {
        self.global
    }

    /// Check if global variable is externally visible.
    pub fn is_external(&self) -> bool {
        self.external
    }

    /// Check if global variable is externally visible.
    pub fn is_constant(&self) -> bool {
        self.constant
    }

    /// Get initializer values of [`GlobalVariable`]
    pub fn initializer(&self) -> &Operand {
        &self.initializer
    }

    /// Get initializer values of [`GlobalVariable`]
    pub fn initializer_mut(&mut self) -> &mut Operand {
        &mut self.initializer
    }
}
