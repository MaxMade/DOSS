//! Just-In-Time compiler.

use core::fmt::Write;

use alloc::collections::BTreeSet;
use alloc::fmt;

use alloc::vec::Vec;
use llvm_ir_parser::bitcode::bitcode;

use crate::instructions::function::Function;
use crate::instructions::operand::GlobalSymbol;
use crate::passes::pass::PassError;

// use crate::passes::analysis::cfg;
// use crate::passes::analysis::dfs;
// use crate::passes::analysis::dom;
// use crate::passes::analysis::pass;

/// Just-In-Time Compiler.
#[derive(Debug)]
pub struct JITCompiler {
    /// Parsed LLVM bitcode.
    pub(crate) bitcode: bitcode::Bitcode,

    /// List of all global symbols (excluding functions)
    lowered_global_symbols: Vec<GlobalSymbol>,

    /// List of functions
    lowered_functions: BTreeSet<Function>,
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

impl<'a> JITCompiler {
    /// Create a new [`JITCompiler`] instance.
    pub fn new(bitcode: bitcode::Bitcode) -> Self {
        let lowered_global_symbols = Vec::with_capacity(bitcode.global_variables.len());
        let lowered_functions = BTreeSet::new();

        Self {
            bitcode,
            lowered_global_symbols,
            lowered_functions,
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

    /// Dump lowered instructions using `Writer`.
    pub fn dump_lowered_code<Writer: Write>(&self, writer: &mut Writer) {
        for lowered_symbol in &self.lowered_global_symbols {
            write!(writer, "{}", lowered_symbol).unwrap();
        }

        for lowered_function in &self.lowered_functions {
            write!(writer, "{}", lowered_function).unwrap();
        }
    }
}
