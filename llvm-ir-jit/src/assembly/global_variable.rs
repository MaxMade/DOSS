//! Abstraction of a global variable.

use core::borrow::Borrow;
use core::fmt::Display;

use crate::assembly::operand::Operand;
use crate::compiler::symbol::{Symbol, SymbolID};

/// GlobalVariable containing assembly instructions.
#[derive(Debug, Clone)]
pub struct GlobalVariable {
    symbol: Symbol,
    initializer: Operand,
}

impl Display for GlobalVariable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.symbol.identifier())
    }
}

impl Borrow<SymbolID> for GlobalVariable {
    fn borrow(&self) -> &SymbolID {
        self.symbol.borrow()
    }
}

impl Eq for GlobalVariable {}

impl PartialEq for GlobalVariable {
    fn eq(&self, other: &Self) -> bool {
        self.symbol.eq(&other.symbol)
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
    pub fn new(symbol: Symbol, initializer: Operand) -> Self {
        Self {
            symbol,
            initializer,
        }
    }

    /// Get [`SymbolID`].
    pub fn id(&self) -> SymbolID {
        self.symbol.id()
    }

    /// Get global variable identifier.
    pub fn identifier(&self) -> &str {
        self.symbol.identifier()
    }

    /// Get alignment of [`GlobalVariable`]
    pub fn alignment(&self) -> usize {
        self.symbol.alignment()
    }

    /// Get size of [`GlobalVariable`]
    pub fn size(&self) -> usize {
        self.symbol.size()
    }

    /// Check if global variable is globally visible.
    pub fn global(&self) -> bool {
        self.symbol.global()
    }

    /// Check if global variable is externally visible.
    pub fn external(&self) -> bool {
        self.symbol.external()
    }

    /// Check if global variable is externally visible.
    pub fn constant(&self) -> bool {
        self.symbol.constant()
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
