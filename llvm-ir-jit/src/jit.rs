//! Just-In-Time compiler.

use alloc::boxed;
use alloc::collections;
use alloc::fmt;

use llvm_ir_parser::bitcode::bitcode;
use llvm_ir_parser::bitcode::blocks::function;

use crate::analysis::cfg;
use crate::analysis::dfs;
use crate::analysis::pass;

/// Just-In-Time Compiler.
#[derive(Debug)]
pub struct JITCompiler {
    /// Parsed LLVM bitcode.
    pub(crate) bitcode: bitcode::Bitcode,

    /// Analysis Pass Manager
    pub(crate) analysis_pass_manager: pass::AnalysisPassManager,

    /// CFGs for each function
    pub(crate) cfgs: collections::BTreeMap<function::FunctionRef, cfg::CFG>,

    /// CFGs for each function
    pub(crate) dfs: collections::BTreeMap<function::FunctionRef, dfs::DFS>,
}

/// Errors related to Just-In-Time compiling.
#[derive(Debug, PartialEq, Eq)]
pub enum JITCompilerError {}

impl fmt::Display for JITCompilerError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

impl JITCompiler {
    /// Create a new [`JITCompiler`] instance.
    pub fn new(bitcode: bitcode::Bitcode) -> Result<Self, JITCompilerError> {
        /* Prepare analysis pass manager */
        let mut analysis_pass_manager = pass::AnalysisPassManager::new();

        /* Register CFG pass */
        let cfg_pass = cfg::CFGPass::new();
        analysis_pass_manager.register_analysis_pass(boxed::Box::new(cfg_pass));

        /* Register DFS pass */
        let dfs_pass = dfs::DFSPass::new();
        analysis_pass_manager.register_analysis_pass(boxed::Box::new(dfs_pass));

        let jit_compiler = Self {
            bitcode,
            analysis_pass_manager,
            cfgs: collections::BTreeMap::new(),
            dfs: collections::BTreeMap::new(),
        };

        return Ok(jit_compiler);
    }
}
