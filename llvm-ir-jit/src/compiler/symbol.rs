//! Symbol (global variables, functions, ...) known to
//! [Compiler](crate::compiler::compiler::Compiler).

use core::borrow::Borrow;
use core::fmt::Debug;
use core::fmt::Display;
use core::slice::Iter;
use core::sync::atomic::AtomicUsize;
use core::sync::atomic::Ordering as AtomicOrdering;

use alloc::string::String;
use alloc::sync::Arc;

use alloc::vec::Vec;
use llvm_ir_parser::bitcode::function::FunctionRef as LLVMFunctionRef;
use llvm_ir_parser::bitcode::global_variable::GlobalVariableRef as LLVMGlobalVariableRef;
use llvm_ir_parser::parser::codes::linkage_code::LinkageCode as LLVMLinkageCode;

use crate::arch::arch;
use crate::assembly::operand::SizedOperand;

/// Unique [Symbol] identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SymbolID(usize);

impl SymbolID {
    /// Invalid [`SymbolID`].
    pub const INVALID: Self = SymbolID(usize::MAX);

    fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);

        let id = match ID.fetch_update(AtomicOrdering::Relaxed, AtomicOrdering::Relaxed, |id| {
            let result = id + 1;
            if result != usize::MAX {
                Some(result)
            } else {
                None
            }
        }) {
            Ok(id) => id,
            Err(_) => panic!("Unable to allocate fresh symbol ID"),
        };

        SymbolID(id)
    }

    /// Check if [`SymbolID`] is valid.
    pub const fn is_valid(&self) -> bool {
        self.0 != usize::MAX
    }

    /// Get raw underling value from [`SymbolID`].
    pub const fn raw(&self) -> usize {
        self.0
    }

    /// Create a [`SymbolID`] from raw value.
    ///
    /// # Safety
    /// Every [`SymbolID`] must be unique. Thus, it is the responsibility of the programmer to
    /// create only valid [`SymbolID`].
    pub unsafe fn from_raw(id: usize) -> Self {
        Self(id)
    }
}

impl Display for SymbolID {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Symbol({:04x})", self.0)
    }
}

/// Type of a [`Symbol`].
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum SymbolType {
    /// Type for global variables.
    GlobalVariable,
    /// Type for functions.
    Function,
}

impl Display for SymbolType {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SymbolType::GlobalVariable => write!(f, "Global Variable"),
            SymbolType::Function => write!(f, "Function"),
        }
    }
}

#[derive(Debug, Clone, Hash)]
struct InnerSymbol {
    id: SymbolID,
    ty: SymbolType,
    identifier: String,
    alignment: usize,
    size: usize,
    constant: bool,
    global: bool,
    external: bool,
}

/// Symbol.
#[derive(Debug, Clone, Hash)]
pub struct Symbol(Arc<InnerSymbol>);

impl Symbol {
    /// Check if [`Symbol`] is valid.
    pub fn is_valid(&self) -> bool {
        self.0.id.is_valid()
    }

    /// Get [`SymbolID`] of [`Symbol`].
    pub fn id(&self) -> SymbolID {
        self.0.id
    }

    /// Get [`SymbolType`] of [`Symbol`].
    pub fn ty(&self) -> SymbolType {
        self.0.ty
    }

    /// Get alignment of [`Symbol`]
    pub fn alignment(&self) -> usize {
        self.0.alignment
    }

    /// Get size of [`Symbol`]
    pub fn size(&self) -> usize {
        self.0.size
    }

    /// Get idententifier of [`Symbol`]
    pub fn identifier(&self) -> &str {
        self.0.identifier.as_ref()
    }

    /// Check if [`Symbol`] is constant.
    pub fn constant(&self) -> bool {
        self.0.constant
    }

    /// Check if [`Symbol`] is externally defined.
    pub fn external(&self) -> bool {
        self.0.external
    }

    /// Check if [`Symbol`] is globally defined.
    pub fn global(&self) -> bool {
        self.0.global
    }

    /// Check if [`Symbol`] belongs to [`Function`](crate::assembly::function::Function).
    pub fn is_function(&self) -> bool {
        self.0.ty == SymbolType::Function
    }

    /// Check if [`Symbol`] belongs to a global variable.
    pub fn is_global_var(&self) -> bool {
        self.0.ty == SymbolType::GlobalVariable
    }

    /// Downgrade [`Symbol`] to [`TemporarySymbol`].
    pub fn downgrade(self) -> TemporarySymbol {
        TemporarySymbol(self)
    }
}

impl Display for Symbol {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0.identifier)
    }
}

impl Borrow<SymbolID> for Symbol {
    fn borrow(&self) -> &SymbolID {
        &self.0.id
    }
}

impl Eq for Symbol {}

impl PartialEq for Symbol {
    fn eq(&self, other: &Self) -> bool {
        self.0.id == other.0.id
    }
}

impl Ord for Symbol {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.0.id.cmp(&other.0.id)
    }
}

impl PartialOrd for Symbol {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        self.0.id.partial_cmp(&other.0.id)
    }
}

impl SizedOperand for Symbol {
    fn size(&self) -> usize {
        self.0.size
    }
}

/// Temporary symbol created during analysis/transformation pass.
#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct TemporarySymbol(Symbol);

impl TemporarySymbol {
    /// Create a new [`TemporarySymbol`]
    pub fn create(
        ty: SymbolType,
        identifier: String,
        alignment: usize,
        size: usize,
        constant: bool,
    ) -> Self {
        Self(Symbol(Arc::new(InnerSymbol {
            id: SymbolID::new(),
            ty,
            identifier,
            alignment,
            size,
            constant,
            global: false,
            external: false,
        })))
    }
}

impl Display for TemporarySymbol {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.0.identifier())
    }
}

impl Borrow<SymbolID> for TemporarySymbol {
    fn borrow(&self) -> &SymbolID {
        &self.0.borrow()
    }
}

impl SizedOperand for TemporarySymbol {
    fn size(&self) -> usize {
        self.0.size()
    }
}

/// Abstraction of a [`Symbol`] map.
#[derive(Debug)]
pub struct Symbols {
    symbols_by_id: Vec<Symbol>,
    symbols_by_identifier: Vec<Symbol>,
}

impl Symbols {
    /// Create a new empty [`Symbol`] map.
    pub const fn new() -> Self {
        Self {
            symbols_by_id: Vec::new(),
            symbols_by_identifier: Vec::new(),
        }
    }

    /// Promote a [`TemporarySymbol`] to a full [`Symbol`]
    pub fn promote_temporary(&mut self, tmp_symbol: TemporarySymbol) -> Symbol {
        let symbol = tmp_symbol.0;

        match self
            .symbols_by_identifier
            .binary_search_by(|other| other.identifier().cmp(&symbol.0.identifier))
        {
            Ok(idx) => self.symbols_by_identifier[idx].clone(),
            Err(idx) => {
                self.symbols_by_identifier.insert(idx, symbol.clone());
                match self
                    .symbols_by_id
                    .binary_search_by(|other| other.id().cmp(&symbol.id()))
                {
                    Ok(idx) => panic!(
                        "Found duplicate symbol for {}: {}",
                        symbol, self.symbols_by_id[idx]
                    ),
                    Err(idx) => {
                        self.symbols_by_id.insert(idx, symbol.clone());
                    }
                };

                symbol
            }
        }
    }

    /// Register a new [`LLVMGlobalVariableRef`].
    pub fn register_global_variable(&mut self, global_var: LLVMGlobalVariableRef) -> Symbol {
        match self
            .symbols_by_identifier
            .binary_search_by(|other| other.identifier().cmp(&global_var.identifier))
        {
            Ok(idx) => self.symbols_by_identifier[idx].clone(),
            Err(idx) => {
                let symbol = Symbol(Arc::new(InnerSymbol {
                    id: SymbolID::new(),
                    ty: SymbolType::GlobalVariable,
                    identifier: global_var.identifier.clone(),
                    alignment: global_var.alignment(),
                    size: global_var.explicit_ty.size(),
                    constant: global_var.constant,
                    global: global_var.linkage != LLVMLinkageCode::Internal,
                    external: global_var.initializer.is_none(),
                }));

                self.symbols_by_identifier.insert(idx, symbol.clone());

                match self
                    .symbols_by_id
                    .binary_search_by(|other| other.id().cmp(&symbol.id()))
                {
                    Ok(idx) => panic!(
                        "Found duplicate symbol for {}: {}",
                        symbol, self.symbols_by_id[idx]
                    ),
                    Err(idx) => {
                        self.symbols_by_id.insert(idx, symbol.clone());
                    }
                };

                symbol
            }
        }
    }

    /// Register a new [`LLVMFunctionRef`].
    pub fn register_function(&mut self, function: LLVMFunctionRef) -> Symbol {
        match self
            .symbols_by_identifier
            .binary_search_by(|other| other.identifier().cmp(&function.identifier))
        {
            Ok(idx) => self.symbols_by_identifier[idx].clone(),
            Err(idx) => {
                let symbol = Symbol(Arc::new(InnerSymbol {
                    id: SymbolID::new(),
                    ty: SymbolType::Function,
                    identifier: function.identifier.clone(),
                    alignment: arch::FUNCTION_ALIGNMENT,
                    size: arch::WORD_SIZE,
                    constant: true,
                    global: function.linkage != LLVMLinkageCode::Internal,
                    external: function.prototype,
                }));

                self.symbols_by_identifier.insert(idx, symbol.clone());

                match self
                    .symbols_by_id
                    .binary_search_by(|other| other.id().cmp(&symbol.id()))
                {
                    Ok(idx) => panic!(
                        "Found duplicate symbol for {}: {}",
                        symbol, self.symbols_by_id[idx]
                    ),
                    Err(idx) => {
                        self.symbols_by_id.insert(idx, symbol.clone());
                    }
                };

                symbol
            }
        }
    }

    /// Get [`Symbol`] by `Identifier`.
    pub fn get_by_identifier<Identifier: AsRef<str>>(
        &self,
        identifier: Identifier,
    ) -> Option<Symbol> {
        match self
            .symbols_by_identifier
            .binary_search_by(|other| other.identifier().cmp(identifier.as_ref()))
        {
            Ok(idx) => Some(self.symbols_by_identifier[idx].clone()),
            Err(_) => None,
        }
    }

    /// Get [`Symbol`] by [`SymbolID`].
    pub fn get_by_id<ID: Borrow<SymbolID>>(&self, symbol_id: ID) -> Symbol {
        let symbol_id = symbol_id.borrow();
        match self
            .symbols_by_id
            .binary_search_by(|other| other.id().cmp(symbol_id))
        {
            Ok(idx) => self.symbols_by_id[idx].clone(),
            Err(_) => panic!("Found SymbolID without symbol: {}", symbol_id),
        }
    }

    /// Try to get [`Symbol`] by [`SymbolID`].
    pub fn try_get_by_id<ID: Borrow<SymbolID>>(&self, symbol_id: ID) -> Option<Symbol> {
        let symbol_id = symbol_id.borrow();
        match self
            .symbols_by_id
            .binary_search_by(|other| other.id().cmp(symbol_id))
        {
            Ok(idx) => Some(self.symbols_by_id[idx].clone()),
            Err(_) => None,
        }
    }

    /// Get an [`Iterator`] over all registered [`Symbol`]s.
    pub fn iter(&self) -> Iter<'_, Symbol> {
        self.symbols_by_id.iter()
    }
}
