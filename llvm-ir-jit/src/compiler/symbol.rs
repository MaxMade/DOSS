//! Symbol (global variables, functions, ...) known to
//! [Compiler](crate::compiler::compiler::Compiler).

use core::borrow::Borrow;
use core::fmt::Display;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::collections::btree_map::BTreeMap;
use alloc::string::String;

use alloc::string::ToString;

use llvm_ir_parser::bitcode::function::FunctionRef as LLVMFunctionRef;
use llvm_ir_parser::bitcode::global_variable::GlobalVariableRef as LLVMGlobalVariableRef;

/// Unique [Symbol] identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SymbolID(usize);

impl SymbolID {
    fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        SymbolID(ID.fetch_add(1, AtomicOrdering::SeqCst))
    }
}

impl Display for SymbolID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Symbol({:04x})", self.0)
    }
}

/// Unique symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Symbol {
    /// Symbol associated with global variables.
    GlobalVariable(SymbolID),

    /// Symbol associated with functions.
    Function(SymbolID),
}

impl Display for Symbol {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Symbol::GlobalVariable(symbol_id) => write!(f, "GlobalVariable{}", symbol_id),
            Symbol::Function(symbol_id) => write!(f, "Function{}", symbol_id),
        }
    }
}

/// Type Alias for Identifiers of [`Symbol`]s.
pub type Identifier = String;

/// Type Alias for [`Identifier`] Reference.
pub type IdentifierRef<'a> = &'a str;

/// Abstraction of a [`Symbol`] map.
#[derive(Debug)]
pub struct Symbols {
    identifiers: BTreeMap<Identifier, Symbol>,
}

impl Symbols {
    /// Create a new empty [`Symbol`] map.
    pub const fn new() -> Self {
        Self {
            identifiers: BTreeMap::new(),
        }
    }

    /// Register a new [`LLVMGlobalVariableRef`].
    pub fn register_global_variable(&mut self, global_var: LLVMGlobalVariableRef) -> Symbol {
        // Check if an entry with identifier already exists
        if self.identifiers.contains_key(&global_var.identifier) {
            panic!(
                "Unable to register global variable with identifier: {}",
                global_var.identifier
            );
        }

        // Create new symbol
        let symbol = Symbol::GlobalVariable(SymbolID::new());

        // Register symbol
        let previous = self
            .identifiers
            .insert(global_var.identifier.clone(), symbol);
        assert!(previous.is_none());

        symbol
    }

    /// Register a new [`LLVMFunctionRef`].
    pub fn register_function(&mut self, function: LLVMFunctionRef) -> Symbol {
        // Check if an entry with identifier already exists
        if self.identifiers.contains_key(&function.identifier) {
            panic!(
                "Unable to register global variable with identifier: {}",
                function.identifier
            );
        }

        // Create new symbol
        let symbol = Symbol::GlobalVariable(SymbolID::new());

        // Register symbol
        let previous = self.identifiers.insert(function.identifier.clone(), symbol);
        assert!(previous.is_none());

        symbol
    }

    /// Get [`Symbol`] by [`Identifier`].
    pub fn symbol_by_identifier<T: Borrow<Identifier>>(&self, identifier: T) -> Option<Symbol> {
        self.identifiers.get(identifier.borrow()).cloned()
    }
}
