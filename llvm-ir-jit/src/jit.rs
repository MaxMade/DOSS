//! Just-In-Time compiler.

// use alloc::boxed;
// use alloc::collections;
use alloc::fmt;

use alloc::vec::Vec;
use llvm_ir_parser::bitcode::bitcode;
use llvm_ir_parser::bitcode::function;

use crate::instructions::operand::GlobalSymbol;

// use crate::passes::analysis::cfg;
// use crate::passes::analysis::dfs;
// use crate::passes::analysis::dom;
// use crate::passes::analysis::pass;

/// Just-In-Time Compiler.
#[derive(Debug)]
pub struct JITCompiler {
    /// Parsed LLVM bitcode.
    pub(crate) bitcode: bitcode::Bitcode,

    global_symbols: Vec<GlobalSymbol>,
    // /// Analysis Pass Manager
    // pub(crate) analysis_pass_manager: Option<pass::AnalysisPassManager>,

    // /// CFGs for each function
    // pub(crate) cfgs: collections::BTreeMap<function::FunctionRef, cfg::CFG>,

    // /// CFGs for each function
    // pub(crate) dfs: collections::BTreeMap<function::FunctionRef, dfs::DFS>,
}

/// Errors related to Just-In-Time compiling.
#[derive(Debug, PartialEq, Eq)]
pub enum JITCompilerError {
    // /// Error during analysis pass
    // AnalysisError(pass::AnalysisPassError),
}

impl fmt::Display for JITCompilerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // match self {
        //     JITCompilerError::AnalysisError(err) => write!(f, "Analysis Error: {}", err),
        // }
        todo!();
    }
}

impl JITCompiler {
    /// Create a new [`JITCompiler`] instance.
    pub fn new(bitcode: bitcode::Bitcode) -> Self {
        let global_symbols = Vec::with_capacity(bitcode.global_variables.len());

        Self {
            bitcode,
            global_symbols,
        }
    }

    /// Allocate a new [`GlobalSymbol`].
    pub fn allocate_new_global_symbol(&mut self, size: u32, alignment: u32) -> GlobalSymbol {
        let symbol = GlobalSymbol {
            identifier: u32::try_from(self.global_symbols.len()).unwrap(),
            size,
            alignment,
        };

        self.global_symbols.push(symbol);
        self.global_symbols.last().unwrap().clone()
    }

    /// Run registered analysis passes for procided function.
    pub fn run_analysis_passes(
        &mut self,
        func: function::FunctionRef,
    ) -> Result<(), JITCompilerError> {
        // let mut analysis_pass_manager = self.analysis_pass_manager.take().unwrap();
        // analysis_pass_manager
        //     .run_passes(self, func)
        //     .map_err(|err| JITCompilerError::AnalysisError(err))?;
        // self.analysis_pass_manager = Some(analysis_pass_manager);
        // Ok(())
        todo!();
    }
}
