//! Just-In-Time compiler.

use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use alloc::fmt;

use alloc::vec::Vec;
use llvm_ir_parser::bitcode::bitcode;

use crate::instructions::function::Function;
use crate::instructions::operand::GlobalSymbol;
use crate::passes::manager::PassManager;
use crate::passes::pass::Pass;
use crate::passes::pass::PassError;

// use crate::passes::analysis::cfg;
// use crate::passes::analysis::dfs;
// use crate::passes::analysis::dom;
// use crate::passes::analysis::pass;

/// Just-In-Time Compiler.
#[derive(Debug)]
pub struct JITCompiler<'a> {
    /// Parsed LLVM bitcode.
    pub(crate) bitcode: bitcode::Bitcode,

    /// List of all global symbols (excluding functions)
    lowered_global_symbols: Vec<GlobalSymbol>,

    /// List of functions
    lowered_functions: BTreeSet<Function>,

    /// Analysis Pass Manager
    pass_manager: PassManager<'a>,
    // /// CFGs for each function
    // pub(crate) cfgs: collections::BTreeMap<function::FunctionRef, cfg::CFG>,

    // /// CFGs for each function
    // pub(crate) dfs: collections::BTreeMap<function::FunctionRef, dfs::DFS>,
}

/// Errors related to Just-In-Time compiling.
#[derive(Debug, PartialEq, Eq)]
pub enum JITCompilerError {
    /// Error during related to pass execution.
    PassError(PassError),
}

impl fmt::Display for JITCompilerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JITCompilerError::PassError(err) => write!(f, "{}", err),
        }
    }
}

impl<'a> JITCompiler<'a> {
    /// Create a new [`JITCompiler`] instance.
    pub fn new(bitcode: bitcode::Bitcode) -> Self {
        let lowered_global_symbols = Vec::with_capacity(bitcode.global_variables.len());
        let lowered_functions = BTreeSet::new();
        let pass_manager = PassManager::new();

        Self {
            bitcode,
            lowered_global_symbols,
            lowered_functions,
            pass_manager,
        }
    }

    /// Allocate a new [`GlobalSymbol`].
    pub fn allocate_new_global_symbol(&mut self, size: u32, alignment: u32) -> GlobalSymbol {
        let symbol = GlobalSymbol {
            identifier: u32::try_from(self.lowered_global_symbols.len()).unwrap(),
            size,
            alignment,
        };

        self.lowered_global_symbols.push(symbol);
        self.lowered_global_symbols.last().unwrap().clone()
    }

    /// Add a new lowered function.
    pub fn add_function(&mut self, function: Function) {
        let unique = self.lowered_functions.insert(function);
        assert!(unique);
    }

    /// Register a new [`Pass`] at the [`PassManager`].
    pub fn register_pass<T: Pass + 'a>(&mut self, pass: T) {
        let pass = Box::new(pass);
        self.pass_manager.register_pass(pass);
    }

    /// Run registered analysis passes for procided function.
    pub fn run_passes(&mut self) -> Result<(), JITCompilerError> {
        Ok(())
    }
}
